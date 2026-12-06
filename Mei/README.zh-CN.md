# Archetype:Mei

[English](README.md) · [简体中文](README.zh-CN.md)

Mei 是一个只有 `python` 工具的无头 Agent。你可以直接给它任务，也可以留在惯用的 Agent 里，让那个 Agent 把工作目录、要查的问题和验收条件交给 Mei。

Rust 核心通过 Magpie 把任务发给模型。一次运行中的 Python 调用按顺序共用同一个解释器。模型可以先读文件，把解析出的数据存在变量里，下一次调用再用这些数据计算。需要现成的命令行工具时，用 `subprocess` 调用。要看图时，用 `show_image(path)`。每次开启新会话时，如果工作区顶层有 `AGENTS.md`，Mei 会自动读取它，把里面的项目指令放在首条消息中、你的任务之前。陌生仓库里的指令可能改变任务方向，让 Mei 以你的账户权限运行 Python。请先用一次性副本，读一遍这份文件，只保留你信任的项目指令。

## 为什么我想把 Worker 做小

假设我们决定中英文指南同步发版，我希望下次和队友聊起这件事时，自己的 Coordinator 还记得当初为什么这么选。等到真要查链接时，告诉 Mei 该查哪个目录，再给一行合格报告的样子，它就有足够的信息开工了。等 Kasanagi 接入后，我希望每个人都能带着自己的市长或别的常驻 Agent 一起讨论。各人的 Coordinator 把谈妥的工作交给 Sprawling 这样的 Orchestrator / Designer，由它直接在项目文件里做设计，需要实施时再调用 Mei 这样的 Worker / Implementer。[完整的协作设想](../README.zh-CN.md#kasanagi-完成后团队怎样一起工作)。

这也决定了 Mei 该内置什么。两种语言要一起发版，这条约定值得写进项目，下次换个人或换个 Agent 都能读到、改动它。至于这次怎么查链接，Python 可以直接读 Markdown，也可以调用项目已经在用的检查器。将来团队换了检查器，改仓库里的指令就能接着用同一个 Worker。这是我想从极简 Harness 里得到的可预测性。

按文档样例用 `o200k_base` 计数，内置系统提示词和工具定义合计 446 个 token。工作区指令、会话历史以及供应商追加的内容另计。[查看完整提示词、工具定义和计数口径](TOOL-CONTRACT.zh-CN.md)。

> **安全优先：** Mei 没有沙箱、权限提示或撤销。生成的 Python 可以读写文件、访问网络，并以当前账户权限运行命令。只用于一次性项目副本和单独、可撤销且有限额的 API key。不要提供私密数据、重要凭证或项目唯一副本。

## 快速上手

先打开 [Magpie](https://usemagpie.ai) 并选好模型路由，然后安装：

```sh
bun install --global @sprawling/mei@latest
```

在一个空的临时目录里新建 `README.md`，写入下面这一行。它指向一份还没放进目录的中文说明，正好用来检查 Mei 能否找出失效链接。

```markdown
[简体中文](README.zh-CN.md)
```

在这个目录打开新终端，运行检查。如果终端找不到 `mei`，见[安装章节的 PATH 设置](#安装)。

```sh
mei -p "用 Python 检查 README.md 里的本地文件链接。每个缺失文件只输出一行，格式为 source:line -> target。保留所有文件原样。"
```

标准输出里应当只有 `README.md:1 -> README.zh-CN.md`。脚本可以直接读取这一行，消息日志则写到标准错误。通过 Bun 安装后，在终端单独运行 `mei` 就能打开 [Calyx](../Calyx/README.zh-CN.md) 继续交互。

### 把同一项检查交给子代理

你常用的 Agent 可以通过 Agent Client Protocol（ACP）派发这项检查。Sprawling 从 Git 仓库导入已提交的文件。先在快速上手用的临时目录里提交示例（Git 需要已配置作者姓名和邮箱）。

```sh
git init
git add -- README.md
git commit -m "Add link-check example"
```

启动[本地城市](../README.zh-CN.md#快速开始)，选择「新建／导入工作区」，填写示例仓库的绝对路径，把项目楼命名为 `docs`，使用默认的 minimal 模板。从这栋楼的一个房间打开 ACP 页面，粘贴 `mei --acp`，核对启动命令并选择「添加并在此使用」。这一步允许城市启动 Mei。运行期间，Mei 会以操作系统账户的权限直接执行模型选择的 Python 调用，过程中没有逐次确认。请用权限受限的账户运行，只给它这项任务所需的文件和凭证。

Mei 从这次运行的工作树根目录启动。把同一项检查派给房间，指定输入文件为 `docs/README.md`，要求相对于该文件解析链接。预期结果是 `docs/README.md:1 -> README.zh-CN.md`，可以打开第 1 行核对。城市负责调度，Magpie 提供模型路由。[ACP 配置与支持的操作](../docs/integrate/integrations.md#run-any-acp-agent-as-a-resident)。

## 安装

| 方式 | 命令 | 得到什么 |
|---|---|---|
| Bun | `bun install --global @sprawling/mei@latest` | npm 包同时携带无头 `mei` 核与 Calyx 面，并提供 `mei`、`calyx` 两个命令。TTY 下 `mei` 进入 Calyx；`mei -p`、`mei --acp` 与管道仍走无头。`bunx @sprawling/mei` 可不安装直接跑一次。 |
| [GitHub Releases](https://github.com/2youg1/sprawling-agents/releases) | 解压对应平台的 Mei 发布包。 | 同一目录下有 `mei` 和 `calyx`，交互时直接运行 `calyx`。 |
| crates.io | `cargo install sprawling-mei --locked` | 只装无头 `mei` 核。TTY 下无 `-p` 的 `mei` 会以 `E_MEI_USAGE` 拒绝并指向本说明：此通道没有 Calyx 面。交互请用 Bun 或源码构建。 |

Bun 全局安装后，**新开终端**再运行 `mei` 或 `calyx`。包的 `bin` 字段已足够：Bun 会把两个名字链进它的 global bin，**不依赖**生命周期脚本。若新壳找不到命令，先跑 `bun pm bin --global`，再（仅当前会话）：

```sh
export PATH="$(bun pm bin --global):$PATH"
```

把该目录写进登录壳会读的文件，之后新终端才一直可用。若 Bun 执行了包的 postinstall，它还可能在 `~/.local` 下的 bin 目录放包装器并打印同样的 **Fix your PATH**；生命周期被跳过时，上面的 global bin PATH 修复仍然有效。用同一条 Bun 命令重装即可刷新 shim 与平台二进制。不要省略 optionalDependencies：平台包里才有两个二进制。

已发布包会落后于本树，直到下一次发布；要本仓库的版本，用下方源码构建。

### 该敲哪个命令

| 安装方式 | 交互 | 无头 / CI |
|---|---|---|
| Bun `@sprawling/mei` | TTY 下敲 `mei`（npm shim 打开 Calyx）；`calyx` 也可 | `mei -p …`、`mei --acp` 或管道 |
| 源码构建 / release zip | 只用 `calyx` | `mei -p …`、`mei --acp` 或管道 |
| crates.io `sprawling-mei` | 仅无头核心 | `mei -p …`、`mei --acp` 或管道 |

Bun 用户只需记住 `mei`。源码、release zip 或 crates.io 的无头 `mei` 二进制不会打开 Calyx；交互请运行含 `sprawling-calyx` 构建里的 `calyx`。

### 更新与卸载

Mei 没有自更新。要换版本，用同一通道再装一次：

```sh
bun install --global @sprawling/mei@latest
# 或
cargo install sprawling-mei --locked
```

卸载 Bun 全局安装时，去掉根包，并清掉当前平台的 optional 依赖：

```sh
bun remove --global @sprawling/mei
```

crates.io 安装用 `cargo uninstall sprawling-mei` 卸掉。源码构建只删 `target/debug`（或 `target/release`）下的 `mei` 与 `calyx` 程序，保留共享 target 树；release zip 只删解压出的 `mei`/`calyx`。这些路径都不改 shell profile。

## 从源码构建

### 1. 启动 Magpie

安装并打开 [Magpie](https://usemagpie.ai)，添加服务商并配置需要的模型路由，保持它监听 `127.0.0.1:3425`。Mei 会通过网关发现首选路由、上下文窗口、思考级别、实际模型和实际思考强度。无需复制服务商 key，也无需设置 `HARNESS_MODEL`。

### 2. 克隆并构建

安装 Rust 工具链，以及 [`Calyx/ffi/zig-version`](../Calyx/ffi/zig-version) 指定的 Zig 版本。

```sh
git clone https://github.com/2youg1/sprawling-agents.git
cd sprawling-agents
cargo build --locked -p sprawling-mei -p sprawling-calyx
```

两个程序是 `target/debug/mei` 和 `target/debug/calyx`（Windows 带 `.exe`）。Calyx 会自动找到同目录的 Mei 核。

### 3. 打开工作区

Bash：

```sh
export PATH="$PWD/target/debug:$PATH"
mkdir -p /tmp/mei-playground
cd /tmp/mei-playground
calyx
```

Windows PowerShell：

```powershell
$env:PATH = "$PWD\target\debug;$env:PATH"
New-Item -ItemType Directory -Force "$HOME/mei-playground" | Out-Null
Set-Location "$HOME/mei-playground"
calyx
```

模型、网关和其他参数都不用输入。交互面请运行 `calyx`；`mei -p` 与管道仍走无头。非交互 CI 必须用 `mei -p` 或管道，避免误进 Calyx 面等待输入。

## 一次一步使用

### 1. 把首个任务写进 `AGENTS.md`

例如，把 `first.png` 放进工作区，然后写：

```markdown
# 图片任务

当用户输入“开始”时，只调用一次 `python`，执行
`show_image('first.png')`。然后描述图片的背景、形状、颜色和准确文字。
不要使用 OCR、像素统计或另一个模型。
```

Mei 会把工作区顶层普通文件 `AGENTS.md` 注入新会话的首条消息。此时只需输入：

```text
开始
```

这一次 Python 调用同时返回图片和打印文本。支持 PNG、JPEG、GIF、WebP，单图 base64 编码前至多 5 MiB，一次调用最多两张，且只在该调用自己的线程上附加；第三张、别的线程的或调用结束后的提交会被拒绝，原因写进工具结果。模型收到的是真正的视觉输入，不是路径或普通文本形式的 base64。

### 2. 继续或切换会话

| 按键 | 效果 |
|---|---|
| 输入文本后 Enter | 运行一个任务 |
| Shift+Enter | 插入换行 |
| `/new`、`/n` | 新建 JSONL 会话，旧文件保留 |
| `/resume`、`/r` | 恢复刚离开的非空会话 |
| `/resume 路径.jsonl`、`/r 路径.jsonl` | 恢复指定的完整日志 |
| `/e`、`/effect` | 打开 Magpie 支持的思考强度菜单，选择下一次任务的设置 |
| Esc | 清除草稿或中断当前运行，继续留在 Calyx。 |
| `/quit`、`/q` | 关闭当前 Calyx 会话。 |

模型选择继续交给 Magpie 路由，不另设 `/model` 命令。

### 3. 查看状态栏

活动行用叠浪表示模型思考，用两道短笔画表示 Python 正在执行。勾号表示成功，感叹号表示失败。直连 Ghostty 或 Kitty 时用透明图层绘制细纹，其他终端使用线条字符。设置 `CALYX_REDUCED_MOTION=1` 可使用静态标记。

composer 示例：

```text
step 2 · in 487 · high · actual-model
```

Magpie 尚未确认路由时，模型和思考强度标记为 `req.`。`step` 统计全会话的模型响应数。`in` 累加全会话的输入、缓存创建和缓存读取 token。旧记录缺少用量时，`—` 表示未知，`≥` 表示已有读数的下界。

用 `/usage` 查看每条已记录响应中网关交付的完整用量 JSON，包括嵌套的缓存明细，以及网关返回的响应 ID、模型和服务档位。缓存汇总只计入输入总量和缓存读取量均可比较的记录。任务进行中和恢复日志后均可查看。

### 4. 进行中追加（Steer）与关闭

任务仍在跑时再提交普通文本，不会打断当前工具调用：文字写入该次 run 的 `MEI_STEER_PATH`，Mei 在本波工具全部返回后接到最新一条 tool_result 文本末尾（前缀 `user: `）。Esc 仍只停止该任务及其子孙；`/q` 关闭当前 Calyx。空闲时按 Esc 不做任何事。

## 工作区、运行环境与捕获

新会话启动时，Mei 只读取工作区根目录的普通 `AGENTS.md`，不跟随符号链接，也不打开非普通文件，并把它放在首个 user 消息中真正 prompt 之前。日志冻结这个开头。后续任务和 `/resume` 不重读也不补注 AGENTS，即使文件新出现、修改或删除；只有 `/new` 才重新读取。Skills、MCP 配置与环境工具不自动暴露。

每个 Mei 版本首次启动时，doctor 探测 Python 和 uv 并缓存完整环境。Python/uv 记录有效时，跳过这两个程序的重复探测和联网检查。Doctor 复用仍受支持的 Python，并在 Python 缺失、损坏或停止维护时私有安装最新稳定版。uv 缺失或损坏时才安装。修复 Python 前会先更新 Mei 私有 uv。

安装只进入每用户 doctor 目录，不替换系统 Python、不修改全局 PATH、不改 shell profile、不写 Windows Python 注册表。一次完整 uv+Python 修复有 900 秒期限。doctor 不更新 Mei 本身。`MEI_DOCTOR_DIR` 可为隔离和测试覆盖该目录。

当模板列出 Bun 或 Cargo 时，doctor 检查已安装的稳定版 Bun 和默认稳定 Rust 工具链的 Cargo。只有现有版本的发行日期比最新稳定版早至少 365 天，才准备 Mei 私有的替代版本。`.bun-version`、`packageManager`、Rustup 项目覆盖和预发布渠道沿用各自的选择。工具缺席或检查失败时，沿用可用的本地环境。Mei 版本、可执行文件和实测版本一致时，各工具复用缓存的检查结果。临时失败在 24 小时后重试。设置 `MEI_DOCTOR_TOOLCHAINS=off` 可直接使用 PATH 中的工具。

Python 工具描述只显示 Python 版本。默认系统提示词在末尾的 `<toolchain>` 小节提供 uv、Bun 和 Cargo 的版本。要更改清单，复制一份 [MEI.md](src/MEI.md)，把 `MEI_SYSTEM_PROMPT` 设为副本路径，然后编辑这一小节。比如保留 uv，把 Bun 换成 pnpm，加入 Lake，再删掉 Cargo。

```text
<toolchain>
uv {{version:uv}}
pnpm {{version:pnpm}}
Lake {{version:lake}}
</toolchain>
```

新会话启动时，Mei 对清单中的每个命令执行一次 `--version`。uv 使用 doctor 选定的程序，其他命令使用 PATH 中首个可执行的候选。命令缺失或探测失败时显示 `unavailable`。后续请求及恢复旧会话时沿用记录的系统提示词，升级后的版本会在下一个新会话里出现。

Calyx 新建会话或恢复旧日志时，会在首个成功回合提交该次生成的系统提示词和 Magpie 会话 ID。若这次尝试失败或取消，下次尝试会重新生成快照。无头调用如需恢复，请将 `mei.obs system_prompt`、`mei.obs session` 和成功回合的消息一起保存。稳定的会话 ID 让 Magpie 在 Mei 重启进程后仍能复用原上游账户，模型也能复用相同的提示词前缀。

Mei 默认沿用网关的缓存策略，包括 Magpie 对 Claude 的断点以及 OpenAI 的自动前缀缓存。对支持自动断点的 Messages 网关，可以显式设置 `MEI_PROMPT_CACHE=5m` 或 `1h`。供应商可能对缓存写入加价，读取也受最小前缀长度、路由与过期时间影响。实际读写量以网关返回的用量为准。

每次运行都有独立捕获目录。小型 UTF-8 捕获内联并回收；大输出和非 UTF-8 输出落盘，给出完整路径或无损原生路径表达式。交互会话的 spilled 路径位于 `<session>.captures/<run>`，可跨 resume 使用。失败或取消的交互运行只删除 Calyx 为该运行独占创建的目录。宿主强制崩溃可能留下 orphan 目录，不承诺崩溃清理器。

## 进程接口

| 通道 | 合同 |
|---|---|
| cwd | 调用者工作目录就是工作区 |
| `-p` / stdin | prompt；无 `-p` 时，stdin 必须是非终端的完整 prompt |
| `--replay`（Calyx） | 可选交互回放 JSONL |
| `--resume <jsonl>` | 可选完整消息日志 |
| stdout | 最终答复，不额外换行 |
| stderr | 消息 JSONL、包含 system 快照、会话 ID 和完整用量的 `mei.obs` 观测，以及结构化诊断 |
| cancel | 杀掉进程组 |
| tool_result | 文本与可选图片块；文本超过 16 KiB 或非 UTF-8 时改为提示和完整路径 |

Resume 保留旧工具名、字符串/数组内容以及图片块，不恢复 Python 现场。Provider 与模型必须接受这些媒体内容。

| 变量 | 含义 |
|---|---|
| `HARNESS_MODEL` | 可选的显式 Magpie 路由；缺省时选择目录首选路由 |
| `ANTHROPIC_BASE_URL` | 默认 `http://127.0.0.1:3425`；Mei 不监听 |
| `ANTHROPIC_API_KEY` | 默认 `magpie` |
| `HARNESS_EXTRA` | 最后浅合并的一个 JSON 对象；默认请求 adaptive thinking 和 `high` effort；拒绝 `stream` / `tools` |
| `MEI_BIN` | Calyx 启动核心的可选路径；同目录和 PATH 解析无需设置 |
| `MEI_GATEWAY_COMPRESSION` | 自动选择模型时，缺省 `auto` 对带有 Magpie 标签的远端目录做匿名探测。设 `1` 用网关 key 探测已配置的网关，适用于共享目录和回环转发。设 `0` 发送原始 JSON。 |
| `MEI_PROMPT_CACHE` | `gateway`（默认），或显式请求存活时间为 `5m` 或 `1h` 的 Messages 自动断点。`HARNESS_EXTRA.cache_control` 优先。 |
| `MEI_DOCTOR_DIR` | 可选的隔离 doctor 缓存与私有运行目录 |
| `MEI_DOCTOR_TOOLCHAINS` | `off` 关闭 Bun 和 Cargo 的可选维护 |
| `MEI_SYSTEM_PROMPT` | 可选的自定义 UTF-8 系统提示词模板路径 |
| `MEI_CAPTURE_DIR` | Face 提供的内部单次运行捕获目录 |
| `MEI_CAPTURE_CREATED` | 证明 Calyx 创建了空捕获目录的内部 `1` 标记 |
| `MEI_STEER_PATH` | Face 提供的 Steer JSONL（每行 `{"text":"…"}`）；缺席则无追加 |
| `SPRAWLING_PROGRAM_STATUS` | `never` 禁用 Calyx 的 OSC 7501 |

Calyx 通过 Program Status Protocol（OSC 7501）报告 `working`、`done`、`error`，以及取消后的 `idle`。不支持的终端会忽略它。无头 `-p` 和管道运行不发送 OSC 7501。

<a name="内存"></a>

## 性能

Mei 0.18.3 和 Pi 1.6.1 在同一台 Linux x86-64 主机运行，CPU 配额为 4 vCPU，内存上限为 16 GiB。每项任务启动独立的无头进程，连接同一个本地脚本模型替身。文件任务执行相同的 Python 代码，Mei 使用持久解释器，Pi 通过 Bash 工具调用 Python。续接任务读取相同的 1 MiB 会话历史。

下表选取 Mei 的 P50 和 P95 均表现较好的负载。每格依次为 **P50 / P95 / CV**。CV 是样本标准差除以均值。吞吐按批次统计，活跃内存取最终请求阶段的进程树总 PSS。

<!-- mei-pi:begin -->
| 指标 | 负载 | 并发 | 样本 Mei / Pi | Mei | Pi |
| --- | --- | ---: | ---: | ---: | ---: |
| 启动至首次请求 (ms) | 短答 | 1 | 40 / 40 | 1.66 / 2.18 / 17.1% | 277.23 / 366.19 / 14.5% |
| 任务总耗时 (ms) | 短答 | 8 | 320 / 320 | 5.86 / 9.15 / 57.9% | 847.97 / 1,031.37 / 17.8% |
| 任务总耗时 (ms) | 64 KiB 输入 | 8 | 320 / 320 | 8.71 / 11.64 / 23.9% | 836.53 / 1,030.74 / 18.6% |
| 任务总耗时 (ms) | 1 MiB 历史续接 | 8 | 320 / 320 | 30.54 / 43.20 / 80.7% | 852.85 / 1,055.11 / 17.0% |
| 任务总耗时 (ms) | 三轮工具调用 | 1 | 40 / 40 | 28.37 / 34.19 / 70.3% | 384.34 / 536.38 / 14.9% |
| 任务总耗时 (ms) | 三轮工具调用 | 8 | 320 / 320 | 58.08 / 75.65 / 31.4% | 1,174.17 / 1,403.07 / 14.3% |
| 后续工具往返 (ms) | 三轮工具调用 | 8 | 640 / 640 | 1.78 / 7.27 / 102.0% | 69.80 / 138.30 / 44.3% |
| 批次吞吐 (任务/s) | 三轮工具调用 | 8 | 40 / 40 | 117.55 / 136.58 / 15.0% | 6.33 / 6.93 / 7.5% |
| 活跃进程树 PSS (MiB) | 三轮工具调用 | 1 | 40 / 40 | 8.78 / 8.81 / 0.5% | 100.75 / 102.98 / 1.1% |
| 活跃进程树 PSS (MiB) | 三轮工具调用 | 8 | 40 / 40 | 51.70 / 51.71 / 0.04% | 610.96 / 620.41 / 1.3% |
<!-- mei-pi:end -->

完整报告涵盖 1、4、8 并发、分布图、区间、任务验证和测量方法。固定响应测量的是本地 Harness 表现。在报告页面选择“Download raw file”，然后用浏览器打开下载的 HTML 文件查看图表。 [HTML 报告](https://github.com/2youg1/sprawling-agents/blob/main/docs/benchmarks/mei-pi/report.html) · [测试记录 CSV](https://github.com/2youg1/sprawling-agents/blob/main/docs/benchmarks/mei-pi/results.csv)

## Prompt 与工具合同

[查看 system prompt 和 Python 工具 schema](TOOL-CONTRACT.zh-CN.md)。

## 边界

核内无 python 超时；连接 10s / IO 600s；空输出为空文本；超过 16 KiB 或非 UTF-8 只给提示与完整路径或无损路径表达式，从不返回头尾样本。无 `MEI_TOOLS`、Skills/MCP 自动暴露、Mei 自更新、核内 TUI、OCR 兜底或第二图片工具。只有新会话顶层的普通 AGENTS 会注入。

## 规格与检查

[`Spec.lean`](Spec.lean)、[`spec/Agent.lean`](spec/Agent.lean)、[`spec/Session.lean`](spec/Session.lean)、[`spec/Environment.lean`](spec/Environment.lean)、[`spec/Capture.lean`](spec/Capture.lean)、[`spec/Gateway.lean`](spec/Gateway.lean)；终端规格见 [`Calyx/Spec.lean`](../Calyx/Spec.lean)。

离线检查用真实 `mei`、Python 和本地网关，不调用模型 API：

```sh
cargo nextest run -p sprawling-mei
cd Calyx && zig build test
cd .. && lake build Mei.Spec Mei.spec.Agent Mei.spec.Session Mei.spec.Environment Mei.spec.Capture Mei.spec.Gateway
cargo clippy -p sprawling-mei -p sprawling-calyx --all-targets -- -D warnings
```

真实 Magpie 运行需要主动执行并消耗模型 token。执行 `AGENTS.md` 图片任务，再用 `/new` 和 `/resume` 展示第二张图片，并在两个独立 Calyx 窗口检查 Esc 和 `/q`。若某步失败，先保留命令、会话 JSONL 和网关响应，再修改产品。
