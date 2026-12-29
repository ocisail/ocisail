mod config;
mod error;
mod gh;
mod manifest;
mod reference;
mod runner;
mod sync;

use std::env;
use std::process::ExitCode;

use crate::config::{AppCommand, VERSION, help_text, parse_cli_and_env};
use crate::gh::GhDispatcher;
use crate::runner::ProcessRunner;
use crate::sync::SyncEngine;

// execute_app：应用程序顶层协调函数，负责将解析后的命令委托给对应领域服务（单一职责）。
// 依赖：config、sync::SyncEngine、gh::GhDispatcher 与 runner::ProcessRunner；不混杂底层协议解析。
fn execute_app() -> Result<(), error::SyncError> {
    match parse_cli_and_env(env::args())? {
        AppCommand::Help => {
            print!("{}", help_text());
            Ok(())
        }
        AppCommand::Version => {
            println!("ocisail {VERSION}");
            Ok(())
        }
        AppCommand::Sync(sync_cfg) => {
            let runner = ProcessRunner;
            let engine = SyncEngine::new(&runner);
            engine.execute(&sync_cfg).map(|_| ())
        }
        AppCommand::Dispatch(dispatch_cfg) => {
            let runner = ProcessRunner;
            let dispatcher = GhDispatcher::new(&runner);
            dispatcher.dispatch(&dispatch_cfg)
        }
    }
}

// is_docker_unavailable_error：判断错误是否源于本机未安装或未启动 Docker 守护进程（单一职责）。
// 依赖：error::SyncError；不触发额外子进程，仅在本地 `sync` 失败时向无 Docker 用户提示 `ocisail dispatch`。
fn is_docker_unavailable_error(err: &error::SyncError) -> bool {
    let error::SyncError::Command {
        program, detail, ..
    } = err
    else {
        return false;
    };
    if program != "docker" {
        return false;
    }
    let lowered = detail.to_ascii_lowercase();
    lowered.contains("no such file")
        || lowered.contains("not found")
        || lowered.contains("os error 2")
        || lowered.contains("cannot connect to the docker daemon")
}

fn main() -> ExitCode {
    if let Err(err) = execute_app() {
        eprintln!("Error: {err}");
        if is_docker_unavailable_error(&err) {
            eprintln!(
                "Hint: Local Docker is not available on this machine. Run `ocisail dispatch ...` with the same target flags to migrate images remotely via GitHub Actions without local Docker."
            );
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
