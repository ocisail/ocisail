# ocisail

English | [简体中文](./README.zh-CN.md) | [Official Website](https://ocisail.github.io/) | [AI Prompt (`llms.txt`)](./llms.txt)

[![CI](https://github.com/ocisail/ocisail/actions/workflows/ci.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/ci.yml)
[![Sync Workflow](https://github.com/ocisail/ocisail/actions/workflows/sync.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/sync.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Cloud First](https://img.shields.io/badge/GitHub%20Actions-Cloud--First%20%7C%20Zero%20Local%20Install-0ea5e9.svg)](./.github/workflows/sync.yml)

**`ocisail`** is a **GitHub Actions cloud-first, zero-local-download** engine for synchronizing multi-architecture OCI container images across **any** registry—Alibaba Cloud ACR, Huawei Cloud SWR, Tencent Cloud TCR, Docker Hub, GitHub Container Registry (GHCR), Quay.io, Harbor, AWS ECR, Google Artifact Registry, and self-hosted registries (powered in the cloud by a zero-dependency Rust engine that compiles in ~1 second on CI runners).

**Nothing to clone, nothing to download, and no local Docker or Rust required**: run one native GitHub CLI (`gh`) command from any directory on your computer (or click `Run workflow` in the GitHub web UI), and GitHub Actions pulls, merges, and pushes multi-architecture images remotely in the cloud.

It solves two daily operational pain points:
1. **Zero-Download Target Switching via Pure `gh` CLI**: Switch target registries, namespaces, and credentials from your terminal using native `gh secret set` (client-side LibSodium encryption) + `gh workflow run`—never open GitHub Settings → Secrets pages or download local binaries again.
2. **Strict Normalization with Ergonomic Shorthands**: Cleanly separate **Registry Domain**, **Namespace**, **Image Name**, and **Tag** with strict OCI validation, while omitting redundant fields so image names and tags are automatically inherited from the source image.

---

## Key Capabilities

- **100% Cloud Execution (Zero Local Footprint)**: All image pulls, multi-arch manifest inspections, retries, and pushes run on GitHub Actions cloud runners—saving local bandwidth, disk space, and network configuration.
- **Adaptive Multi-Architecture Sync**: Cloud runners automatically inspect upstream manifests (`linux/amd64`, `linux/arm64`, `linux/arm/v7`, etc.). Multi-arch images are merged into a unified manifest list (`docker manifest create --amend`); single-arch upstream images degrade gracefully without failing on missing architectures.
- **Native `gh` Encrypted Dispatch**: Store or rotate credentials safely from any terminal via `gh secret set` across named profiles (`ALIYUN`, `DOCKERHUB`, `HUAWEI`, `GHCR`, `HARBOR`, `CUSTOM`), then trigger cloud syncs with `gh workflow run`.
- **Structured `workflow_dispatch` Form & Job Summary**: Trigger ad-hoc syncs directly in the GitHub Actions web UI and view normalized `Source => Target` tables right on the GitHub Actions Run Summary page.
- **Production Hardened**: Automatic exponential backoff retries on transient network errors, per-image runner disk cleanup to prevent CI disk exhaustion, and batch fault isolation with summary reports.

---

## Quick Start (Zero Local Download · Pure GitHub Actions)

> Prerequisite: Only the official [GitHub CLI (`gh`)](https://cli.github.com/) (`gh auth login`) is needed on your machine—**no** `git clone`, **no** local Docker, and **no** local Rust toolchain.
> External users can spin up their own cloud sync repository in one second without cloning anything locally via `gh repo fork ocisail/ocisail --clone=false`, then replace `--repo ocisail/ocisail` below with `--repo <your-github-username>/ocisail`.

### 1. Trigger Cloud Sync via Pure `gh` CLI — Recommended

#### Step 1: Save or Rotate Encrypted Registry Credentials (Run once per registry or password change)

`gh secret set` encrypts your secret locally with LibSodium before uploading it to GitHub Actions Secrets—100% safe even on public repositories:

```bash
# Example: Save Alibaba Cloud ACR credentials into the ALIYUN profile
gh secret set ALIYUN_USERNAME --repo ocisail/ocisail --body 'your-aliyun-username'
gh secret set ALIYUN_PASSWORD --repo ocisail/ocisail --body 'your-aliyun-password'
```

> Tip: To avoid recording passwords in your local shell history (`~/.zsh_history`), pipe via stdin instead:
> `printf '%s' "$ALIYUN_PASSWORD" | gh secret set ALIYUN_PASSWORD --repo ocisail/ocisail`

#### Step 2: Run One `gh workflow run` Command to Migrate Images in the Cloud

Once a profile's credentials are saved, migrating images from any directory takes a single command:

```bash
# Example A: Sync kubectl to Alibaba Cloud ACR Shanghai (online namespace), inheriting name & tag
gh workflow run sync.yml \
  --repo ocisail/ocisail \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0'

# Example B: Sync multiple images in one cloud job with inline => shorthands (separated by ;)
gh workflow run sync.yml \
  --repo ocisail/ocisail \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka; redis:7.4-alpine => :7.4-prod'

# Optional: Watch live cloud sync progress right in your terminal
gh run watch --repo ocisail/ocisail
```

#### One-Shot Combined Command (Set New Destination Credentials + Trigger Cloud Sync)

```bash
gh secret set REGISTRY_USERNAME --repo ocisail/ocisail --body 'your-registry-user' && \
gh secret set REGISTRY_PASSWORD --repo ocisail/ocisail --body 'your-registry-password' && \
gh workflow run sync.yml \
  --repo ocisail/ocisail \
  --raw-field registry=dockerhub \
  --raw-field namespace=myuser \
  --raw-field naming=leaf \
  --raw-field 'images=clickhouse:26.9; apache/kafka:4.4.0'
```

> You can also build, validate, and copy pure `gh` commands visually in your browser at **[https://ocisail.github.io/](https://ocisail.github.io/)**.

---

### 2. Trigger Manually in GitHub Actions Web UI (Zero CLI)

Open **Actions → Sync Container Images → Run workflow** on GitHub and fill out the structured fields:

| Input Field | Required | Example | Behavior When Omitted |
| :--- | :---: | :--- | :--- |
| `images` | No | `registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka` | Reads repository [`images.txt`](./images.txt) |
| `registry` | Yes* | `acr:cn-shanghai`, `dockerhub`, `ghcr`, `swr:cn-east-3`, `harbor.company.com` | Falls back to `REGISTRY_DOMAIN` variable/secret |
| `namespace` | Registry-dependent | `online` | Falls back to `REGISTRY_NAMESPACE` |
| `repository` | No | `custom-kafka` | **Reuses source image name** (via `naming` strategy) |
| `tag` | No | `4.4.0-prod` | **Reuses source image tag** (`latest` if untagged) |
| `naming` | No | `auto` / `flatten` / `leaf` / `preserve` | `auto` (`flatten`: `apache/kafka` → `apache-kafka`) |
| `platforms` | No | `auto` / `linux/amd64,linux/arm64` / `all` | `auto` (syncs available `amd64` + `arm64`) |
| `secret_profile` | No | `DEFAULT`, `ALIYUN`, `DOCKERHUB`, `GHCR`, `HUAWEI`, `HARBOR` | `DEFAULT` (`REGISTRY_USERNAME` / `REGISTRY_PASSWORD`) |
| `username` / `password` | No | Temporary registry credentials (private repos) | Uses the selected `secret_profile` secrets |

---

## Registry Shorthand Presets

Pass any standard domain (`harbor.example.com:8443`) or use built-in cloud presets in `registry`:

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

Assume `registry=acr:cn-shanghai` and `namespace=online`:

| `images` Rule | Resolved Cloud Target Image | What Was Reused? |
| :--- | :--- | :--- |
| `nginx` | `registry.cn-shanghai.aliyuncs.com/online/nginx:latest` | Registry, namespace, name (`nginx`), implicit `latest` |
| `apache/kafka:4.4.0` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0` | Registry, namespace, flattened name, source tag `4.4.0` |
| `apache/kafka:4.4.0` *(with `naming=leaf`)* | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | Registry, namespace, short leaf name `kafka`, tag `4.4.0` |
| `apache/kafka:4.4.0 => kafka` | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | Registry, namespace, source tag `4.4.0` |
| `apache/kafka:4.4.0 => :4.4.0-prod` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0-prod` | Registry, namespace, source image name |
| `apache/kafka:4.4.0 => infra/kafka:prod` | `registry.cn-shanghai.aliyuncs.com/infra/kafka:prod` | Registry only |
| `apache/kafka:4.4.0 => dockerhub/myuser/` | `docker.io/myuser/apache-kafka:4.4.0` | Trailing `/` reuses both source image name and source tag |
| `ghcr.io/org/app@sha256:0123456789ab...` | `registry.cn-shanghai.aliyuncs.com/online/org-app:sha256-0123456789ab` | Deterministic digest tag (never clobbers `:latest`) |

---

## Named Secret Profiles (Multi-Registry Switching Without Re-Entering Passwords)

Save credentials once per frequent destination via `gh secret set`, then switch profiles anytime with `--raw-field secret_profile=<NAME>`:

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

## Optional: Air-Gapped / Self-Hosted Runner CLI

The Rust engine in `src/` is compiled and executed automatically inside GitHub Actions—**normal users never need to download or build it**. If you ever need to run `ocisail` inside an air-gapped intranet bastion or self-hosted runner without GitHub Actions, it also builds as a standalone zero-dependency binary:

```bash
cargo build --release
./target/release/ocisail plan --registry harbor.internal.com --namespace infra clickhouse:26.9
```

## AI & LLM Integration (`llms.txt`)

Point any AI coding assistant to [`https://ocisail.github.io/llms.txt`](https://ocisail.github.io/llms.txt) (or [`./llms.txt`](./llms.txt)) so it generates validated, zero-download `gh` cloud sync commands automatically.

## License

Released under the [MIT License](./LICENSE).
