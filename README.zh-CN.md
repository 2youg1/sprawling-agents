# *Sprawling* 🏙️

Sprawling 让一队 Agent 在你的机器上共用一座城市。每个项目有自己的楼，Agent 在房间里分工。提示词和交接记录都是你能打开、编辑的纯文本文件。

<p><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a></p>

<p>
  <a href="https://crates.io/crates/sprawling"><img src="https://img.shields.io/crates/v/sprawling?color=9f5f37&amp;labelColor=3d444d&amp;style=flat-square" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/sprawling"><img src="https://img.shields.io/static/v1?label=npm&amp;message=sprawling&amp;color=a45953&amp;labelColor=3d444d&amp;style=flat-square" alt="npm"></a>
  <a href="https://docs.rs/sprawling"><img src="https://img.shields.io/docsrs/sprawling?label=docs.rs&amp;style=flat-square&amp;labelColor=3d444d" alt="docs.rs"></a> ·
  <a href="https://zread.ai/2youg1/sprawling-agents"><img src="https://img.shields.io/static/v1?label=Ask&amp;message=Zread&amp;color=00837e&amp;labelColor=3d444d&amp;style=flat-square" alt="Ask Zread"></a>
  <a href="https://deepwiki.com/2youg1/sprawling-agents"><img src="https://img.shields.io/static/v1?label=Ask&amp;message=DeepWiki&amp;color=3877a8&amp;labelColor=3d444d&amp;style=flat-square" alt="Ask DeepWiki"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/2youg1/sprawling-agents?color=6f6f6f&amp;labelColor=3d444d&amp;style=flat-square" alt="License"></a>
  <a href="https://github.com/2youg1/sprawling-agents/releases"><img src="https://img.shields.io/github/v/release/2youg1/sprawling-agents?include_prereleases&amp;style=flat-square&amp;labelColor=3d444d&amp;color=6f6f6f" alt="Release"></a>
</p>

<a name="核心特色与设计亮点"></a>

## 能用它做什么

假设项目准备发版，你想知道使用指南里有哪些失效链接。你的验收条件很简单，每条记录都要列出源文件、行号和缺失的目标。从提出要求到拿回报告，城里有三层分工。

| 分工 | 谁负责 | 这项任务怎么走 |
|---|---|---|
| 协调项目 | 市长（`hall/mayor`） | 读项目路线图和上次交接，把目标分成各栋楼要做的事，将计划写进 `Roadmap.md`。 |
| 调度工作 | 城市宿主 | 你给项目楼设定常设目标后，宿主把工作派到房间。楼里的 `RULES.toml` 由你设定写入范围和审查规则。 |
| 执行任务 | 房间里的居民 | 居民检查链接，交回报告。可以用原生居民，也可以把 Mei 作为 ACP Agent 接进这个房间。 |

下次回来时，打开 `Handoff.md` 就能看到从哪里接手。如果修复已经合入，还可以从 Git 提交追到对应的运行和审查证据。城市的哈希链账本（Ledger）支持离线校验和重放。

如果手头只有这一项任务，也可以在终端里直接交给 Mei，或让你常用的 Agent 调用它。[用 Mei 试一次链接检查](Mei/README.zh-CN.md#快速上手)。

当前源码版本为 <!-- xtask:begin workspace_version -->0.18.3<!-- xtask:end -->。

<p align="center">
  <a href="docs/images/city-overview.webp"><img alt="演示城市的总览，显示 City Hall、两栋项目楼和已完成的运行" src="docs/images/city-overview.webp" width="100%"></a>
  <br><sub>演示城市里有两栋项目楼。总览展示各楼的运行情况。</sub>
</p>

## 快速开始

1. 用 Bun 安装 Sprawling。

   ```sh
   bun install --global sprawling@latest
   ```

2. 打开新终端，启动第一座城市。如果找不到 `sprawling`，运行 `bun pm bin --global`，并把返回的目录加入 `PATH`。

   ```sh
   sprawling up ./cities/first
   ```

3. 在浏览器里连接一个模型 provider，为 `main` 选择模型，再把第一项任务交给 Mayor。

终端启动后显示安静宿主。先按 Esc 进入 CLI，再输入 `/web` 重新打开页面并返回安静宿主，或输入 `/quit` 停止城市。独立安装脚本、预编译包和版本验证方式见[安装指南](docs/start/getting-started.zh-CN.md#1-安装)。

## 项目地图

| 项目 | 你可以做什么 |
|---|---|
| [Sprawling](Sprawling/README.zh-CN.md) | 带一队 Agent 分工和交接，再从 Git 提交追到运行和验收。 |
| [RefRain](RefRain/README.zh-CN.md) | 在浏览器里写 Markdown、读 PDF，也能接续 Agent 会话并查看 Git 变更。 |
| [Calyx](Calyx/README.zh-CN.md) | 留在终端里读长输出，输入框一直在手边。 |
| [Mei](Mei/README.zh-CN.md) | 只用一个持久的 Python 工具；自己掌控工具，也能接成 ACP 子代理。 |
| [Kasanagi](Kasanagi/README.zh-CN.md) | 规划中的跨机器协作组件，尚未迁入。 |
| [Tools](Tools/README.zh-CN.md) | 检查、重放、测量和打包；这些工具不随产品发布。 |

## 文档

[文档索引](docs/README.md) · [模型阅读入口](LLM.md)

### 使用与扩展 Sprawling

- [上手指南](docs/start/getting-started.zh-CN.md) · [English](docs/start/getting-started.md)
- [日常运行](docs/operate/operating.md)
- [工具与 Agent 集成](docs/integrate/integrations.md) · [CLI 与 Wire 参考](docs/wire.md)

### 参与贡献

- [架构](docs/ARCHITECTURE.md) · [贡献指南](docs/CONTRIBUTING.md) · [Agent 工作规范](AGENTS.md)

<a name="来源与致谢"></a>

## 发布与项目信息

- [发布记录](docs/CHANGELOG.md)
- <a name="代码签名政策"></a> [校验版本与代码签名](docs/start/getting-started.zh-CN.md#选一个版本核对来源)
- [报告安全问题](docs/SECURITY.md) · [来源和许可](docs/third-party.md)
- <a name="为什么做它"></a> [项目缘起](Sprawling/background.zh-CN.md)
