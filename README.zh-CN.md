# ocisail

[English](./README.md) | 简体中文 | [官方网站](https://ocisail.github.io/) | [AI 提示词 (`llms.txt`)](./llms.txt) | [下载二进制 Releases](https://github.com/ocisail/ocisail/releases)

[![CI](https://github.com/ocisail/ocisail/actions/workflows/ci.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/ci.yml)
[![Sync Workflow](https://github.com/ocisail/ocisail/actions/workflows/sync.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/sync.yml)
[![Release](https://github.com/ocisail/ocisail/actions/workflows/release.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)

**`ocisail`** 是一个**专为快速利用 GitHub Actions 进行跨仓容器镜像迁移，同时完整具备单文件二进制本机/内网直连迁移能力**的多架构 OCI 镜像同步工具（纯 Rust 标准库编写，零第三方依赖）。

在实际开发与运维中，**本机往往没有安装或启动 Docker**，或者本机网络拉取海外镜像缓慢。`ocisail` 采用**「云端 Actions 远程调度 + 单二进制直连同步」双栖架构**，支持向 **阿里云 ACR、华为云 SWR、腾讯云 TCR、Docker Hub、GHCR、Quay.io、Harbor、AWS ECR、Google Artifact Registry** 及任意私有仓库迁移多架构镜像：

| 使用方式 | 本机需要 Docker？ | 本机需要安装什么？ | 最佳适用场景 |
| :--- | :---: | :---: | :--- |
| **1. `ocisail dispatch`（二进制调度 Actions）** | **不需要** | 单个预编译 `ocisail` 二进制 + `gh` | **高频换仓首选**：本机毫秒级校验 OCI 简写、自动云端 Fork 并激活 Actions、自动加密写 Secret 并实时 `--watch` 云端日志 |
| **2. 纯 `gh` 命令 / GitHub 网页表单** | **不需要** | **0 下载**（仅 `gh` 或浏览器） | **零安装即用**：在任何临时终端直接用 `gh workflow run` 或浏览器表单驱动云端 Actions 迁移 |
| **3. `ocisail sync`（二进制本机/内网直推）** | 需要 Docker | 单个预编译 `ocisail` 二进制 | **有 Docker 的主机 / 企业内网跳板机 / 自建 CI**：不经过 GitHub，直接由单文件二进制在本机拉取、合并多架构 Manifest 并推送 |

---

## 核心特性

- **本机无 Docker 照样极速迁移**：`ocisail dispatch` 无需本机安装 Docker，无需手工 `git clone` 仓库；首次运行自动在你的 GitHub 账号下零克隆创建云端 Fork、自动开启 Actions 权限、加密上传凭据并触发云端同步。
- **单文件二进制直连同步（`ocisail sync`）**：同一个零依赖二进制既在 GitHub Actions 云端运行，也可直接装在任意有 Docker 的 Linux / macOS / Windows 主机或企业内网节点独立完成多架构镜像搬运。
- **自适应多架构 Manifest 引擎**：自动通过 `docker manifest inspect --verbose` 探测上游架构（`linux/amd64`、`linux/arm64`、`linux/arm/v7` 等），多架构镜像通过 `--amend` 幂等合并，单架构镜像自动优雅直推，绝不报 `no matching manifest` 崩溃。
- **严格四元组规范 + 智能简写继承**：清晰拆分 **域名（Registry）**、**命名空间（Namespace）**、**镜像名（Repository）**、**标签（Tag）**；省略项自动复用源镜像名与源 Tag。
- **生产级可靠性**：指数退避网络重试（`--retries`）、自动磁盘回收（`--cleanup` 防爆盘）、批次单条失败隔离与 GitHub Actions Run Summary 汇总报表。

---

## 快速开始

### 方式一：单文件二进制驱动云端 GitHub Actions（本机无需 Docker · 最顺手）

一行命令安装预编译单文件二进制（无需安装 Rust 或 Docker，支持 macOS Apple Silicon / Intel 与 Linux x64 / ARM64；Windows 可在 [Releases](https://github.com/ocisail/ocisail/releases) 下载）：

```bash
curl -fsSL https://ocisail.github.io/install.sh | sh
```

随后在**任意目录**（无需克隆仓库、无需填 `--github-repo`）直接执行 `ocisail dispatch`：

```bash
# 首次运行会自动云端 Fork 到 <你的GitHub账号>/ocisail、自动开启 Actions、加密写入 ALIYUN 凭据并实时跟踪云端日志
ocisail dispatch \
  --registry acr:cn-shanghai \
  --namespace online \
  --naming leaf \
  --profile ALIYUN \
  --username '你的阿里云镜像仓库用户名' \
  --password '你的阿里云镜像仓库密码' \
  --watch \
  registry.k8s.io/kubectl:v1.32.0
```

凭据写入过一次后，后续再同步无需重复传 `--username` 和 `--password`：

```bash
ocisail dispatch \
  --registry acr:cn-shanghai \
  --namespace online \
  --naming leaf \
  --profile ALIYUN \
  --watch \
  registry.k8s.io/kubectl:v1.32.0 "apache/kafka:4.4.0 => kafka"
```

> 提示：若不想在终端历史记录中留存明文密码，把 `--password '...'` 换成 `printf '%s' "$PASS" | ocisail dispatch ... --password-stdin` 即可。想先在本机仅预览映射结果（同样无需 Docker），把 `dispatch` 换成 `plan`。

---

### 方式二：纯官方 `gh` 命令或网页表单（本机零下载 · 本机无需 Docker）

如果临时机器上不想安装 `ocisail` 二进制，直接使用官方 `gh` 命令即可驱动云端 Actions：

```bash
GH_REPO="$(gh api user --jq .login)/ocisail"

# 0. 首次初始化（仅需跑 1 次：零克隆云端 Fork 并开启新 Fork 默认关闭的 Actions）
gh repo fork ocisail/ocisail --clone=false --remote=false
gh api --method PUT "repos/$GH_REPO/actions/permissions" --field enabled=true
gh workflow enable sync.yml --repo "$GH_REPO"

# 1. 加密保存凭据到你自己 Fork 的仓库（首次或换密码时跑 1 次）
gh secret set ALIYUN_USERNAME --repo "$GH_REPO" --body '你的阿里云用户名'
gh secret set ALIYUN_PASSWORD --repo "$GH_REPO" --body '你的阿里云密码'

# 2. 日常一条命令触发云端同步
gh workflow run sync.yml \
  --repo "$GH_REPO" \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka'
```

或者完全不用命令行：点击右上角 **Fork** → 在自己仓库 **Actions** 页签点击开启工作流 → 进入 **Sync Container Images → Run workflow** 按结构化表单填写即可（也可在 **[https://ocisail.github.io/](https://ocisail.github.io/)** 在线校验并一键生成命令）。

---

### 方式三：单文件二进制本机 / 内网直接迁移（`ocisail sync` · 需本机 Docker）

当运行环境本身装有 Docker（例如企业内网 Harbor 跳板机、云服务器或自建 CI Runner）时，直接使用 `ocisail sync` 在本机完成多架构拉取、合并与推送：

```bash
# 1. 先做离线规范校验与 Source => Target 映射预览
ocisail plan \
  --registry harbor.internal.company.com:8443 \
  --namespace platform/infra \
  --naming preserve \
  clickhouse:26.9 "apache/kafka:4.4.0 => :4.4.0-verified"

# 2. 本机直接执行多架构拉取、Manifest --amend 合并推送与本地层清理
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

## 目标仓库域名简写预设（Presets）

| 简写语法 | 自动展开的标准域名 | 层级规范约束 |
| :--- | :--- | :--- |
| `acr:<region>` / `aliyun:<region>` | `registry.<region>.aliyuncs.com` | `<命名空间>/<单层镜像名>:<tag>` |
| `swr:<region>` / `huawei:<region>` | `swr.<region>.myhuaweicloud.com` | `<组织名>/<单层镜像名>:<tag>` |
| `tcr` | `ccr.ccs.tencentyun.com` | `<命名空间>/<单层镜像名>:<tag>` |
| `dockerhub` / `hub` / `docker` | `docker.io` | `<用户名或组织>/<单层镜像名>:<tag>` |
| `ghcr` | `ghcr.io` | `<用户名或组织>/<单层或多层路径>:<tag>` |
| `quay` | `quay.io` | `<命名空间>/<单层镜像名>:<tag>` |
| `ecr:<account>.<region>` | `<account>.dkr.ecr.<region>.amazonaws.com` | `[<前缀>/]<镜像路径>:<tag>` |
| `gar:<location>` | `<location>-docker.pkg.dev` | `<项目>/<仓库>/<镜像名>:<tag>` |

---

## 镜像名与 Tag 简写复用规则一览

假设目标指定了 `--registry acr:cn-shanghai --namespace online`：

| 规则写法 | 解析后的规范目标镜像地址 | 自动复用了哪些部分？ |
| :--- | :--- | :--- |
| `nginx` | `registry.cn-shanghai.aliyuncs.com/online/nginx:latest` | 域名、命名空间、镜像名 `nginx`、默认 `latest` |
| `apache/kafka:4.4.0` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0` | 域名、命名空间、展平镜像名、源 Tag `4.4.0` |
| `apache/kafka:4.4.0` *（配合 `--naming leaf`）* | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | 域名、命名空间、纯短名 `kafka`、源 Tag `4.4.0` |
| `apache/kafka:4.4.0 => kafka` | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | 域名、命名空间、源 Tag `4.4.0` |
| `apache/kafka:4.4.0 => :4.4.0-prod` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0-prod` | 域名、命名空间、源镜像名 |
| `apache/kafka:4.4.0 => infra/kafka:prod` | `registry.cn-shanghai.aliyuncs.com/infra/kafka:prod` | 仅复用全局域名 |
| `apache/kafka:4.4.0 => dockerhub/myuser/` | `docker.io/myuser/apache-kafka:4.4.0` | 末尾 `/` 表示同时自动复用源镜像名与源 Tag |
| `ghcr.io/org/app@sha256:0123456789ab...` | `registry.cn-shanghai.aliyuncs.com/online/org-app:sha256-0123456789ab` | 纯 Digest 源自动派生确定性 Tag，防止误覆盖 `:latest` |

---

## 多仓库凭据档案（Secret Profiles）

| Profile 名称 | 用户名 Secret | 密码 / Token Secret |
| :--- | :--- | :--- |
| `DEFAULT` | `REGISTRY_USERNAME` | `REGISTRY_PASSWORD` |
| `ALIYUN` | `ALIYUN_USERNAME` | `ALIYUN_PASSWORD` |
| `HUAWEI` | `HUAWEI_USERNAME`（兼容 `SWR_USERNAME`） | `HUAWEI_PASSWORD`（兼容 `SWR_PASSWORD`） |
| `DOCKERHUB` | `DOCKERHUB_USERNAME`（兼容 `DOCKER_USERNAME`） | `DOCKERHUB_PASSWORD`（兼容 `DOCKER_PASSWORD`） |
| `GHCR` | `GHCR_USERNAME`（缺省自动取 `github.actor`） | `GHCR_PASSWORD`（兼容 `GHCR_TOKEN`） |
| `HARBOR` | `HARBOR_USERNAME` | `HARBOR_PASSWORD` |
| `CUSTOM` | `CUSTOM_USERNAME` | `CUSTOM_PASSWORD` |

---

## 从源码编译与开发校验

```bash
cargo build --release
cargo fmt --all -- --check
cargo clippy --all-targets -- -W clippy::all -W clippy::pedantic -D warnings
cargo test --all-targets
```

## AI 助手上下文规范（`llms.txt`）

将 [`https://ocisail.github.io/llms.txt`](https://ocisail.github.io/llms.txt) 提供给任意 AI 编程助手，AI 可根据你本机是否有 Docker 自动生成 `ocisail dispatch`、纯 `gh` 或 `ocisail sync` 规范命令。

## 开源协议

基于 [MIT License](./LICENSE) 开源。
