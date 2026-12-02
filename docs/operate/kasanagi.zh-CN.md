# Kasanagi 安装、部署与操作指南

[English](kasanagi.md) · [Kasanagi 项目](../../Kasanagi/README.zh-CN.md)

先用一次性 Project 走通一遍。Project 中有 Plan、页面和带版本的段落。边注针对一版段落，发表前要核对正文和固定读者。Project 成员身份回答「这是谁的设备」，页面读者和读者群组决定「它能收到什么」。

| 用法 | 安装与部署 | 开始操作 |
|---|---|---|
| 和 Agent 交流的远控工具 | 在 Linux Agent 主机准备桌面和同版本的 `kusanagi`。要把审过的结果发给另一台设备，再部署邮箱。 | [下达任务、跟踪进度、审阅结果](#1-把-kasanagi-当作-agent-远控工具) |
| 群聊软件 | 每台设备装桌面，核对 Project 邀请，建立读者群组并接 Sprawling 邮箱。 | [邀请队友、交换边注](#2-把-kasanagi-当作群聊软件) |
| 项目管理和软件工厂 | 准备 Agent 主机、Git 检出目录和获准的角色程序。分开记录项目决策、运行和 Git 合并。 | [把计划变成可审阅的代码改动](#3-把-kasanagi-用作项目管理和软件工厂) |
| 团队协作开发并运营 Agent 公司 | 用群组共享决策，每位要派活的成员配置自己的本地 Agent，再统一核对交付。 | [双设备并行派活和验收](#4-和团队协作开发并运营-agent-公司) |

## 安装桌面和 MCP 进程

Release 提供适用的 Kasanagi 桌面 ZIP 时，先验证制品，完整解压后启动 `kasanagi-desktop`，并把同版本的 `kusanagi` 留在旁边。npm 的 `@kasanagi/cli` 和 Cargo 的 `kasanagi` 安装的是无头命令。在注册表上确认具体的 Project 版本再用。独立 pre-alpha 有自己的数据格式和迁移路径。[发布状态与迁移](../maintain/kasanagi-release.md)

只装 stdio 客户端时，先确认 Project 版已上注册表，再选一个渠道。以正式发布后的 0.19.0 为例：

```sh
npm view @kasanagi/cli@0.19.0 version
npm install --global @kasanagi/cli@0.19.0
# 或从 crates.io 安装同一个无头入口
cargo install kasanagi --version 0.19.0 --locked
kusanagi --help
```

从源码体验时，先按[仓库工具链](../CONTRIBUTING.md#0-development-tools)准备构建环境，按[桌面说明](../../Kasanagi/desktop/README.md)准备图形环境。在仓库根目录运行：

```sh
cargo build --locked -p kasanagi --bin kusanagi
cargo run --locked --manifest-path Kasanagi/desktop/Cargo.toml --target-dir target
```

本地隔离运行使用 Linux ELF 程序，需要可用的 bubblewrap namespace。配置自己的角色程序前，可以用[原生 MCP 探针](../../Kasanagi/probes/mcp/README.md)和合成数据检验启动路径。运行 `kusanagi --help` 查看 stdio 入口。Linux 桌面把 broker 票据交给获准的客户端。客户端以空参数启动 `kusanagi` 后可发现授权范围内的工具。独立启动时，工具列表为空。

## 建一个 Project，发表第一条本地边注

1. 在 **Projects** 输入新的 **Project file** 路径和口令，选择 **Create Project**。文件保留在本地，下次可从同一路径打开。
2. 在 **Plan title** 填计划名，点 **Create plan**。在 **Page title** 填页面名，点 **Create page**。在 **New paragraph** 写一段正文，点 **Add paragraph**。
3. 打开段落的页边栏，写一条边注，点 **Review readers**。核对正文、原段落版本和 **Fixed audience**。可以先点 **Cancel** 试一下草稿能否恢复，再选 **Publish note**。到这里，审过的内容已记录在本地 Project。

本地使用到这里就能开始。多人使用时继续部署邮箱、核对设备身份和读者，再从一台设备把边注投递给另一台。

## 为多台设备部署邮箱

1. 在中继主机安装 Sprawling 并启动城市。按[远程监听配置](operating.md#choosing-the-route)准备可达的 HTTPS 域名、匹配的 TLS 证书和 UDP 入站。需要收发期间保持主机和远程入口开启。
2. 创建私有存储目录和只有服务账户可读的邮箱 TOML。为每个读者群组单独定义邮箱，设置容量和保留时间，用 32 字节随机值的 64 位十六进制表示作为 capability。通过既有的可信渠道交给群组设备。[邮箱 TOML 字段和限制](../kasanagi-data-flow.md#configure-an-optional-mailbox)
3. 启动 Sprawling 时给进程设置 `KASANAGI_RELAY_CONFIG`，在城市控制台打开远程入口。每台 Kasanagi 设备在 **Page delivery** 填入同一个 HTTPS relay origin 与邮箱 capability。使用证书指纹固定时，先用部署方的可信渠道核对证书。

下面是一份含单个邮箱的 TOML 示例。替换为实际存储路径和生成的 capability：

```toml
storage = "/path/to/private/mailboxes"

[mailboxes.first_page]
capability = "<64 hex digits>"
max_bytes = 8388608
ttl_seconds = 86400
```

Unix 主机示例，路径换成实际配置：

```sh
chmod 600 "/path/to/mailboxes.toml"
KASANAGI_RELAY_CONFIG="/path/to/mailboxes.toml" sprawling up ./cities/relay
```

邮箱在配置的期限内暂存密文供对方提取。是否允许发送、谁能解密和收到什么，由两端的 Project 决定。重新打开投递面板时，如果面板没有连接信息，重新填写中继与邮箱。

## 1 把 Kasanagi 当作 Agent 远控工具

1. 在 Linux Agent 主机打开桌面，选中要交给 Agent 的段落，打开 **Run local Agent task**。填获准的 Coordinator、Secondary Agent、Worker 程序绝对路径和这次的任务。第一次可以用一次性探针，请它摘一段文字并给出来源版本。
2. 选择 **Review task**，核对正文、任务、执行程序、时限和返回设备，再启动。页边栏显示阶段和进度。需要撤回时用 **Stop Agent task**。
3. 在 **Review Agent results** 核对报告、来源版本和逐级回执。选择 **Use as draft** 后还可以编辑，再核对读者并发表。如果要追问，回到段落，在下一次 **Review task** 核对新指令。

桌面直接控制运行在当前设备上的进程。要在另一台设备看审过的结果，走下节的群组投递。要远程接入一座正在运行的 Sprawling 城市，使用 [RefRain 远程配对](operating.md#reaching-the-city-from-another-device)。

## 2 把 Kasanagi 当作群聊软件

1. Project 的所有者从 **Invitations** 创建 offer card。受邀者用 **Join by invitation** 打开，通过双方已有的可信渠道核对所有者指纹，选 **Verify and prepare request**。受邀者交回 request card，并在同一渠道核对新设备指纹。
2. 所有者填入已核对指纹和 request card，点 **Verify and create admission**。受邀者在 **Join Project** 填入 admission card、新本地文件和口令。要在读者选择框中看到其他队友，可用 **Verify Project teammates** 向所有者请求签名名单，逐个核对设备指纹后确认。
3. 所有者和每位受邀者在自己的设备各建一个 Plan 和讨论页。加入先建立 Project 成员身份，以前的材料须另行授权。各设备在新页面的 **Page readers** 选择已核对的设备。所有者在 **Page delivery** 建立 reader group，受邀设备生成 device key package 交给所有者。所有者对照指纹应用卡片，发送相应的 Welcome 给新设备。有现有读者时，另发 membership update。各设备应用对应卡片，把页面读者与当前群组对齐，再选 **Attach group to this page**。
4. 围绕一个段落写边注，先 **Review readers**，再 **Publish note**。点 **Deliver this note**，选择 **Prepare note delivery**，按提示与已验证设备交换当前 checkpoint，再填回应并 **Verify and continue**。对方在 **Page delivery** 选择 **Prepare to fetch next note** 并完成自己的核验，从 **Received notes** 查看收到的内容。要让首条边注附带原文，可以在审阅前勾选 **Include the original paragraph**。要回复，在已绑定群组的页面选一个段落写边注，并指明对应的来信。

普通读者向群组所有者取得当前 checkpoint，所有者向另一个活跃读者取得。对方暂时不在线时，可以保留草稿或读本地缓存，等对方能够答复时再投递。

## 3 把 Kasanagi 用作项目管理和软件工厂

1. 在 Agent 主机准备一个正常的 Git 检出。Project 建 Plan 和任务页面，打开 **Repository summary** 选仓库，经 **Review repository summary** 核对提交和页面读者，再 **Add reviewed summary**。后续授权以这段仓库摘要和批准的提交为依据。
2. 用一个可验收的结果派活，例如「修复一个失败的库存测试，交 diff 和测试输出」。从仓库摘要段落点 **Run local Agent task**，确认提交，并核对分别负责协调、拆解和执行的程序。
3. 查看 Coordinator 报告、Secondary Agent 与 Worker 的逐级回执。在干净检出核对提交、差异与测试结果。将通过审阅的结果采纳为草稿，发给应看的读者。代码经 Git 应用、评审，再走项目自己的 PR 流程。

需要城市记录执行过程和审过的 Git 改动时，[把仓库登记进 Sprawling](operating.md#review-and-publish-a-git-project)。先用[两次一次性代码任务](../../Kasanagi/probes/mcp/README.md#two-disposable-coding-runs)试通范围授予与回执。该测试为隔离环境准备了检出和脚本模型，实际运行时需要单独配置并核对角色的工作目录、模型连接和权限。

## 4 和团队协作开发并运营 Agent 公司

用共享 Project 保存决策和任务，读者范围变化时另建页面和读者群组。第一次试跑可以只用两台已验证的成员设备和一个合成 Git 仓库。

1. 由一位成员负责 Project 邀请，确认两台设备和共同的 Git 基线。把双方认可的要求和验收条件写入页面，各成员在自己的设备核对版本和读者。
2. 将工作拆成两个能独立验收的任务。两位成员分别启动自己的 Coordinator、Secondary Agent 和 Worker，使用独立检出。需要持续调度的工作，交给对应的 Sprawling 项目，用楼的计划、房间和交接跟踪。
3. 各自核对回执，采纳结果为草稿，再通过群组把审过的摘要或补丁交给指定读者。审阅者从干净检出应用两份改动，跑合并后的检查，再决定是否合入。
4. 把合入的提交和后续决策写回 Project。下一轮先核对当前读者、用来核验的设备和已确认的交接，再派活。

[两位成员的试跑](../kasanagi-team-workflow.md)用 Codex 和 Sprawling 各做一个 Coordinator，分别带 Mei Worker。试跑使用合成仓库和脚本模型。桌面交接和真实 Harness 的接入由不同的测试验证。

## 备份、恢复与更新

在桌面用 **Back up Project** 导出单独加密的副本，口令另外保存。用 **Restore encrypted backup** 在新路径试恢复。还原文件可以读缓存和写草稿，共享操作需由当前可信设备重新确认身份和读者范围。确认恢复成功前保留原 Project 和设备的当前 checkpoint。[Project 数据和恢复边界](../kasanagi-data-flow.md#identity-and-reader-scope) · [导入 pre-alpha 保留的历史](../maintain/kasanagi-release.md#candidate-checks)
