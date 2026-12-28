# ocisail

[English](./README.md) | 简体中文 | [官方网站](https://ocisail.github.io/) | [AI 提示词 (`llms.txt`)](./llms.txt)

[![CI](https://github.com/ocisail/ocisail/actions/workflows/ci.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/ci.yml)
[![Sync Workflow](https://github.com/ocisail/ocisail/actions/workflows/sync.yml/badge.svg)](https://github.com/ocisail/ocisail/actions/workflows/sync.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Cloud First](https://img.shields.io/badge/GitHub%20Actions-云端执行%20%7C%20本机零下载-0ea5e9.svg)](./.github/workflows/sync.yml)

**`ocisail`** 是一个**以 GitHub Actions 云端执行为核心、本机零下载**的多架构 OCI 容器镜像迁移与同步项目（云端内核由零第三方依赖的高性能 Rust 编写，CI 节点 1 秒即编即跑）。

**本机无需克隆仓库、无需下载任何二进制、无需安装 Docker 或 Rust**：只需使用官方 GitHub CLI（`gh`）在任意目录下执行一条命令（或在 GitHub 网页点一下 `Run workflow`），即可由云端 GitHub Actions 高速拉取上游镜像并推送至 **阿里云 ACR、华为云 SWR、腾讯云 TCR、Docker Hub、GHCR、Quay.io、Harbor、AWS ECR、Google Artifact Registry** 及各类私有镜像仓库。

它专为解决两个高频痛点而设计：
1. **本机零下载 · 纯 `gh` 命令免开网页极速换仓**：频繁切换目标仓库或账号密码时，无需去 GitHub 网页反复点开 Settings → Secrets 手工编辑；直接用原生 `gh secret set`（客户端公钥加密）+ `gh workflow run` 即可远程驱动云端迁移。
2. **严格规范化四元组 + 智能简写复用**：将目标拆分为清晰的 **域名（Registry）**、**命名空间（Namespace）**、**镜像名（Repository）**、**标签（Tag）** 并执行严格 OCI 规范校验；省略镜像名或 Tag 时自动复用被复制源镜像的对应属性。

---

## 核心特性

- **纯云端零本地负担**：镜像拉取、多架构合并、重试与推送全部在 GitHub Actions 云端节点完成，不占本机带宽与磁盘，不受本机网络环境限制。
- **自适应多架构同步**：云端自动通过 `docker manifest inspect --verbose` 探测上游镜像实际支持的架构（`linux/amd64`、`linux/arm64`、`linux/arm/v7` 等）。多架构镜像通过 `--amend` 幂等合并为统一 Manifest List；仅发布单架构的上游镜像自动优雅降级直推，彻底告别 `no matching manifest for linux/arm64` 崩溃。
- **原生 `gh` 加密调度**：支持直接通过 `gh secret set` 客户端加密写入多套凭据档案（`ALIYUN`、`DOCKERHUB`、`HUAWEI`、`GHCR`、`HARBOR` 等），再用 `gh workflow run` 秒级切换目标仓库。
- **结构化 GitHub Actions 网页表单**：同样支持零命令行在浏览器端填写 `registry`、`namespace`、`repository`、`tag`、`naming`、`platforms`、`secret_profile` 触发同步，并在 Actions Summary 页面自动生成 `Source => Target` 规范化映射汇总表。
- **生产级可靠性**：网络抖动指数退避自动重试、云端 Runner 磁盘空间自动回收（防止大镜像爆盘）、批处理单条失败隔离与完整汇总报表。

---

## 快速开始（本机零下载 · 纯 GitHub Actions 云端执行）

> 前置条件：本机仅需安装并登录官方 [GitHub CLI (`gh`)](https://cli.github.com/)（`gh auth login`），**不需要** `git clone` 本项目，**不需要**本机有 Docker 或 Rust。
> 如果你是外部开源用户，先执行一行 `gh repo fork ocisail/ocisail --clone=false` 即可在云端创建属于你自己的同步仓库（同样零本地下载），随后将下方 `--repo` 换成 `<你的GitHub用户名>/ocisail`。

### 方式一：纯 `gh` 命令驱动云端同步（首选推荐）

#### 第 1 步：写入或更换目标仓库加密凭据（首次使用或换密码时执行一次）

`gh secret set` 会在本机使用 LibSodium 公钥加密后再上传到 GitHub Actions Secrets，即使你的仓库是公开仓库（Public）也 100% 安全：

```bash
# 示例：保存阿里云镜像仓库凭据到 ALIYUN 档案（直接写在 --body 单引号内）
gh secret set ALIYUN_USERNAME --repo ocisail/ocisail --body '你的阿里云镜像仓库用户名'
gh secret set ALIYUN_PASSWORD --repo ocisail/ocisail --body '你的阿里云镜像仓库密码'
```

> 若不想让密码留在本地终端历史记录（`~/.zsh_history`）中，可改用标准输入传入：
> `printf '%s' "$ALIYUN_PASSWORD" | gh secret set ALIYUN_PASSWORD --repo ocisail/ocisail`

#### 第 2 步：一条 `gh workflow run` 让云端 GitHub Actions 替你迁移镜像

凭据保存过一次后，日常迁移只需一条命令（任意目录下直接运行）：

```bash
# 示例 A：将 kubectl 同步到阿里云 ACR 上海 online 命名空间（自动复用镜像名 kubectl 与 Tag v1.32.0）
gh workflow run sync.yml \
  --repo ocisail/ocisail \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0'

# 示例 B：一次同步多个镜像，并用 => 简写按需改名或改 Tag（多条规则用分号 ; 分隔）
gh workflow run sync.yml \
  --repo ocisail/ocisail \
  --raw-field registry=acr:cn-shanghai \
  --raw-field namespace=online \
  --raw-field naming=leaf \
  --raw-field secret_profile=ALIYUN \
  --raw-field 'images=registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka; redis:7.4-alpine => :7.4-prod'

# 可选：在终端实时查看云端 GitHub Actions 同步进度与日志
gh run watch --repo ocisail/ocisail
```

#### 附：换目标仓库 + 写密码 + 触发云端同步（一段式组合命令）

如果临时要换一个全新的目标仓库（例如切到 Docker Hub 或华为云 SWR），可以直接一段命令搞定：

```bash
gh secret set REGISTRY_USERNAME --repo ocisail/ocisail --body '你的目标仓库用户名' && \
gh secret set REGISTRY_PASSWORD --repo ocisail/ocisail --body '你的目标仓库密码' && \
gh workflow run sync.yml \
  --repo ocisail/ocisail \
  --raw-field registry=dockerhub \
  --raw-field namespace=myuser \
  --raw-field naming=leaf \
  --raw-field 'images=clickhouse:26.9; apache/kafka:4.4.0'
```

> 也可以随时打开在线可视化生成器 **[https://ocisail.github.io/](https://ocisail.github.io/)**：在网页里填好目标仓库与镜像，浏览器会实时校验 OCI 规范、预览最终目标地址，并一键复制上述纯 `gh` 命令。

---

### 方式二：在 GitHub Actions 网页端手动触发（零命令行）

进入 GitHub 仓库页面 **Actions → Sync Container Images → Run workflow**，按规范表单填写即可：

| 表单字段 | 必填 | 填写示例 | 留空时的默认行为 |
| :--- | :---: | :--- | :--- |
| `images` | 否 | `registry.k8s.io/kubectl:v1.32.0; apache/kafka:4.4.0 => kafka` | 自动读取仓库根目录的 [`images.txt`](./images.txt) |
| `registry` | 是* | `acr:cn-shanghai`、`dockerhub`、`ghcr`、`swr:cn-east-3`、`harbor.company.com` | 回退读取 `REGISTRY_DOMAIN` 变量 |
| `namespace` | 视仓库而定 | `online` | 回退读取 `REGISTRY_NAMESPACE` |
| `repository` | 否 | `custom-kafka` | **自动复用被复制源镜像的名字**（按 `naming` 策略） |
| `tag` | 否 | `4.4.0-prod` | **自动复用被复制源镜像的 Tag**（未带 Tag 默认 `latest`） |
| `naming` | 否 | `auto` / `flatten` / `leaf` / `preserve` | `auto`（展平为单层安全名：`apache/kafka` → `apache-kafka`） |
| `platforms` | 否 | `auto` / `linux/amd64,linux/arm64` / `all` | `auto`（自动同步源镜像具备的 `amd64` / `arm64`） |
| `secret_profile` | 否 | `DEFAULT`、`ALIYUN`、`DOCKERHUB`、`GHCR`、`HUAWEI`、`HARBOR` | `DEFAULT`（读取 `REGISTRY_USERNAME` / `REGISTRY_PASSWORD`） |
| `username` / `password` | 否 | 临时仓库登录用户名与密码/Token（私有仓库适用） | 自动使用所选 `secret_profile` 下的加密凭据 |

---

## 目标仓库域名简写预设（Presets）

`registry` 字段既可以直接填写完整标准域名（如 `harbor.example.com:8443` 或阿里云企业版实例域名），也可以使用内置简写：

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

假设传入了 `registry=acr:cn-shanghai`、`namespace=online`：

| `images` 规则写法 | 云端解析后的规范目标镜像地址 | 自动复用了哪些部分？ |
| :--- | :--- | :--- |
| `nginx` | `registry.cn-shanghai.aliyuncs.com/online/nginx:latest` | 域名、命名空间、镜像名 `nginx`、默认 `latest` |
| `apache/kafka:4.4.0` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0` | 域名、命名空间、展平镜像名、源 Tag `4.4.0` |
| `apache/kafka:4.4.0` *（配合 `naming=leaf`）* | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | 域名、命名空间、纯短名 `kafka`、源 Tag `4.4.0` |
| `apache/kafka:4.4.0 => kafka` | `registry.cn-shanghai.aliyuncs.com/online/kafka:4.4.0` | 域名、命名空间、源 Tag `4.4.0` |
| `apache/kafka:4.4.0 => :4.4.0-prod` | `registry.cn-shanghai.aliyuncs.com/online/apache-kafka:4.4.0-prod` | 域名、命名空间、源镜像名 |
| `apache/kafka:4.4.0 => infra/kafka:prod` | `registry.cn-shanghai.aliyuncs.com/infra/kafka:prod` | 仅复用全局域名 |
| `apache/kafka:4.4.0 => dockerhub/myuser/` | `docker.io/myuser/apache-kafka:4.4.0` | 末尾 `/` 表示同时自动复用源镜像名与源 Tag |
| `ghcr.io/org/app@sha256:0123456789ab...` | `registry.cn-shanghai.aliyuncs.com/online/org-app:sha256-0123456789ab` | 纯 Digest 源自动派生确定性 Tag，防止误覆盖 `:latest` |

---

## 多仓库凭据档案（Secret Profiles）

如果有几个固定常用的目标仓库，可以用 `gh secret set` 一次性写入对应前缀的 Secrets，之后仅需通过 `--raw-field secret_profile=<名称>` 秒级切换目标仓库，无需重复传密码：

| `secret_profile` 名称 | 用户名 Secret | 密码 / Token Secret |
| :--- | :--- | :--- |
| `DEFAULT` | `REGISTRY_USERNAME` | `REGISTRY_PASSWORD` |
| `ALIYUN` | `ALIYUN_USERNAME` | `ALIYUN_PASSWORD` |
| `HUAWEI` | `HUAWEI_USERNAME`（兼容 `SWR_USERNAME`） | `HUAWEI_PASSWORD`（兼容 `SWR_PASSWORD`） |
| `DOCKERHUB` | `DOCKERHUB_USERNAME`（兼容 `DOCKER_USERNAME`） | `DOCKERHUB_PASSWORD`（兼容 `DOCKER_PASSWORD`） |
| `GHCR` | `GHCR_USERNAME`（缺省自动取 `github.actor`） | `GHCR_PASSWORD`（兼容 `GHCR_TOKEN`） |
| `HARBOR` | `HARBOR_USERNAME` | `HARBOR_PASSWORD` |
| `CUSTOM` | `CUSTOM_USERNAME` | `CUSTOM_PASSWORD` |

---

## 进阶：内网自建节点离线运行（可选）

本项目中的 Rust 源码默认由 GitHub Actions 自动编译调用，日常使用**完全无需下载或编译**。仅当你需要将同步引擎部署到无法访问 GitHub Actions 的企业内网跳板机或自建 CI 节点时，才可将其作为独立二进制使用：

```bash
cargo build --release
./target/release/ocisail plan --registry harbor.internal.com --namespace infra clickhouse:26.9
```

## AI 助手上下文提示词（`llms.txt`）

仓库根目录与官网均内置了面向 AI 助手的上下文规范文件 [`llms.txt`](https://ocisail.github.io/llms.txt)。将其链接发给任意 AI 助手，AI 即会自动为你生成**零下载的纯 `gh` 云端同步命令**与简写映射规则。

## 开源协议

本项目基于 [MIT License](./LICENSE) 开源。
