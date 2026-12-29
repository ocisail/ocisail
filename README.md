# ocisail

English | [简体中文](./README.zh-CN.md) | [Official Website](https://ocisail.github.io/) | [AI Prompt (`llms.txt`)](./llms.txt) | [Prebuilt Binaries](https://github.com/ocisail/ocisail/releases)

[![CI](https://github.com/ocisail/ocisail/actions/workflows/ci.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/ci.yml)
[![Sync Workflow](https://github.com/ocisail/ocisail/actions/workflows/sync.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/sync.yml)
[![Release](https://github.com/ocisail/ocisail/actions/workflows/release.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)

**`ocisail`** is a **cloud-first GitHub Actions & standalone zero-dependency Rust binary** for migrating multi-architecture OCI container images across registries—built around the reality that **your local machine may not have Docker running**, while retaining full standalone binary sync power when Docker is available.

Migrate images across **Alibaba Cloud ACR, Huawei Cloud SWR, Tencent Cloud TCR, Docker Hub, GitHub Container Registry (GHCR), Quay.io, Harbor, AWS ECR, Google Artifact Registry**, and private endpoints through three complementary modes:

| Execution Mode | Local Docker Required? | Local Footprint | Best For |
| :--- | :---: | :--- | :--- |
| **1. `ocisail dispatch` (Binary → Cloud Actions)** | **No** | Single prebuilt `ocisail` binary + `gh` | **Fastest CLI workflow**: instant local OCI validation, automatic zero-clone cloud fork & Actions activation, encrypted Secret upload, and live `--watch` logs |
| **2. Pure `gh` CLI / GitHub Web UI** | **No** | **0 downloads** (`gh` or browser only) | **Zero-install machines**: trigger remote GitHub Actions migrations from any terminal or browser |
| **3. `ocisail sync` (Binary → Direct Transfer)** | Yes | Single prebuilt `ocisail` binary | **Docker hosts / intranet bastions / self-hosted CI**: direct multi-arch `manifest inspect` + `--amend` pull & push without GitHub |

---

## Key Capabilities

- **Migrate Without Local Docker (`ocisail dispatch`)**: Validates shorthand mappings locally in <2ms without Docker, automatically bootstraps `<your-github-user>/ocisail` via zero-clone fork if needed, enables fork Actions permissions, encrypts secrets via `gh secret set`, triggers the cloud job, and streams logs via `--watch`.
- **Standalone Single-Binary Transfer (`ocisail sync`)**: The exact same zero-dependency binary runs inside GitHub Actions and on any Linux / macOS / Windows host or air-gapped intranet bastion with Docker.
- **Adaptive Multi-Architecture Manifest Engine**: Probes `docker manifest inspect --verbose` (`linux/amd64`, `linux/arm64`, `linux/arm/v7`, etc.), merges multi-arch lists idempotently via `--amend`, and degrades gracefully on single-arch upstream images.
- **Strict 4-Tuple Normalization & Shorthand Inheritance**: Cleanly separates **Registry**, **Namespace**, **Repository**, and **Tag** while inheriting omitted names and tags from source images.
- **Production Hardened**: Exponential backoff retries (`--retries`), automatic post-push image cleanup (`--cleanup`), batch fault isolation, and Markdown Job Summaries on GitHub Actions.

---

## Quick Start

### Mode 1: Single Binary Driving Cloud GitHub Actions (No Local Docker Required — Recommended CLI)

Install the prebuilt zero-dependency binary in one line (macOS Apple Silicon / Intel & Linux x64 / ARM64; Windows `.zip` available on [Releases](https://github.com/ocisail/ocisail/releases)):

```bash
curl -fsSL https://ocisail.github.io/install.sh | sh
```

Run `ocisail dispatch` from **any directory** (no repo clone and no `--github-repo` flag required):

```bash
# First run auto-forks <your-github-user>/ocisail, enables Actions, encrypts ALIYUN secrets, and streams logs
ocisail dispatch \
  --registry acr:cn-shanghai \
  --namespace online \
  --naming leaf \
  --profile ALIYUN \
  --username 'your-aliyun-username' \
  --password 'your-aliyun-password' \
  --watch \
  registry.k8s.io/kubectl:v1.32.0
```

Once credentials are saved under `--profile ALIYUN`, subsequent migrations don't even need `--username` or `--password`:

```bash
ocisail dispatch \
  --registry acr:cn-shanghai \
  --namespace online \
  --naming leaf \
  --profile ALIYUN \
  --watch \
  registry.k8s.io/kubectl:v1.32.0 "apache/kafka:4.4.0 => kafka"
```

> Tip: Pipe secrets via `printf '%s' "$PASS" | ocisail dispatch ... --password-stdin` to keep passwords out of shell history. Use `ocisail plan ...` anytime to preview normalized `Source => Target` mappings locally without Docker.

---

### Mode 2: Pure `gh` CLI or Web Form (Zero Local Download · No Local Docker)

If you don't want to download `ocisail` at all, drive your cloud fork directly via official `gh` CLI:

```bash
GH_REPO="$(gh api user --jq .login)/ocisail"

# 0. One-time cloud fork & Actions activation (zero local clone)
gh repo fork ocisail/ocisail --clone=false --remote=false
gh api --method PUT "repos/$GH_REPO/actions/permissions" --field enabled=true
gh workflow enable sync.yml --repo "$GH_REPO"

# 1. Save encrypted credentials in your fork (once per registry or rotation)
gh secret set ALIYUN_USERNAME --repo "$GH_REPO" --body 'your-aliyun-username'
gh secret set ALIYUN_PASSWORD --repo "$GH_REPO" --body 'your-aliyun-password'

# 2. Trigger cloud migration anytime
gh workflow run sync.yml \
  --repo "$GH_REPO" \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka'
```

Or trigger directly from the GitHub Actions web UI (**Actions → Sync Container Images → Run workflow**), or generate commands visually at **[https://ocisail.github.io/](https://ocisail.github.io/)**.

---

### Mode 3: Direct Binary Transfer (`ocisail sync` · When Local / Intranet Docker Is Available)

On servers, workstations, self-hosted CI runners, or intranet bastions with Docker running, use `ocisail sync` for direct multi-arch image transfer:

```bash
# 1. Dry-run mapping preview
ocisail plan \
  --registry harbor.internal.company.com:8443 \
  --namespace platform/infra \
  --naming preserve \
  clickhouse:26.9 "apache/kafka:4.4.0 => :4.4.0-verified"

# 2. Direct multi-arch pull, manifest --amend push, and disk cleanup
printf '%s' "$HARBOR_PASSWORD" | ocisail sync \
  --registry harbor.internal.company.com:8443 \
  --namespace platform/infra \
  --naming preserve \
  --username 'robot$sync' \
  --password-stdin \
  --cleanup \
  clickhouse:26.9 "apache/kafka:4.4.0 => :4.4.0-verified"
```

---

## Registry Shorthand Presets

| Preset Shorthand | Expanded Canonical Registry Domain | Hierarchy Rule |
| :--- | :--- | :--- |
| `acr:<region>` / `aliyun:<region>` | `registry.<region>.aliyuncs.com` | `<namespace>/<single-repo>:<tag>` |
| `swr:<region>` / `huawei:<region>` | `swr.<region>.myhuaweicloud.com` | `<organization>/<single-repo>:<tag>` |
| `tcr` | `ccr.ccs.tencentyun.com` | `<namespace>/<single-repo>:<tag>` |
| `dockerhub` / `hub` / `docker` | `docker.io` | `<namespace>/<single-repo>:<tag>` |
| `ghcr` | `ghcr.io` | `<namespace>/<repo-path>:<tag>` |
| `quay` | `quay.io` | `<namespace>/<single-repo>:<tag>` |
| `ecr:<account>.<region>` | `<account>.dkr.ecr.<region>.amazonaws.com` | `[<namespace>/]<repo-path>:<tag>` |
| `gar:<location>` | `<location>-docker.pkg.dev` | `<project>/<repo>/<image>:<tag>` |

---

## Image Name & Tag Shorthand Rules

Assume `--registry acr:cn-shanghai --namespace online`:

| Rule | Resolved Canonical Target | Inherited Automatically |
| :--- | :--- | :--- |
| `nginx` | `registry.cn-shanghai.aliyuncs.com/online/nginx:latest` | Registry, namespace, name (`nginx`), implicit `latest` |
| `apache/kafka:4.4.0` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0` | Registry, namespace, flattened name, source tag `4.4.0` |
| `apache/kafka:4.4.0` *(with `--naming leaf`)* | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | Registry, namespace, short leaf name `kafka`, tag `4.4.0` |
| `apache/kafka:4.4.0 => kafka` | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | Registry, namespace, source tag `4.4.0` |
| `apache/kafka:4.4.0 => :4.4.0-prod` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0-prod` | Registry, namespace, source image name |
| `apache/kafka:4.4.0 => infra/kafka:prod` | `registry.cn-shanghai.aliyuncs.com/infra/kafka:prod` | Registry only |
| `apache/kafka:4.4.0 => dockerhub/myuser/` | `docker.io/myuser/apache-kafka:4.4.0` | Trailing `/` reuses both source image name and source tag |
| `ghcr.io/org/app@sha256:0123456789ab...` | `registry.cn-shanghai.aliyuncs.com/online/org-app:sha256-0123456789ab` | Deterministic digest tag (never clobbers `:latest`) |

---

## Named Secret Profiles

| Profile Name | Username Secret | Password / Token Secret |
| :--- | :--- | :--- |
| `DEFAULT` | `REGISTRY_USERNAME` | `REGISTRY_PASSWORD` |
| `ALIYUN` | `ALIYUN_USERNAME` | `ALIYUN_PASSWORD` |
| `HUAWEI` | `HUAWEI_USERNAME` (or `SWR_USERNAME`) | `HUAWEI_PASSWORD` (or `SWR_PASSWORD`) |
| `DOCKERHUB` | `DOCKERHUB_USERNAME` (or `DOCKER_USERNAME`) | `DOCKERHUB_PASSWORD` (or `DOCKER_PASSWORD`) |
| `GHCR` | `GHCR_USERNAME` (defaults to `github.actor`) | `GHCR_PASSWORD` (or `GHCR_TOKEN`) |
| `HARBOR` | `HARBOR_USERNAME` | `HARBOR_PASSWORD` |
| `CUSTOM` | `CUSTOM_USERNAME` | `CUSTOM_PASSWORD` |

---

## Build & Verify from Source

```bash
cargo build --release
cargo fmt --all -- --check
cargo clippy --all-targets -- -W clippy::all -W clippy::pedantic -D warnings
cargo test --all-targets
```

## AI & LLM Integration (`llms.txt`)

Point any AI coding assistant to [`https://ocisail.github.io/llms.txt`](https://ocisail.github.io/llms.txt) so it picks the optimal `ocisail dispatch`, pure `gh`, or `ocisail sync` workflow for your environment.

## License

Released under the [MIT License](./LICENSE).
