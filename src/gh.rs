use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::config::DispatchConfig;
use crate::error::SyncError;
use crate::reference::normalize_registry_domain;
use crate::runner::CommandRunner;
use crate::sync::print_plan_table;

// UPSTREAM_TEMPLATE_REPO：新用户本机无克隆仓库时自动云端 Fork 的上游模板仓库。
pub const UPSTREAM_TEMPLATE_REPO: &str = "ocisail/ocisail";

// GhDispatcher：封装基于本地 `gh` CLI 的免 Docker 云端仓库自动初始化、客户端加密 Secret 更新与远程 GitHub Actions 触发流程（单一职责）。
// 依赖：CommandRunner 抽象接口（DIP）；不依赖本机 Docker 守护进程，确保无 Docker 机器也能一键驱动云端迁移。
pub struct GhDispatcher<'a, R: CommandRunner> {
    runner: &'a R,
    poll_delay: Duration,
}

impl<'a, R: CommandRunner> GhDispatcher<'a, R> {
    // new：创建标准云端调度器实例。
    pub const fn new(runner: &'a R) -> Self {
        Self {
            runner,
            poll_delay: Duration::from_secs(2),
        }
    }

    #[cfg(test)]
    pub const fn with_poll_delay(runner: &'a R, poll_delay: Duration) -> Self {
        Self { runner, poll_delay }
    }

    // dispatch：先在本地毫秒级预检映射计划（无需 Docker），再自动解析/初始化云端仓库、加密上传凭据并触发 `gh workflow run`。
    pub fn dispatch(&self, config: &DispatchConfig) -> Result<(), SyncError> {
        let has_local_workflow = Path::new(".github/workflows")
            .join(&config.workflow)
            .exists();
        self.dispatch_with_context(config, has_local_workflow)
    }

    // dispatch_with_context：解耦本地文件系统探测与调度编排，便于注入确定性上下文执行单元测试（单一职责）。
    fn dispatch_with_context(
        &self,
        config: &DispatchConfig,
        has_local_workflow: bool,
    ) -> Result<(), SyncError> {
        let normalized_registry = normalize_registry_domain(&config.registry_input)?;

        if config.preview_specs.is_empty() {
            println!("=== Dispatch Target: {normalized_registry} (using remote `images.txt`) ===");
        } else {
            print_plan_table(&config.preview_specs, &config.platforms, config.dry_run);
        }

        let (user_secret_key, pass_secret_key) = secret_key_pair(&config.secret_profile);

        if config.dry_run {
            let repo_hint = config
                .github_repo
                .as_deref()
                .unwrap_or("<auto: current-user/ocisail>");
            println!("\n[Dry-Run] Would execute via GitHub CLI (`gh`) without local Docker:");
            println!("  0. Target GitHub Actions repo: `{repo_hint}` (auto-fork if missing)");
            if config.target_auth.is_some() {
                println!(
                    "  1. Set encrypted secrets `{user_secret_key}` and `{pass_secret_key}` via `gh secret set`"
                );
            }
            println!(
                "  2. Trigger workflow `{}` with registry=`{normalized_registry}`, profile=`{}`",
                config.workflow, config.secret_profile
            );
            return Ok(());
        }

        // 检查本机 gh CLI 是否可用且已登录
        let auth_check = self.runner.capture("gh", &["auth", "status"])?;
        if !auth_check.success {
            return Err(SyncError::Command {
                program: "gh".to_string(),
                args: vec!["auth".to_string(), "status".to_string()],
                detail: "GitHub CLI is not authenticated (run `gh auth login` first)".to_string(),
            });
        }

        // 0. 自动解析目标 GitHub 仓库；若本机未克隆 ocisail，自动定位并按需云端 Fork `<login>/ocisail`
        let (target_repo, allow_auto_fork) =
            self.resolve_target_repo(config, has_local_workflow)?;
        if allow_auto_fork {
            self.ensure_personal_fork_ready(&target_repo, &config.workflow)?;
        }

        // 1. 若用户提供了账号密码，通过 `gh secret set` 客户端加密写入目标仓库 Secrets
        if let Some(ref creds) = config.target_auth {
            println!(
                "\nUpdating encrypted GitHub Actions secrets (`{user_secret_key}`, `{pass_secret_key}`) in `{target_repo}`..."
            );
            self.set_github_secret(&user_secret_key, &creds.username, &target_repo)?;
            self.set_github_secret(&pass_secret_key, &creds.password, &target_repo)?;
        }

        // 2. 组装并触发 `gh workflow run`（若显式指定的 Fork 尚未开启 Actions，自动自愈开启后重试一次）
        println!(
            "\nTriggering GitHub Actions workflow `{}` on `{target_repo}`...",
            config.workflow
        );
        let owned_args = build_workflow_run_args(config, &target_repo, &normalized_registry);
        let borrowed_args: Vec<&str> = owned_args.iter().map(String::as_str).collect();

        if let Err(first_err) = self.runner.run("gh", &borrowed_args) {
            if allow_auto_fork {
                return Err(first_err);
            }
            self.enable_fork_actions_quiet(&target_repo, &config.workflow);
            self.runner
                .run("gh", &borrowed_args)
                .map_err(|_| first_err)?;
        }

        println!(
            "✔ Dispatched `{}` on `{target_repo}` successfully.",
            config.workflow
        );
        if config.watch {
            self.watch_latest_run(&target_repo, &config.workflow)?;
        } else {
            println!(
                "Tip: monitor live cloud logs anytime with `gh run watch --repo {target_repo}`."
            );
        }

        Ok(())
    }

    // resolve_target_repo：按「显式 `--github-repo` > 含工作流的本地仓库 > `<当前登录用户>/ocisail`」优先级解析目标仓库（单一职责）。
    fn resolve_target_repo(
        &self,
        config: &DispatchConfig,
        has_local_workflow: bool,
    ) -> Result<(String, bool), SyncError> {
        if let Some(ref explicit) = config.github_repo {
            let trimmed = explicit.trim();
            if !trimmed.is_empty() {
                return Ok((trimmed.to_string(), false));
            }
        }

        if has_local_workflow {
            let local_repo = self.runner.capture(
                "gh",
                &[
                    "repo",
                    "view",
                    "--json",
                    "nameWithOwner",
                    "--jq",
                    ".nameWithOwner",
                ],
            )?;
            let candidate = local_repo.stdout.trim();
            if local_repo.success && candidate.contains('/') {
                return Ok((candidate.to_string(), false));
            }
        }

        let user_out = self
            .runner
            .capture("gh", &["api", "user", "--jq", ".login"])?;
        let login = user_out.stdout.trim();
        if !user_out.success || login.is_empty() {
            return Err(SyncError::Command {
                program: "gh".to_string(),
                args: vec![
                    "api".to_string(),
                    "user".to_string(),
                    "--jq".to_string(),
                    ".login".to_string(),
                ],
                detail: "unable to resolve authenticated GitHub username (pass `--github-repo <owner/repo>` explicitly)".to_string(),
            });
        }

        Ok((format!("{login}/ocisail"), true))
    }

    // ensure_personal_fork_ready：检查 `<login>/ocisail` 是否已存在；若不存在则自动零克隆云端 Fork 并开启 Actions（单一职责）。
    fn ensure_personal_fork_ready(
        &self,
        target_repo: &str,
        workflow: &str,
    ) -> Result<(), SyncError> {
        let repo_endpoint = format!("repos/{target_repo}");
        let probe = self
            .runner
            .capture("gh", &["api", &repo_endpoint, "--jq", ".fork"])?;

        if !probe.success {
            println!(
                "\nBootstrapping cloud sync repository `{target_repo}` (zero-clone fork of `{UPSTREAM_TEMPLATE_REPO}`)..."
            );
            self.runner.run(
                "gh",
                &[
                    "repo",
                    "fork",
                    UPSTREAM_TEMPLATE_REPO,
                    "--clone=false",
                    "--remote=false",
                ],
            )?;
            if !self.poll_delay.is_zero() {
                thread::sleep(self.poll_delay);
            }
            self.enable_fork_actions(target_repo, workflow)?;
        } else if probe.stdout.trim() == "true" {
            self.enable_fork_actions_quiet(target_repo, workflow);
        }

        Ok(())
    }

    // enable_fork_actions：开启新 Fork 仓库默认关闭的 GitHub Actions 权限与同步工作流（单一职责）。
    fn enable_fork_actions(&self, target_repo: &str, workflow: &str) -> Result<(), SyncError> {
        let perm_endpoint = format!("repos/{target_repo}/actions/permissions");
        self.runner.run(
            "gh",
            &[
                "api",
                "--method",
                "PUT",
                &perm_endpoint,
                "--field",
                "enabled=true",
            ],
        )?;
        let _ = self.runner.capture(
            "gh",
            &["workflow", "enable", workflow, "--repo", target_repo],
        );
        Ok(())
    }

    // enable_fork_actions_quiet：幂等静默激活已有 Fork 的 Actions 权限与工作流，消除网页端未点开启按钮导致的 422 失败（单一职责）。
    fn enable_fork_actions_quiet(&self, target_repo: &str, workflow: &str) {
        let perm_endpoint = format!("repos/{target_repo}/actions/permissions");
        let _ = self.runner.capture(
            "gh",
            &[
                "api",
                "--method",
                "PUT",
                &perm_endpoint,
                "--field",
                "enabled=true",
            ],
        );
        let _ = self.runner.capture(
            "gh",
            &["workflow", "enable", workflow, "--repo", target_repo],
        );
    }

    // watch_latest_run：自动定位刚触发的最新云端运行 ID 并附加实时日志流，避免无参数 `gh run watch` 弹出交互菜单阻塞（单一职责）。
    fn watch_latest_run(&self, target_repo: &str, workflow: &str) -> Result<(), SyncError> {
        let mut resolved_run_id: Option<String> = None;

        for attempt in 0..3 {
            if attempt > 0 && !self.poll_delay.is_zero() {
                thread::sleep(self.poll_delay);
            }
            let list_out = self.runner.capture(
                "gh",
                &[
                    "run",
                    "list",
                    "--repo",
                    target_repo,
                    "--workflow",
                    workflow,
                    "--limit",
                    "1",
                    "--json",
                    "databaseId",
                    "--jq",
                    ".[0].databaseId",
                ],
            )?;
            let candidate = list_out.stdout.trim();
            if list_out.success
                && !candidate.is_empty()
                && candidate != "null"
                && candidate.chars().all(|c| c.is_ascii_digit())
            {
                resolved_run_id = Some(candidate.to_string());
                break;
            }
        }

        if let Some(ref run_id) = resolved_run_id {
            self.runner.run(
                "gh",
                &[
                    "run",
                    "watch",
                    run_id,
                    "--repo",
                    target_repo,
                    "--exit-status",
                ],
            )
        } else {
            self.runner.run(
                "gh",
                &["run", "watch", "--repo", target_repo, "--exit-status"],
            )
        }
    }

    fn set_github_secret(
        &self,
        key: &str,
        value: &str,
        target_repo: &str,
    ) -> Result<(), SyncError> {
        self.runner
            .run_with_stdin("gh", &["secret", "set", key, "--repo", target_repo], value)
    }
}

// build_workflow_run_args：构建传给 `gh workflow run` 的规范化参数序列（单一职责，纯函数无副作用）。
fn build_workflow_run_args(
    config: &DispatchConfig,
    target_repo: &str,
    normalized_registry: &str,
) -> Vec<String> {
    let mut owned_args: Vec<String> = vec![
        "workflow".to_string(),
        "run".to_string(),
        config.workflow.clone(),
        "--repo".to_string(),
        target_repo.to_string(),
    ];

    if let Some(ref git_ref) = config.git_ref {
        owned_args.push("--ref".to_string());
        owned_args.push(git_ref.clone());
    }

    push_workflow_field(&mut owned_args, "registry", normalized_registry);
    if let Some(ref ns) = config.namespace_input {
        push_workflow_field(&mut owned_args, "namespace", ns.trim());
    }
    if let Some(ref repo_name) = config.repository_input {
        push_workflow_field(&mut owned_args, "repository", repo_name.trim());
    }
    if let Some(ref tag) = config.tag_input {
        push_workflow_field(&mut owned_args, "tag", tag.trim());
    }
    push_workflow_field(&mut owned_args, "naming", config.naming.as_str());
    push_workflow_field(
        &mut owned_args,
        "platforms",
        &config.platforms.as_cli_value(),
    );
    push_workflow_field(&mut owned_args, "secret_profile", &config.secret_profile);

    if !config.raw_rules.is_empty() {
        push_workflow_field(&mut owned_args, "images", &config.raw_rules.join("; "));
    }

    owned_args
}

// secret_key_pair：根据 Profile 名生成规范化的 GitHub Secret 键名对（DEFAULT 映射为 REGISTRY_USERNAME / REGISTRY_PASSWORD）。
pub fn secret_key_pair(profile: &str) -> (String, String) {
    if profile.eq_ignore_ascii_case("DEFAULT") || profile.eq_ignore_ascii_case("REGISTRY") {
        (
            "REGISTRY_USERNAME".to_string(),
            "REGISTRY_PASSWORD".to_string(),
        )
    } else {
        let prefix = profile.to_ascii_uppercase();
        (format!("{prefix}_USERNAME"), format!("{prefix}_PASSWORD"))
    }
}

fn push_workflow_field(args: &mut Vec<String>, key: &str, value: &str) {
    if !value.is_empty() {
        args.push("--raw-field".to_string());
        args.push(format!("{key}={value}"));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::time::Duration;

    use super::{GhDispatcher, secret_key_pair};
    use crate::config::{AppCommand, parse_cli_and_env};
    use crate::error::SyncError;
    use crate::runner::{CommandOutput, CommandRunner};

    #[derive(Default)]
    struct MockGhRunner {
        calls: RefCell<Vec<String>>,
        queued_captures: RefCell<VecDeque<CommandOutput>>,
    }

    impl MockGhRunner {
        fn with_captures(outputs: Vec<CommandOutput>) -> Self {
            Self {
                calls: RefCell::new(Vec::new()),
                queued_captures: RefCell::new(outputs.into()),
            }
        }
    }

    impl CommandRunner for MockGhRunner {
        fn run(&self, program: &str, args: &[&str]) -> Result<(), SyncError> {
            self.calls
                .borrow_mut()
                .push(format!("run:{program} {}", args.join(" ")));
            Ok(())
        }

        fn capture(&self, program: &str, args: &[&str]) -> Result<CommandOutput, SyncError> {
            self.calls
                .borrow_mut()
                .push(format!("capture:{program} {}", args.join(" ")));
            if let Some(next) = self.queued_captures.borrow_mut().pop_front() {
                return Ok(next);
            }
            Ok(CommandOutput {
                success: true,
                status_code: Some(0),
                stdout: "Logged in".to_string(),
                stderr: String::new(),
            })
        }

        fn run_with_stdin(
            &self,
            program: &str,
            args: &[&str],
            stdin_secret: &str,
        ) -> Result<(), SyncError> {
            self.calls.borrow_mut().push(format!(
                "stdin:{program} {} [len={}]",
                args.join(" "),
                stdin_secret.len()
            ));
            Ok(())
        }
    }

    #[test]
    fn maps_secret_profiles_to_standard_secret_names() {
        assert_eq!(
            secret_key_pair("DEFAULT"),
            (
                "REGISTRY_USERNAME".to_string(),
                "REGISTRY_PASSWORD".to_string()
            )
        );
        assert_eq!(
            secret_key_pair("DOCKERHUB"),
            (
                "DOCKERHUB_USERNAME".to_string(),
                "DOCKERHUB_PASSWORD".to_string()
            )
        );
    }

    #[test]
    fn sets_encrypted_secrets_and_dispatches_normalized_workflow_inputs() {
        let cmd = parse_cli_and_env([
            "ocisail",
            "dispatch",
            "--registry",
            "acr:cn-shanghai",
            "--namespace",
            "ocisail",
            "--profile",
            "ALIYUN",
            "--username",
            "ak_user",
            "--password",
            "top_secret",
            "--github-repo",
            "ocisail/ocisail",
            "clickhouse:26.9",
            "apache/kafka:4.4.0 => kafka",
        ])
        .unwrap();

        let AppCommand::Dispatch(dcfg) = cmd else {
            panic!("expected Dispatch");
        };

        let runner = MockGhRunner::default();
        let dispatcher = GhDispatcher::with_poll_delay(&runner, Duration::ZERO);
        dispatcher.dispatch_with_context(&dcfg, false).unwrap();

        let calls = runner.calls.borrow();
        assert_eq!(calls[0], "capture:gh auth status");
        assert_eq!(
            calls[1],
            "stdin:gh secret set ALIYUN_USERNAME --repo ocisail/ocisail [len=7]"
        );
        assert_eq!(
            calls[2],
            "stdin:gh secret set ALIYUN_PASSWORD --repo ocisail/ocisail [len=10]"
        );
        assert!(calls[3].contains("run:gh workflow run sync.yml --repo ocisail/ocisail"));
        assert!(calls[3].contains("--raw-field registry=registry.cn-shanghai.aliyuncs.com"));
        assert!(calls[3].contains("--raw-field namespace=ocisail"));
        assert!(calls[3].contains("--raw-field secret_profile=ALIYUN"));
        assert!(
            calls[3].contains("--raw-field images=clickhouse:26.9; apache/kafka:4.4.0 => kafka")
        );
    }

    #[test]
    fn auto_forks_and_attaches_watch_when_invoked_outside_git_repo_without_docker() {
        let cmd = parse_cli_and_env([
            "ocisail",
            "cloud",
            "--registry",
            "acr:cn-shanghai",
            "--namespace",
            "online",
            "--naming",
            "leaf",
            "--watch",
            "registry.k8s.io/kubectl:v1.32.0",
        ])
        .unwrap();

        let AppCommand::Dispatch(dcfg) = cmd else {
            panic!("expected Dispatch");
        };

        let runner = MockGhRunner::with_captures(vec![
            // 1. gh auth status
            CommandOutput {
                success: true,
                status_code: Some(0),
                stdout: "Logged in".to_string(),
                stderr: String::new(),
            },
            // 2. gh api user --jq .login
            CommandOutput {
                success: true,
                status_code: Some(0),
                stdout: "alice\n".to_string(),
                stderr: String::new(),
            },
            // 3. gh api repos/alice/ocisail --jq .fork -> 404 not forked yet
            CommandOutput {
                success: false,
                status_code: Some(1),
                stdout: String::new(),
                stderr: "HTTP 404".to_string(),
            },
            // 4. gh workflow enable sync.yml --repo alice/ocisail
            CommandOutput {
                success: true,
                status_code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            },
            // 5. gh run list --repo alice/ocisail ... -> run ID 987654321
            CommandOutput {
                success: true,
                status_code: Some(0),
                stdout: "987654321\n".to_string(),
                stderr: String::new(),
            },
        ]);

        let dispatcher = GhDispatcher::with_poll_delay(&runner, Duration::ZERO);
        dispatcher.dispatch_with_context(&dcfg, false).unwrap();

        let calls = runner.calls.borrow();
        assert!(calls.contains(
            &"run:gh repo fork ocisail/ocisail --clone=false --remote=false".to_string()
        ));
        assert!(calls.contains(
            &"run:gh api --method PUT repos/alice/ocisail/actions/permissions --field enabled=true"
                .to_string()
        ));
        assert!(
            calls
                .iter()
                .any(|c| c.contains("run:gh workflow run sync.yml --repo alice/ocisail"))
        );
        assert!(calls.contains(
            &"run:gh run watch 987654321 --repo alice/ocisail --exit-status".to_string()
        ));
    }
}
