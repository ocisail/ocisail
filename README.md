# ocisail

English | [简体中文](./README.zh-CN.md) | [Official Website](https://ocisail.github.io/) | [AI Prompt (`llms.txt`)](./llms.txt)

[![CI](https://github.com/ocisail/ocisail/actions/workflows/ci.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/ci.yml)
[![Sync Workflow](https://github.com/ocisail/ocisail/actions/workflows/sync.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/sync.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Cloud First](https://img.shields.io/badge/GitHub%20Actions-Cloud--First%20%7C%20Zero%20Local%20Install-0ea5e9.svg)](./.github/workflows/sync.yml)

**`ocisail`** is a **GitHub Actions cloud-first, zero-local-download** engine for synchronizing multi-architecture OCI container images across **any** registry—Alibaba Cloud ACR, Huawei Cloud SWR, Tencent Cloud TCR, Docker Hub, GitHub Container Registry (GHCR), Quay.io, Harbor, AWS ECR, Google Artifact Registry, and self-hosted registries (powered in the cloud by a zero-dependency Rust engine that compiles in ~1 second on CI runners).

**Nothing to clone, nothing to download, and no local Docker or Rust required**: fork `ocisail/ocisail` into your own GitHub account in one `gh` command (or one click), store your encrypted registry credentials in **your own** repository's GitHub Secrets, and let **your own GitHub Actions runners** pull, merge, and push multi-architecture images remotely in the cloud.

It solves two daily operational pain points:
1. **Zero-Download Target Switching via Pure `gh` CLI**: Switch target registries, namespaces, and credentials from your terminal using native `gh secret set` (client-side LibSodium encryption) + `gh workflow run`—never open GitHub Settings → Secrets pages or download local binaries again.
2. **Strict Normalization with Ergonomic Shorthands**: Cleanly separate **Registry Domain**, **Namespace**, **Image Name**, and **Tag** with strict OCI validation, while omitting redundant fields so image names and tags are automatically inherited from the source image.

---

## Key Capabilities

- **100% Cloud Execution (Zero Local Footprint)**: All image pulls, multi-arch manifest inspections, retries, and pushes run on GitHub Actions cloud runners—saving local bandwidth, disk space, and network configuration.
- **Isolated Secrets & Permissions per User Fork**: Every user forks to `<their-username>/ocisail` so encrypted Secrets and Actions runs stay 100% isolated under their own GitHub account.
- **Adaptive Multi-Architecture Sync**: Cloud runners automatically inspect upstream manifests (`linux/amd64`, `linux/arm64`, `linux/arm/v7`, etc.). Multi-arch images are merged into a unified manifest list (`docker manifest create --amend`); single-arch upstream images degrade gracefully without failing on missing architectures.
- **Structured `workflow_dispatch` Form & Job Summary**: Trigger ad-hoc syncs directly in the GitHub Actions web UI and view normalized `Source => Target` tables right on the GitHub Actions Run Summary page.
- **Production Hardened**: Automatic exponential backoff retries on transient network errors, per-image runner disk cleanup to prevent CI disk exhaustion, and batch fault isolation with summary reports.

---

## Quick Start (Zero Local Download · Pure GitHub Actions)

> **Why fork first?**
> GitHub requires write/admin access on a repository to set encrypted Actions Secrets and trigger `workflow_dispatch`, and your private registry credentials belong strictly inside **your own** repository's Secrets. Below, even the fork and Actions activation happen remotely via `gh` with **zero local files downloaded**.

### 1. Trigger Cloud Sync via Pure `gh` CLI — Recommended

Prerequisite: Only the official [GitHub CLI (`gh`)](https://cli.github.com/) (`gh auth login`) is needed on your machine—**no** `git clone`, **no** local Docker, and **no** local Rust toolchain.

#### Step 0: One-Time Cloud Fork & Actions Enablement (Run once on first use)

These commands automatically resolve your logged-in GitHub username, fork `ocisail/ocisail` remotely without cloning anything to disk, and enable Actions workflows on the new fork (which GitHub disables by default on fresh forks):

```bash
GH_REPO="$(gh api user --jq .login)/ocisail"
gh repo fork ocisail/ocisail --clone=false --remote=false
gh api --method PUT "repos/$GH_REPO/actions/permissions" --field enabled=true
gh workflow enable sync.yml --repo "$GH_REPO"
```

*(If you already administer a dedicated org repository such as `my-org/ocisail`, skip Step 0 and set `GH_REPO="my-org/ocisail"`.)*

#### Step 1: Save or Rotate Encrypted Registry Credentials (Run once per registry or password change)

`gh secret set` encrypts your secret locally with LibSodium before saving it to **your fork's** GitHub Actions Secrets—100% safe even on public forks:

```bash
GH_REPO="$(gh api user --jq .login)/ocisail"

# Example: Save Alibaba Cloud ACR credentials into the ALIYUN profile
gh secret set ALIYUN_USERNAME --repo "$GH_REPO" --body 'your-aliyun-username'
gh secret set ALIYUN_PASSWORD --repo "$GH_REPO" --body 'your-aliyun-password'
```

> Tip: To avoid recording passwords in your local shell history (`~/.zsh_history`), pipe via stdin instead:
> `printf '%s' "$ALIYUN_PASSWORD" | gh secret set ALIYUN_PASSWORD --repo "$GH_REPO"`

#### Step 2: Run One `gh workflow run` Command to Migrate Images in the Cloud (Daily Command)

Once a profile's credentials are saved, migrating images from any directory takes a single command:

```bash
GH_REPO="$(gh api user --jq .login)/ocisail"

# Example A: Sync kubectl to Alibaba Cloud ACR Shanghai (online namespace), inheriting name & tag
gh workflow run sync.yml \
  --repo "$GH_REPO" \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0'

# Example B: Sync multiple images in one cloud job with inline => shorthands (separated by ;)
gh workflow run sync.yml \
  --repo "$GH_REPO" \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka; redis:7.4-alpine => :7.4-prod'

# Optional: Watch live cloud sync progress right in your terminal
gh run watch --repo "$GH_REPO"
```

> Build, validate, and copy ready-to-run pure `gh` commands (targeting `"$(gh api user --jq .login)/ocisail"` automatically by default) in your browser at **[https://ocisail.github.io/](https://ocisail.github.io/)**.

---

### 2. Trigger Manually in GitHub Web UI (Zero CLI)

1. Click **Fork** in the top-right corner of this repository to create `<your-username>/ocisail`.
2. Open the **Actions** tab in your fork and click **"I understand my workflows, go ahead and enable them"** once.
3. Add your target registry credentials under **Settings → Secrets and variables → Actions** (e.g., `REGISTRY_USERNAME` / `REGISTRY_PASSWORD` or `ALIYUN_USERNAME` / `ALIYUN_PASSWORD`).
4. Open **Actions → Sync Container Images → Run workflow** and fill out the structured fields:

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
| `username` / `password` | No | Temporary registry credentials (private repos only) | Uses the selected `secret_profile` secrets |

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

Point any AI coding assistant to [`https://ocisail.github.io/llms.txt`](https://ocisail.github.io/llms.txt) (or [`./llms.txt`](./llms.txt)) so it generates validated, fork-aware, zero-download `gh` cloud sync commands automatically.

## License

Released under the [MIT License](./LICENSE).
