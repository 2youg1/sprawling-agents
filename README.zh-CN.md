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

发版前，可以先请市长规划一次文档链接检查。你给项目楼设定目标和写入范围，再把检查交给一个房间，要求报告列出每条失效链接所在的文件、行号和缺失的目标。房间里可以是原生居民，也可以通过 ACP 接入 Mei。[用 Mei 试一次链接检查](Mei/README.zh-CN.md#快速上手)。

下次回到项目，`Roadmap.md` 里有计划，`Handoff.md` 里有留给下个会话的交接记录。如果修复已经合入，还能从 Git 提交追到对应的运行和审查证据。城市的哈希链账本（Ledger）支持离线校验和重放。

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

3. 在 RefRain 里选择要做的事。读写文档时，跳过模型设置，选择「登记工作区」，从文件夹里打开 Markdown 或 PDF。要让 Agent 工作，连接模型提供方，为 `main` 选择模型，再把任务交给市长。

终端启动后显示安静宿主。先按 Esc 进入 CLI，再输入 `/web` 重新打开页面并返回安静宿主，或输入 `/quit` 停止城市。独立安装脚本、预编译包和版本验证方式见[安装指南](docs/start/getting-started.zh-CN.md#1-安装)。

## Kasanagi 完成后，团队怎样一起工作

设想你和队友在 Kasanagi 里讨论一个想法，每个人都可以带上自己的 Coordinator。它可以是你自己的市长，也可以是另一个有长期记忆的常驻 Agent。它记得你以前做过哪些决定、为什么这么选，能把相关背景带回讨论。各人的 Coordinator 也可以彼此商量，把谈妥的工作交给具体项目。

```mermaid
flowchart TD
    subgraph conversation["Kasanagi 里的团队讨论（规划中）"]
        people["你和团队成员"] <--> coordinators["各自的 Coordinator"]
    end
    coordinators -->|商定的目标| project["Orchestrator / Designer · 如 Sprawling"]
    project -->|按需派发任务| workers["Worker / Implementer · 如 Mei 或其他子代理"]
```

比如，团队商定中英文指南要一起发版。Coordinator 把这个决定带出讨论，Sprawling 这样的 Orchestrator 直接在项目文件里写下这次该交付什么、怎样验收。等到要检查链接时，它再调用 Mei 这样的 Worker 来做这一项。现在已经可以在本地运行 Sprawling 并把任务交给 Mei。[Kasanagi 桌面](Kasanagi/README.zh-CN.md)支持有版本的段落、限定读者的边注和本地授权的 Agent 任务。

## 项目地图

| 项目 | 你可以做什么 |
|---|---|
| [Sprawling](Sprawling/README.zh-CN.md) | 让多个房间并行工作，查看居民如何协作，再从城市账本重放过程。 |
| [RefRain](RefRain/README.zh-CN.md) | 在浏览器里写 Markdown、读 PDF，也能接续 Agent 会话并查看 Git 变更。 |
| [Calyx](Calyx/README.zh-CN.md) | 从终端给房间派活、中断当前运行，或在 RefRain 打开同一座城市。 |
| [Mei](Mei/README.zh-CN.md) | 只用一个持久的 Python 工具；自己掌控工具，也能接成 ACP 子代理。 |
| [Kasanagi](Kasanagi/README.zh-CN.md) | 围绕项目讨论，向选定的读者分享加密边注，审阅已授权 Agent 交回的任务。 |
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
