-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Mei.spec.Acp
import Mei.spec.Agent
import Mei.spec.Capture
import Mei.spec.Environment
import Mei.spec.Gateway
import Mei.spec.Session

/-! # Mei 的规格

`Mei/` 是极简 Agent Harness：一个可变 Anthropic Messages 请求、一个串行反馈循环、
一个有状态 python 进程。Cargo 包名 `sprawling-mei`，库名 `mei`，无头命令名 `mei`。
唯一工具名为 `python`；小型 UTF-8 输出直接返回，大输出只返提示与完整路径，非 Unicode 原生路径则用可无损还原的 Python 表达式表示。
`show_image(path)` 在同一 python 调用中追加 PNG/JPEG/GIF/WebP 图片块，因此模型实际看见图片而非只看到路径或像素统计。
终端居住面属于顶层生产包 `Calyx/`（非 Archetype）；Mei 核不含 TUI。
指令 / MCP / Skills 的权威在 magpie；Agent 自去 skill 仓库。`MEI.md` 提供默认 system 模板；
缺省 `HARNESS_MODEL` 时选择 Magpie `/v1/models` 的首选可见路由；默认明确请求 adaptive thinking + high effort。
新会话只额外读取工作区顶层的 `AGENTS.md`，并将其冻结在首个 user 消息。
`--acp` 使同一无头核以 ACP version 1 的 agent 角色在 stdio 上被任意 ACP client（含城的
`agent_protocols::harness`）按工具式会话调用；不引入第二本地工具，也不自动连接 `mcpServers`。
-/

/-! ## 1 需求分解

| 单元 | 责任 |
|---|---|
| `main` | 装配环境、参数、stdin/stdout、退出与解释器收口 |
| `agent` | 唯一反馈循环；只读 JSON 与 `std::io::Write`；工具波边界消费 Steer |
| `steer` | 把 Face 追加文本接到最新 tool_result；`MEI_STEER_PATH` JSONL 投递 |
| `request` | 完整消息的只追加编码、固定请求设置与 JSON 调用接口 |
| `transport` | 非流式 Anthropic Messages 与 Magpie catalog/route HTTP/1.0；阻塞读时可写存活观测 |
| `catalog` | Magpie 首选模型、上下文窗口与 effort 列表的纯 JSON 解析选择 |
| `observation` | `mei.obs` 单行 JSON 的唯一写出接口 |
| `python` 与 `boot.py` | 持久 python；完整输出落盘；小输出内联，大输出只给提示与路径 |
| `workspace` | 新会话顶层 AGENTS 的读取与首消息构造 |
| `doctor` | 当前 Mei 代次的 python/uv 缓存、探测与必要安装 |
| `capture` | inline/spilled 捕获的文件所有权与回收 |
| `child_exit` | 有截止时间的子进程退出等待，用于 Python、环境安装器与工具链探测 |
| `error` | 人可见诊断：Description / Cause / Resolution |
| `acp` | ACP v1 agent：stdio JSON-RPC、相位、prompt 文本提取、`session/update` 与 stopReason |
| `MEI.md` 与 `system_prompt` | 默认 system 模板、用户显式选择的模板与每进程的工具链版本快照 |
| `spec/Agent.lean` | 反馈顺序与整波预检的形式模型 |
| `spec/Session.lean` | 完整日志恢复的形式模型 |
| `spec/Environment.lean` | doctor 代次与修复判定 |
| `spec/Capture.lean` | 捕获所有权与退出后的文件有效性 |
| `spec/Acp.lean` | ACP agent 相位、prompt 文本与取消结束原因 |

禁止：第二本地工具、`MEI_TOOLS`、配额截断/头尾窗、内置超时 alarm、核内 TUI、
LLM compaction、验真门、Skills/MCP 自动暴露、Mei 自动更新、为弱模型准备的重试。
交互斜杠与会话文件由 Calyx 拥有；无头 `mei` 仍可纯脚本使用；`--acp` 不放宽上述禁止。
-/

/-! ## 2 验收标准

- `spec/Agent.lean` 与 `agent::run` 闭包测试：整波预检及拒绝后续转、顺序执行、thinking 保真、
  pause、max_tokens、异常 stop、解释器死亡不伪造 tool_result、Steer 只在 exec 之后接到
  最新 tool_result 且不改变更早结果。
- TCP 工装覆盖 HTTP/1.0 显式和 HTTP/1.1 默认持久连接、EOF、非 200 原文、chunked 拒绝、停滞返回 `E_MEI_TRANSPORT`。
  在支持的 Magpie 版本验证匿名探测只发一次，逐字节比较多个压缩帧解码后的请求，旧版本收到完整原文。
- 交互 Python 预览覆盖同图重读、同一路径换图和超过缓存上限的图片。每次返回的原图均与刚读取的文件一致。
- 真实 python：变量、imports 与 cwd 跨调用保留；异常打印 traceback 后不结束会话，
  下一调用可继续使用既有状态；表达式不自动回显；每次 `run` 的 tool_result 是完整的小型 UTF-8 捕获；
  文件字节等于该次捕获的 stdout+stderr；空输出返回空字符串；
  超过 16 KiB 或非 UTF-8 时只返回一条提示与完整文件路径，不内联头尾片段；
  下一次 python 调用可按路径读取、筛选或切片后打印；`sys.executable` 可启动并捕获子 python；
  非法帧与解释器死亡为核错误；Windows 与 Unix 均可 spawn。
- AGENTS 只在新会话首轮注入一次；只接受打开后确认的普通文件，拒绝符号链接、目录、FIFO 与其他文件类型；同会话后续轮次与 resume 不重读、不补注；`/new` 才可读取新代次。
- doctor 对当前 Mei 版本的完整 Python/uv 缓存不重新探测这两个程序或为它们联网；缺席、损坏、版本更新、或记录的程序已不是普通文件
  才重建；受支持 python 不追新，缺失/EOL 才安装最新稳定版；uv 缺失或不可执行才安装，PATH 无 uv 时
  复用私有目录里可用的 uv。Python 工具描述只携带 Python 版本，python 子进程可通过 PATH 调用 uv。
- 用户在自己的 `MEI.md` 中将 Bun 换成 pnpm、加入 Lake、删除 Cargo，新会话首个模型请求携带新清单和新版本。
  Bun 更新期间，旧会话的后续请求与恢复仍携带原来的 system。探测失败显示 `unavailable`；文件内容保留，
  程序路径和原始输出留在本地。
- inline capture 在 fd 转移后或解释器 reap 后回收；spilled 路径跨解释器退出与 resume 有效；
  成功回收解释器后的 inline 清理失败单独报警，不吞掉最终答复或 spilled 交接；失败清理保留路径供重试。
  Calyx 只删除本 run 独占创建且未提交的 capture 目录。宿主崩溃后的 orphan 回收不在本次承诺内。
- stderr：消息 JSONL；可选 `{"type":"mei.obs",...}` 观测行（pulse / model / route / usage）；
  失败诊断为 Description/Cause/Resolution 的 toml 块。
- stdout：无头模式为最终 text，不加换行；`--acp` 模式为 JSON-RPC 行，最终 text 只经 `agent_message_chunk`。
- resume：完整日志的首条 user content 可为字符串或内容块数组；旧工具名、路径与媒体块原样保留，
  不恢复 Python 现场。`show_image` 写入 tool_result 的 base64 image 块随日志恢复，供后续图片比较。
  Provider 是否接受图片/音频/视频由其模型合同决定，不由 JSONL 透传测试代替。
- live V1/V2（magpie）须实测后宣称；范围以本节记录为准。
- ACP：`mei --acp` 与城 client 同形的 `initialize` → `session/new` → `session/prompt` 可联调；
  stdout 只有 JSON-RPC 行；`agent_message_chunk` 携带最终答复文本；`stopReason` 为
  `end_turn` 或 `cancelled`；`spec/Acp.lean` 相位与 `cargo test -p sprawling-mei --test acp` 钉住。
-/

/-! ## 3 假设与歧义

- 超时由外层进程管理；核内不设 `SIGALRM`。
- 调用者提供隔离与凭证；Mei 继承调用者 FS/网络权限。
- `pause_turn` 续跑；非法控制帧使运行失败；`HARNESS` 未预设才回填；整波先预检。
- 串行只约束主循环的请求与调用；模型留下的线程可并发，结果以落盘文件为准。
- 递归子进程共享 FS，不共享 messages 或 Python 命名空间。
-/

/-! ## 4 现状分析

核去掉输出窗与 POSIX-only 拒绝；删除 `MEI_TOOLS`。交互后端在 `Calyx/src/console`，
入口为 `calyx` 二进制（npm：`calyx` bin，或 `mei` 在 TTY 且无 `-p`／`--resume`／`--acp` 时由
shim 启动）并通过 `MEI_BIN`／同目录 `mei`／PATH 解析无头核。`@sprawling/mei` 归档同时携带无头核
与 Calyx 面（含 Windows）。crates.io 的 `sprawling-mei` 仅无头核：TTY 无 `-p` 时以 `E_MEI_USAGE`
拒绝并指向 Bun 包／源码 `calyx`，不假装有交互面。
V1/V2 实测以 magpie + 已测模型为准，不外推。
城已有 ACP **client**（`agent_protocols::harness`）与 HTTP 入站 `POST /acp`（非 stdio ACP）；
Mei 补齐 ACP **agent** stdio 面后，可被粘贴/入座为 `mei --acp` 而无须改城 client。
-/

/-! ## 5 权威信源

- User ruling：极简核；小输出直接观察，大输出只给提示与路径；Calyx 为生产终端壳；
  仅新会话顶层 AGENTS 可运行时注入，Skills/MCP/环境工具不自动暴露；诊断 Description/Cause/Resolution；
  Mei 不含壳（核进程不内嵌 TUI）；doctor 不更新 Mei；capture 按 run/session/caller 分配所有权；
  npm 以机制装配交互面。
- Anthropic Messages / client tools；[strict tool use](https://platform.claude.com/docs/zh-CN/agents-and-tools/tool-use/strict-tool-use)；
  magpie reference（`docs/third-party.md` §1）。
- Rust `std::process::Child`：须显式收口。
- `Calyx/Spec.lean`：终端与斜杠；本文件不复制。
-/

/-! ## 6 命名统一

会话请求由固定设置与只追加的完整 JSON 消息字节组成。`python` 是唯一本地客户端工具。
tool_result 的 `content` 是小型完整文本，或“提示 + 完整结果路径”；有图片时是文本与 base64 image 块；不含 BLAKE3。
`pause_turn` 不是取消或持久化。观测行 `type=mei.obs` 不是 Messages role。
`python` 是有状态执行器而非 REPL：表达式不自动回显，`print` 是主动观察。
`inline` / `spilled` 描述输出是否只内联或把路径交给模型；`run` / `session` / `caller` 是文件 owner。
-/

/-! ## 7 模块边界

`agent` 决策；`transport` / `python` 适配；`resume` 读完整 JSONL；`workspace` 读取顶层 AGENTS；
`doctor` 管理运行环境；`capture` 管理输出文件；`acp` 拥有 ACP agent 线协议与相位；
`main` 装配无头与 `--acp` 两条入口；`error` 诊断。
生产依赖及理由见 §13。安装经操作系统已有的 shell、curl/wget 或 PowerShell 与官方 uv installer。
Calyx（及任何 Face 消费者）在进程边界 spawn 无头 `mei`；Mei 不知道 Entry/Zig。
ACP client（城 harness、编辑器或其他）spawn `mei --acp`；`acp` 不依赖 `agent_protocols` crate。

`ANTHROPIC_BASE_URL` 出站默认 `http://127.0.0.1:3425`；Mei 不监听 2501/3425。
缺省模型时 GET `/v1/models`，以 `first_id` 命中的可见条目为首选，缺席或失配才取 `data[0]`；空目录失败。
目录标识去除首尾空白后参与首选与显式模型匹配，空标识无效。
目录条目同时给出 `context_window` 与 `reasoning_levels`。请求使用同一会话的 `X-Magpie-Session`。
自动路由时，完整响应后 GET `/v1/magpie/route?session=…`，把实际 model/effort 写给 Face。
路由观测失败不推翻已成功的模型回答，Face 保留 requested model/effort，不声称它们是实际值。
每次 HTTP 响应的读取都受同一个单调截止时刻约束。等待读超时和 Windows 同步读取返回的
`WSA_IO_PENDING` 进入下一次读取；其他错误结束响应并保留诊断。读取期间不重发请求。
-/

/-! ## 8 接口先行

```rust
pub(crate) trait Ports {
    fn post(&mut self, request: &mut dyn Transcript, pulse: &mut dyn Write) -> Result<Value>;
    fn exec(&mut self, code: &str) -> Result<Execution>;
    fn steer(&mut self) -> Result<Vec<String>>;
}

pub(crate) struct Execution {
    pub content: Value,
    pub failed: bool,
    pub previews: Vec<String>,
}

pub(crate) fn run(
    request: &mut dyn Transcript,
    ports: &mut dyn Ports,
    trace: &mut dyn Write,
) -> Result<String>;

pub struct Live<'a> {
    pub client: &'a mut Client,
    pub python: &'a mut Py,
    pub intake: &'a mut Option<Intake>,
    pub cancelled: Option<&'a AtomicBool>,
}

pub fn drive(request: &mut Value, live: &mut Live<'_>, trace: &mut dyn Write) -> Result<String>;

pub fn turn(
    request: &mut Request,
    prompt: Value,
    live: &mut Live<'_>,
    trace: &mut dyn Write,
) -> Result<String>;

impl Intake {
    pub fn open(path: impl AsRef<Path>) -> Result<Intake>;
    pub fn drain(&mut self) -> Result<Vec<String>>;
}

pub fn append_to_content(content: &mut Value, text: &str);

impl Client {
    pub fn new(base: &str, key: String) -> Result<Client>;
    pub fn discover(&mut self, now: u64) -> Result<Selection>;
    pub fn post(&self, request: &Value, pulse: &mut dyn Write) -> Result<Value>;
}

impl Py {
    pub fn prepare_in(environment: &Environment) -> Result<Py>;
    pub fn spawn_in(environment: &Environment) -> Result<Py>;
    pub fn run(&mut self, code: &str) -> Result<Value>; // string，或 text + image blocks
    pub fn close(&mut self) -> Result<()>;
    pub fn kill_and_wait(&mut self) -> Result<()>;
}
```

stderr 观测行（穷尽；非 Messages role）：

- `{"type":"mei.obs","kind":"pulse"}` — 阻塞读满一个 pulse 间隔仍无字节时写一行
- `{"type":"mei.obs","kind":"model","model":…,"context_tokens":…,"efforts":[…],"effort":…,"effort_source":"requested"}` — 本次请求实际携带的 model；只有它与目录选择一致时才带目录的 `context_tokens`/`efforts`，否则两者为空
- `{"type":"mei.obs","kind":"route","model":…,"effort":…,"effort_source":"actual"}` — Magpie 已完成的实际路由；不可用时 `available=false`
- `{"type":"mei.obs","kind":"usage","usage": <response.usage>}` — 响应带 usage 时写一行，保留整个值；同时保留响应存在的 `id`、`model`、`service_tier`
- `{"type":"mei.obs","kind":"session","id": <string>}` — 无头进程建立会话 ID 时写一行，供会话日志保存和恢复
- `{"type":"mei.obs","kind":"tool_start","id": <string>}` — 已通过校验的 Python 调用开始前，`id` 是必填的调用标识
- `{"type":"mei.obs","kind":"tool_wave_unpairable","content": <response.content>}` — 无法按合法调用 ID 回填的原始响应，仅供诊断，不进入 Messages 历史
- `{"type":"mei.obs","kind":"workspace","agents": true}` — 已加载工作区 AGENTS.md，`agents` 是必填布尔值
- `{"type":"mei.obs","kind":"image","preview": <string>}` — 生成灰阶字符预览时写一行，`preview` 是必填预览文本
- `{"type":"mei.obs","kind":"system_prompt","system": <value>}` — 无头进程建立 system 快照时写一行，供会话日志保存和恢复。仅在选用私有工具时带 `toolchains` 名称到版本的映射

`Diagnostic` 渲染 toml 块字段：`code`、`description`、`cause`、`resolution`，
以及可选 `path` / `value`（写入 cause 叙事所需处）。内部仍可用 action/subject/recovery
构造，对外版式固定为三段。`Body` 仅非 200 原文。

`doctor::ensure(now)` 接收装配采样时间；`Environment` 同时持有两个程序的精确版本与绝对路径，
`write_cache` 写入当前 Mei 代次的完整记录。`CaptureStore::create/observe/complete/discard` 分别对应
run 创建、结果分类、成功收口与未提交回收。

启动请求：`model`、`max_tokens`（默认见 §14）、`thinking={"type":"adaptive"}`、
`output_config={"effort":"high"}`、`system`、`tools = [python]`、messages。
`HARNESS_EXTRA` 最后浅合并，因此 Calyx `/e` 可覆盖 thinking 与 effort；最终请求中的 effort 是 requested 事实。
系统提示和消息前缀保持原形。Magpie 和上游供应商按模型设置缓存策略及保留时间。
Mei 回传网关给出的用量，包括 Anthropic `cache_read_input_tokens`
或 OpenAI `input_tokens_details.cached_tokens` / `prompt_tokens_details.cached_tokens`。
有新会话的进程为 `X-Magpie-Session` 生成 128 位随机值，以 `mei-` 和 32 位十六进制表示。
无头工具在 `mei.obs session` 中发出首次会话 ID，Calyx 随首个成功回合保存。恢复时使用首个有效 ID，
旧日志缺少 ID 时在成功回合迁移。显式 `HARNESS_MODEL` 也携带 ID；仅自动发现路由的请求读取路由观测。
新会话且顶层 AGENTS 存在时，首个 user content 依次是指令文本块与 prompt 文本块；否则仍为字符串。
resume 只重放日志已有消息，不读取或补注当前 AGENTS。工具描述以 `<python version="…">`
说明已能确定的多个调用可以在同一响应内提交，按顺序执行并分别返回结果；下一步取决于反馈时等待下一轮。
携带精确版本，与持久变量/imports/cwd、异常后恢复、主动打印、16 KiB 内联预算、完整捕获路径、
subprocess、`sys.executable` 和 `show_image(path)` 一致；内联数字由 `INLINE_BYTES` 生成；不写 REPL 或核内超时。
`MEI_SYSTEM_PROMPT` 可显式指定一个 UTF-8 `MEI.md` 模板文件，路径相对进程启动目录；
未设置时使用内嵌模板，读取或解码失败返回带路径的 `E_MEI_CONFIG`。
无头新会话在启动时渲染一次 `system`。ACP 在启动时读取模板，在首个可执行回合以会话目录为准渲染一次；
`--describe` 不读取模板或探测。
恢复时复用首条已保存且带 system 的 `mei.obs system_prompt`。旧日志缺少快照时，Mei 在当次恢复尝试
渲染并发出快照，Calyx 随本次成功回合提交该行。回合失败或取消时仍无快照，下次恢复按当时的环境重新渲染。
没有快照且设置了 `HARNESS_EXTRA.system` 时直接用它。渲染只展开最后一个 `<toolchain>` 块中的
`{{version:命令}}`。命令以 ASCII 字母或数字开头，可包含 ASCII 字母、数字、连字符、下划线和点；
其他文本原样保留。每个不同的名称执行至多一次固定的 `--version`。
`uv` 使用 doctor 选定的可执行文件。其余工具按启动 PATH 的顺序跳过无法检查或不可执行的候选，
在首个可执行候选处结束查找，并在 CLI 启动目录或 ACP 会话目录探测。
成功时取标准输出首行中首个以数字开头、含点且只含 ASCII 字母、数字、点、连字符或加号的词；
缺失、失败、超时或无符合条件的输出显示 `unavailable`。渲染只更新请求内存中的文本。
`show_image` 是 python 命名空间内的展示原语，不是第二工具；按文件魔数只接受 PNG/JPEG/GIF/WebP，
单图编码前至多 5 MiB，图片经私有控制帧返回，独立于 stdout capture。
无图片时 tool_result content 保持字符串；有图片时为 text（可含大输出提示）+ image 内容块，并完整进入日志。
`MEI_CAPTURE_DIR` 是 Face 分配当前 run 目录的内部环境接口；缺席时无头核创建临时 run 目录。
Calyx 先独占创建空目录，再以 `MEI_CAPTURE_CREATED=1` 让 Mei 接管；没有这个标记时既有目录一律拒绝。
私有控制信道请求为 8 字节小端无符号长度和等长 UTF-8 代码。响应依次携带 1 字节捕获文件名长度、
1 字节失败标志（0 或 1）、1 字节图片数量、捕获结果和图片。文件名长度非零时，捕获结果为等长 ASCII 文件名；
长度为零时，捕获结果为 2 字节小端长度和等长完整 UTF-8 文本，长度超过 16384 拒绝。每张图片由 1 字节
格式（PNG/JPEG/GIF/WebP 依次为 1–4）、4 字节小端长度和等长原始字节组成。
图片数量至多 2、单图长度为 1 到 5 MiB，非法标志、格式、长度或截断为核错误。
`Store` 在捕获 root 下拼接原生路径；spilled 提示给完整 Unicode 路径，
或给能在 Python 中无损还原非 Unicode 原生路径的表达式。
唯一工具 schema 与 agent 整波预检跨 provider 生效，不声明 provider 专有的 `strict` 模式。
`HARNESS_EXTRA` 浅合并一次；拒绝 `stream: true` 与 `HARNESS_EXTRA.tools`。
无 `MEI_TOOLS`。`HARNESS_MODEL` 可省略；省略表示使用 Magpie 首选路由，显式空字符串仍是配置错误。

无头语法：`mei [-p PROMPT] [--resume JSONL]`；无 `-p` 时非 TTY stdin 为 prompt。
ACP 语法：`mei --acp`；与 `-p` / `--resume` 互斥；stdin/stdout 为 JSON-RPC 行，观测与诊断在 stderr。
恢复的消息只带 role/content；带独立快照的日志恢复原 system，环境重定 model/tools/网关；Python 重启。

`acp::serve` 接口（回合体由 `main` 注入，保持 Magpie + python 所有权在装配层）：

```rust
pub fn serve(
    input: impl Read + Send + 'static,
    output: impl Write,
    turn: impl FnMut(Turn) -> Result<Outcome>,
) -> Result<()>;

pub struct Turn {
    pub session_id: String,
    pub cwd: PathBuf,
    pub prompt: String,
    pub first: bool,
    pub cancelled: Arc<AtomicBool>,
}

pub struct Outcome {
    pub stop: StopReason, // end_turn | cancelled
    pub text: String,
}
```

`initialize` 答复：`protocolVersion: 1`，`agentInfo.name = "mei"`，`agentInfo.version` 为包版本，
`authMethods: []`，`agentCapabilities.loadSession = false`，不声明 image/audio/embeddedContext，
不声明 MCP http/sse。本面是**文本会话用的 ACP v1 子集**：不连接 `session/new` 的 `mcpServers`，
一条 stdio 连接只打开一次 `session/new`（再开返回 `-32601`）；不承诺通用 ACP v1 全能力。
`session/new` 接受 `cwd`（绝对路径，UTF-8）与忽略的 `mcpServers`，返回 `sessionId`。
`session/prompt` 拼接 `type=text` 与 `type=resource_link`（保留 name/uri）；二者皆空则拒。
回合中并发排空 stdin，输入行、EOF 和回合完成通过同一队列唤醒接收者；到达完成通知后再排空已就绪输入。
匹配当前 `sessionId` 的 `session/cancel` 置位取消；下一 `post`/`exec` 前拒
绝新工作。见取消则 `finish` 为 `cancelled`（`Mei.spec.Acp`），即使同回合 `agent::drive` 已返回错误。
最终文本经 `session/update` 的 `agent_message_chunk` 写出后再返回 `stopReason`。同一 ACP session
内多次 prompt 共享 Messages 与 python 进程；进程退出时收口解释器。
python 在获知 `session/new` 的 cwd 并 `enter_cwd` 之后才 spawn，使 sole tool 的工作目录与
AGENTS 读取的同一工作树一致；cwd 变更时先收口旧解释器再于新目录重生。
回合若在反馈循环中失败：丢弃当前 Messages 请求并以 `close` 收口解释器（完成 spilled 交接，
D17），下一 prompt 以无 guide 的新请求重建；stdin 断开只结束排空，不标 `cancelled`。
新会话仅第一次构建请求时注入 AGENTS；失败重建不再注入。

发布：`sprawling-mei` / `@sprawling/mei`；平台含 Windows；平台包含 `mei` 与 `calyx`。
交互经 `calyx` + 无头核解析（Calyx D4）；城控制台仍经 `sprawling`。打包次序归
`Tools/xtask/Spec.lean` D31。
-/

/-! ## 9 工作流程

```text
A = post(R)
可选 trace mei.obs usage / 阻塞中的 pulse
trace 本次 user prompt（首个有效响应）
tool_use → 整波预检
  无法配对 → trace 原始响应 → 追加统一纠错说明 → continue
  可配对但不合法 → 追加原 assistant → 整波返回同 ID 的 is_error tool_result → continue
R.messages.push(assistant); trace
pause_turn → continue
end_turn → return text
通过预检的 tool_use → 顺序 exec（不读 steer）→ drain steer →
  把已到达文本接到本波最新一条 tool_result 末尾 → user tool_result → continue
其它 stop → fail
```

Steer：任务进行中 Face 追加的指示。不打断当前 `exec` / `post`；整波执行完后
`steer()` 一次取尽已到达文本，按到达序接到本波最后一条 tool_result 的文本末尾，
前缀 `user: `（与城 Person steer 同字）。无 tool_result 可接时（例如直接 `end_turn`）
本次到达的文本丢弃，不另开 user 消息。取消 / Esc 仍是杀进程组，与 Steer 分立。
`MEI_STEER_PATH` 指向 JSONL 投递文件（每行 `{"text":"…"}`）；缺席则 `steer()` 恒为空。

无头取消 = 杀掉 harness 进程组。ACP `session/cancel` 在回合返回后兑现为 `cancelled`（D22）。
无 turn ceiling。会话斜杠与 JSONL 文件代次由 Calyx 合同拥有。
-/

/-! ## 10 实现逻辑

- 传输：HTTP/1.0 请求协商 keep-alive。HTTP/1.1 响应默认持久，HTTP/1.0 响应以 keep-alive 声明持久，close 在两者中均优先。持久响应提供唯一有效的 Content-Length 时按长度收取；关闭连接或省略长度时读至 EOF。复用响应的长度矛盾、溢出或截断均拒绝；CONNECT 10s、IO 600s；
  阻塞读期间可按固定间隔写 `mei.obs` pulse，不改 messages。自动模型路径把目录选择与路由观测作为
  独立 GET。自动发现成功后，`MEI_GATEWAY_COMPRESSION=auto` 仅在远端目录带有 `magpie_label` 时
  允许匿名探测。显式启用 `1` 时，同源探测使用已配置的网关 key，共享目录可以省略该标签，
  回环转发端口也可用。由 `Mei.Gateway.versionProbe` 给出策略，`0` 和显式模型直接发送 JSON。
  首个至少 4 KiB 的 Messages 请求触发一次短预算的固定同源 `/api/hello` 查询。
  确认 Magpie 的正式版本至少为 0.1.1108 后，
  只在 Zstandard 编码体更小时发送。未知版本、探测失败和显式模型沿用原始 JSON。历史与设置解码后逐字节相同。
  历史新增至少 32 KiB 时用 Zstandard 级别 9 封存帧，未封存的尾部与设置使用级别 1。
  同一请求对象第八次复用 1 至 4 MiB 的已封存历史时，以级别 19 重编一次，结果更小才替换，失败保留原帧。网关按顺序解码所有帧。
  不为自定义 `HARNESS_MODEL` 的旧网关增加前置目录请求；路由观测失败只写 unavailable。
  路由观测是答案到达后的辅助观测，用它自己的短预算（连接与读各不超过 2 s）：网关接受后不再发字节时，
  已到的答案不被辅助观测拖住。
- `boot.py`：请求与响应使用 §8 的定长前缀；stdout/stderr 重定向到当前 run 内独占新建的捕获文件；同一执行命名空间保留
  变量与 imports，解释器进程保留 cwd；异常只形成 traceback 反馈，循环继续；
  `show_image` 只把图片的格式与原始字节加入本次调用。Rust 在构造模型工具结果时编码 base64，
  交互预览直接读取原始字节。每个解释器最多记住上一张成功预览且不超过 1 MiB 的图片，
  格式和全部内容相同时复用字符预览；每次仍读取文件并将本次原图交给模型。捕获结果随控制帧回传。
  不改写文件、无 alarm。
  `MEI_CAPTURE_DIR`、`MEI_CAPTURE_CREATED` 与 `MEI_STEER_PATH` 在模型代码运行前由 `boot.py` 移出环境，递归子 Mei 不会误继承父 run 目录或 steer 文件。
- 支持创建无名文件并为其建立硬链接的 Linux 捕获目录，按本次无名文件的长度从偏移零读取至多 16 KiB。
  短 UTF-8 文本随帧返回，其余输出把同一文件链接到 run 目录。已命名文件由核读取元数据并在预算内有界读取。完整 UTF-8 文本直接作为
  tool_result；更大或非 UTF-8 时只给提示与路径。下一响应已把 fd 1/2 移到新文件，
  此时回收此前的 inline 文件；当前 inline 文件在解释器收口后回收。
- 空输出：仍创建零字节文件，tool_result 为空字符串，文件按 inline 回收。
- 成功 `close` 先完成 spilled 交接，再回收 run 所有的 inline；inline 删除失败只报警并保留清理记录，答复仍成功。
  失败 `kill_and_wait` 回收整个未提交 run。`Py` 被丢弃时，子解释器已退出且未 `close` 的 run 视为未交接，回收其未提交 run。
  Calyx 在强制取消后只删除它独占创建的 run 目录。`close` 的 5s 宽限后 kill+wait；成功收口的强制清理不是运行失败。
  Windows 等待子进程句柄就绪，Linux 等待 pidfd 可读。无这类等待源的平台在截止时间内退避检查。
- Python/uv 的 doctor 记录以 `CARGO_PKG_VERSION` 和缓存 schema 判定代次；命中时跳过这两个程序的探测与安装。记录里的两个程序
  必须仍是普通文件，否则整条记录作废并重建。
  缺失/EOL python 的修复先刷新 Mei 私有的最新稳定 uv，再在隔离目录安装最新稳定 python，
  不读取工作区 `.python-version`，不改系统 python、全局 PATH 或 shell profile。
  首启互斥用操作系统的文件咨询锁，锁随持有进程退出由系统释放，遗留锁文件不会阻塞下一次启动；
  等待按单调截止时间轮询，最后一次休眠后仍尝试取锁；等待上限覆盖完整修复截止时间与缓存发布余量，取得锁后重读缓存。
  完整 uv+Python 修复共享一个 900s 单调截止时间，到期 kill+wait 且不发布缓存；锁等待另加 5s 发布余量。
  uv 子进程移除 `UV_PYTHON`，find 使用 `--no-project`，Windows install 使用 `--no-registry`；损坏安装以 `--reinstall` 重试一次。
  修复结果写缓存前按同一个 `now` 再验证 Python 支持期，过期结果不发布。PATH 中不可执行候选跳过并可回退私有 uv，
  成功探测使用同一绝对候选路径。`MEI_DOCTOR_DIR` 在切换 uv cwd 前转绝对路径；空或相对 XDG 缓存路径回退 HOME。
  探测脚本以 `-I` 运行：工作区文件与 `PYTHON*` 变量都不影响结果，只有 `NotFound` 视为"该程序缺席"，
  其他 I/O 失败按错误上报。缓存写入与锁错误均产生带路径、值、可执行修复命令的诊断；失败不写成功缓存。
- 新会话只为模板选择的 Bun 和 Cargo 检查更新。缺席、预发布版、项目固定版本与未能验证发行日期的程序沿用现有选项。
  现有稳定版比同渠道最新稳定版早至少 365 天时，才在 Mei 私有目录准备替代版本。Cargo 维护适用于 Rustup 代理的滚动 stable 默认工具链。带日期的 stable 按固定版本处理。
  私有 Cargo 命令每次调用时用 Rustup 判定实际目录的工具链。项目覆盖及显式工具链仍由原 Rustup home 分派，私有编译器和组件经子进程 PATH 提供。私有安装带上原默认 stable 的已安装组件及目标。私有 Cargo 代理随 Mei 版本选择。恢复会话时可为原先选定的工具链创建当前版本的代理，正在运行的进程继续使用原代理。Bun 私有副本由 Bun 自己的更新器更新。
  每个工具按 Mei 版本和所探测程序的路径及版本缓存检查结论。成功后 30 天重新检查，失败后间隔 24 小时。安装失败或私有目录无法进入 PATH 时沿用已探测的程序。ACP 从启动目录解析私有根目录，从会话目录查找工具链。取消后停止发起后续检查或安装。
  新会话复用已探测版本生成 system，启用私有 Bun 前再次确认工作区未固定版本。恢复沿用已保存的 system，并按快照中的版本复用对应的私有安装。恢复验证该安装的路径与版本。
-/

/-! ## 11 边界枚举

空/Unicode prompt、stdin EOF、重复参数、恢复残缺、缺省模型目录为空或首选失配、非法 URL、非 200、
chunked、停滞、空工具波、未知客户端工具、重复 id、max_tokens、pause、
Magpie 版本未知或早于 0.1.1108、回环转发、压缩封存边界、编码体增大、同路径图片字节变化、
AGENTS 缺失/修改/删除/非 UTF-8、重复 resume、无 AGENTS 旧日志、失败首轮重试、
doctor 缓存命中/损坏/更新/记录程序缺失或非普通文件/遗留锁文件/并发首启/安装失败、
EOL 日期边界（与 `Mei/spec/Environment.lean` 的向量一致）、非 Unicode 可执行路径、
inline 文件占用、spilled 跨进程读取、失败/取消 run、宿主崩溃 orphan、
解释器死亡、非法帧、非 UTF-8、空文件路径、图片格式/大小边界、图片数量与线程归属、route 不可用、收口非 daemon 线程、取消杀组。
-/

/-! ## 12 错误处理

核错误退出 1；不重试。工具波预检拒绝属于模型可见的纠错反馈，整波无 Python 执行，随后在原回合继续。
Python traceback 在结果文件内，小型 traceback 直接进 tool_result。
非 200 正文原样 stderr。诊断不泄露 API key。
-/

/-! ## 13 依赖选型

`serde_json` 处理网关与 JSONL；`base64` 编码工具图像，`image` 只启用 PNG/JPEG 解码以生成有界字符预览。保留原始工具结果给模型，Face 可直接显示预览，无需再实现格式解码。`httparse` 解析响应头，`zstd` 编码 Magpie 已支持的 Zstandard 请求，TCP、进程和回调使用标准库，有限时退出等待在 Windows 用 `wait-timeout`、Linux 用 `rustix`。`tempfile` 捕获版本探测输出，使探测结束后可有界读取，即使后代进程还持有输出句柄。被否：reqwest、clap、Model/Tool trait、
Mei 自更新器、为输出捕获引入异步 runtime。uv 官方 installer、`uv python install` 与
`UV_UNMANAGED_INSTALL` / `UV_PYTHON_INSTALL_DIR` / `UV_PYTHON_BIN_DIR` 的合同见官方文档，
跟踪关系记入 `docs/third-party.md`。
-/

/-! ## 14 硬编码声明

`max_tokens` 默认 `256000`、effort 默认 `high`、thinking 默认 `adaptive`（均可被 `HARNESS_EXTRA` 覆盖）、单图编码前上限 5 MiB、连接 10s、IO 600s、
收口宽限 5s、poll 20ms、输出内联上限 16 KiB、默认网关与 key、
`anthropic-version: 2023-06-01`、pulse 间隔 5s、完整 doctor 修复预算 900s（锁等待 905s，含 5s 发布余量）、
各一处权威。工具链单次探测的退出预算为 3s，覆盖 pnpm 包装器启动，最多读取 1 KiB 的输出供版本标记提取。
`INLINE_BYTES` 同时驱动内联判定、超限提示和工具描述的数字，没有第二份阈值或换算目标。
16 KiB 覆盖本仓绝大多数源码/文档，避免普通文件多读一轮；无头尾采样、无 250s alarm。
Python EOL 日期表在 `Mei/src/doctor/support.rs` 与 `Mei/spec/Environment.lean` 各一份，二者由
`doctor_tests::the_lean_environment_vectors_replay` 对齐：Lean 将全部已记录 minor 的边界向量与独立提交的
`doctor_vectors.txt` 自动比对，Rust 逐条重放同一文件，任一侧单独漂移都红。日期取自 `python/peps` 仓库 `release_management/` 目录下的 `python-releases.toml`，
`docs/third-party.md` §1 跟踪其提交。当前时间作参数；doctor 目录覆写只用于隔离状态与测试。
-/

/-! ## 15 影响面

Calyx 依赖进程 Face；City 账本/wire 与 harness client 不变。接口变化先改本文件与
Agent/Session/Acp，再改实现与测试。`docs/integrations.md` 记录 Mei 作为可 spawn 的 ACP agent。
-/

/-! ## 16 测试与约束

```bash
cargo nextest run -p sprawling-mei
cargo clippy -p sprawling-mei --all-targets --all-features -- -D warnings
lake build Mei.Spec Mei.spec.Agent Mei.spec.Session Mei.spec.Environment Mei.spec.Capture Mei.spec.Gateway Mei.spec.Acp
cargo test -p sprawling-mei --test cli
cargo test -p sprawling-mei --test observation
cargo test -p sprawling-mei --test acp
```

Windows 与 Unix 都实际执行 beginner E2E；网关只有在下一请求确实携带小输出时才回答正确结果。
大输出 E2E 钉住不内联、下一次 python 按路径筛选和 resume 后读取；测试失败不得退化为 0 tests。
AGENTS 生产门测试统计新会话、后续轮次、resume、无 AGENTS 旧日志与失败重试的精确消息形状。
`cargo test -p sprawling-mei --test cli toolchain` 通过 CLI 与本地网关验证工具增删、重启后的版本及模板保留。
doctor 测试用假探测/安装闭包和隔离缓存，不执行真实下载；capture 用 N/2N 精确文件计数，
不据此声称墙钟提速。live V1/V2 以 §2 为准。ACP 测试用注入回合闭包，不依赖 Magpie。
-/

/-! ## 17 文档关系

`Mei/README*.md`；`Calyx/Spec.lean`；`architecture.toml`；`docs/ARCHITECTURE.md`；
`docs/third-party.md`；`docs/integrations.md`（ACP agent 入座）。斜杠与 TUI 细节以 Calyx 为准。
城 harness client 合同以 `Sprawling/agent_protocols/Spec.lean` §8-19 为准，本文件不复制。
-/

/-! D1 请求 JSON 是唯一历史。恢复逐条验证并追加模型可见字段，ACP 下一轮与工具波复用这些字节。
Messages 接口每次接收完整历史；重新构造历史对象树会使每波的本地编码成本随旧历史增长。 -/
/-! D28 启动时验证环境并取得捕获目录，首个通过预检的 Python 调用才启动解释器。
纯文本回答只需交还空目录。按调用创建解释器会丢失变量，按回合预启动则让纯会话等待无用进程退出。 -/
/-! D29 已确认的 Magpie 远端可接收附加式 Zstandard 帧。能力探测及大小边界见 §10。
共享网关的目录裁剪和版本路由鉴权见 `docs/third-party.md` §1。显式启用时只在已授权的同源
查询版本。`auto` 通过目录标签缩小匿名探测范围。被否：把目录标签当身份、自动发送 key 探测。
每轮发送完整历史。复用已封存帧可同时节省上行字节和重复编码时间。每轮探测会额外往返；
向未知网关试发压缩的 POST 再重试，可能重复执行已经被接收的请求。更高压缩级别只在历史被多次复用后使用，
让短任务避开额外编码时间，输入上限约束单次额外工作量。 -/
/-! D30 每个解释器至多保存上一张可缓存图片的字符预览。连续观察同一张截图时可省去重复解码与缩放，
单项和字节上限约束会话内存。完整内容比较能识别同路径覆盖写入，路径或修改时间无法提供这一保证。 -/
/-! D2 同一网关的串行请求协商连接复用。按 RFC 9112 §9.3，以响应的版本和 Connection 选项判断持久性。完整收到定长的持久响应后保留一个空闲连接，避免等网关的空闲期限到期才开始下一步。旧网关仍可以 EOF 分隔响应。使用前丢弃已关闭或已有额外字节的连接；开始写入后失败即返回，避免重复执行模型请求。工具波与路由观测可共用已建立的连接。Linux 在短读仍缺后续字节时请求即时 TCP 确认，以便分写响应头和正文的网关继续发送；系统拒绝该提示时沿用原读取截止时刻。 -/
/-! D3 完整输出永远落盘；不超过 16 KiB 的 UTF-8 输出直接作为 tool_result，更大或非 UTF-8 输出只给提示与路径。理由：模型必须看见主动打印的小结果，而巨大输出会成为上下文 DoS；下一次仍用 python 读取、筛选或切片。被否：纯路径（没有观察通道）、全量内联（上下文 DoS）、头尾截断（伪造完整观察）、第二读取工具（小输出多一轮）。不加 BLAKE3：当前没有校验、缓存或内容寻址需求。 -/
/-! D4 核不知 TUI；终端属 Calyx；被否核内 Entry 类型。 -/
/-! D5 删除 `MEI_TOOLS`；透明服务端工具不由 Mei 声明；`pause_turn` 续跑。 -/
/-! D6 工作区自动发现的文档只有新会话顶层 AGENTS。它冻结于首个 user 消息，
后续 resume 不重读、不补注；只读取打开后确认的普通文件，Unix 非阻塞打开防止 FIFO 卡住启动，发布目标禁止跟随链接/reparse point，避免把工作区外内容发给 provider。被否：独立 AGENTS 消息（现有日志只记录
本次 prompt，会丢失它）、拼入 system（顺序与会话冻结均不符）、每轮刷新（重复且漂移）、跟随符号链接读取外部指南。 -/
/-! D31 工具链清单属于 system 模板。用户显式选择模板即可随项目增删工具，固定的版本探测参数使模板只选名称。
默认模板仍随包分发。Calyx 把渲染的 system 和首个成功回合按 §8 一起提交；恢复时复用已提交的快照，
使工具更新后旧会话仍发送相同 system 字节。ACP 的单会话复用启动快照。被否：固定工具白名单、隐式读取
工作区的 MEI.md、启动时改写用户文件、从模板执行任意命令行、每轮或每次恢复重新探测。 -/
/-! D32 Magpie 用会话 ID 查询上游账户亲和性；Calyx 每回合重启 Mei 仍从日志恢复同一个 ID，
保住前缀可能所在的账户。默认沿用 Magpie 的断点及定价策略。显式 Messages 断点配置可用于确认兼容的网关，
并保持历史内容不变。被否：按进程生成路由 ID、把提示词或工作区路径编码进 ID、默认强制一小时缓存写入。 -/
/-! D33 可选工具的维护以发行日期差判断版本滞后，避免拿版本号的跳跃代替时间。保持工作区显式选择，
私有安装失败时可继续用现有程序。把可选结论独立缓存，避免单一供应商的失败淘汰 Python 和 uv 的有效环境。 -/
/-! D7 `close` 5s 后 kill；被否无限 wait。 -/
/-! D8 传输 10s/600s；被否无时限与过短时限。路由观测是答案后的辅助读取，用它自己的 2 s 预算；被否：复用 600 s、不设上限、把观测放进后台线程。 -/
/-! D9 会话斜杠与 JSONL 代次归 Calyx；核只提供 `--resume` 消息恢复。 -/
/-! D10 恢复路径保留 OsString；诊断带实际 value。 -/
/-! D11 crate `sprawling-mei`、npm `@sprawling/mei`；发布含 Windows；归档并列无头核与 Calyx 面；
交互经 `calyx`（Calyx D4）；被否核内嵌壳、把 Calyx 链进 `mei` 进程、为未来工具留槽。
理由：Mei 不含壳；两个独立二进制由同一包完成一次安装，壳的权威在 Calyx。 -/
/-! D12 人可见诊断版式为 Description / Cause / Resolution。 -/
/-! D13 无核内超时；超时外置。 -/
/-! D14 不声明 provider 专有 `strict`；唯一 schema 与 agent 整波预检是跨 provider 合同。
理由：Anthropic 的 strict 模式可约束 Claude 的工具输入，但默认 magpie 0.1.4347 的
`internal/gateway/anthropic.go` 既不读入工具级 strict，也不在上游构造中转发；启用会在默认路径静默失效。
当前 schema 只有一个必需 string。未知客户端工具、缺失或错型 code、重复 id 与空调用波均触发整波拒绝，
统一告知模型只能以 string code 调用 python。工具名和 ID 只接受 ASCII 字母、数字、下划线和连字符，
工具名最多 64 个字符。可配对时按原 ID 返回整波错误结果；无法配对时不转发原响应，
在原历史之后追加纠错说明并续转。预检拒绝不消耗待处理的 Steer。
被否：为 Claude 增加配置或第二套规格，以及宣称默认路径已获得语法约束。重开参数：默认网关端到端保留
该字段，且目标模型实测证明它能减少非法工具调用和纠错往返。 -/
/-! D15 工具名统一为小写 `python`，理由只是协议、描述与终端显示的一致性；不声称成功率提升。
旧日志中的 `Python3` / `python` 均原样保留，只有新工具波必须用小写名。 -/
/-! D16 doctor 是当前 Mei 代次的环境修复器，不是 Mei 更新器。完整缓存短路；更新后重建整条记录。
绝对路径供执行而非 prompt；版本进入 python XML 属性。被否：每次启动探测、已有受支持环境追新、
修改全局 PATH/shell profile、自动更新 Mei。 -/
/-! D17 inline 文件归 run，spilled 文件归 session/caller；path 是引用而非所有权转移。
被否：Python 退出时删除全部 capture（resume 路径失效）、永久保留 inline（无引用文件随调用数增长）、
以管道 lazy-spill 替换当前文件捕获（后台子孙的 drain 合同超出本次改动）。 -/
/-! D18 `HARNESS_MODEL` 缺省时服从 Magpie `first_id` 的可见路由，空目录失败；理由：零参数启动应使用人已配置的路由，而不是另存一份模型配置。被否：编译期模型名、扫描并改写 Magpie 配置、静默取任意不可用模型。 -/
/-! D19 图片仍经唯一 python 工具的 `show_image` 原语返回标准 image tool-result；理由：模型必须收到视觉块才能真正看图，base64 不进入 stdout 就不会挤占小结果预算。被否：第二图片工具、OCR/外部视觉 API 冒充 Mei 自身看图、把 base64 当普通文本。 -/
/-! D20 默认 adaptive + high 只定义请求；实际 model/effort 仅以 Magpie route 为确认来源，未确认就标 requested。`requested` 是请求实际携带的值：`HARNESS_EXTRA` 覆盖 `model` 时，model 行与目录元数据都以请求为准，另一模型的 context/efforts 不沿用。`mei --describe` 只读查询目录及实际请求设置，将同一 `mei.obs model` 写到 stdout，供首次任务前的 effort 选择。它不运行 Python、不加载工作区指令、不发生成请求。被否：把路由组 ID 当最终模型、把支持级别列表当当前级别、为显示状态而伪报 default、把目录选择而非请求当 requested。 -/

/-! D24 Windows 的 `WSA_IO_PENDING` 复用本次响应的读取截止时刻。遇到此错误时，至多退让
5 ms，再由同一连接的阻塞读取等响应。连续立即返回该错误时，退让限制重读频率，存活观测仍按
原有间隔发送。被否：等到整个读取片用尽再读。探测的读取片等于整个预算，截止前到达的响应会丢失。 -/

/-! D23 Python 的私有帧传回异常标志，Mei 把异常标到 `tool_result.is_error`，仍将完整捕获内容送回模型。每个已经验证的调用执行前发 `mei.obs tool_start`。工作区指令成功读取时发 `mei.obs workspace`，只携带加载标志。交互运行把 PNG/JPEG 解码为有界灰阶字符预览，经 `mei.obs image` 发给 Calyx。原图片完整保留在工具结果里。理由：前端以真实运行结果识别状态，避免从 traceback 文本或普通 stderr 猜测；灰阶预览可在备用屏重排，不依赖宿主图形扩展。 -/
/-! D25 Rust 和内嵌 Python 共同构建，私有控制信道使用有长度的二进制帧。引导器可省去 JSON 和 base64
导入。定位读取保留子孙共享的写偏移，小输出随同已有响应传回，减少每次工具调用重新打开文件的开销。
无名捕获首次以硬链接验证交接能力；无法创建或交接无名文件的环境使用独占命名文件。
无需交接的无名文件随最后一个 fd 关闭自动回收；超预算或非 UTF-8 的输出交接原 inode，使后续写入仍到达同一路径。图片经过管道时保持原始大小，Rust 只在模型边界做一次 base64 编码。被否：在私有信道发送 JSON
及 base64，那会增加启动导入、管道传输量，并让交互预览重复解码。 -/
/-! D26 ACP 排空者由输入与回合完成事件唤醒。EOF 结束输入，但已排队的回合仍可结束；
完成前已经到达的匹配取消仍参与结束判定。被否：两条独立通知通道加定时检查，由定时间隔拖延回合结束。 -/
/-! D27 Python 和环境安装器的退出等待使用 Windows 子进程句柄或 Linux pidfd。同一调用者在截止后保留 kill
和 reap 的责任。Linux 内核不提供 pidfd 或沙箱拒绝它时，以及没有原生等待实现的平台，使用有界退避。
kill 失败后只检查退出状态，已退出便完成收口，仍在运行便返回诊断。成功发出 kill 后由调用者收割。
被否：在库级代码接管进程全局的 SIGCHLD。 -/
/-! D21 任务进行中的 Steer 接到本波最新一条 tool_result 文本末尾，不打断当前工具调用。

决定：`agent::run` 在整波 `exec` 全部返回之后才 `steer()` 取尽已到达文本，按到达序追加到
该波最后一条 `tool_result` 的 content 文本（字符串直接接；含图片时接在既有 text 块或新建
尾部 text 块），行前缀 `user: `。Face 经 `MEI_STEER_PATH` 追加 JSONL 行投递；核只在工具波
边界读取，因此进行中的 python 调用与在途的 `post` 都不被改写。Esc / 杀组仍是取消，与 Steer
分立。无下一条 tool_result 时丢弃已到达文本，不另开 user 消息。

理由：人要在长工具波中途改道，又不能把已发出的请求或正在跑的副作用撕开；接到最新工具回复
末尾是城侧已验证的落点，也是本核最小可观测形状。被否：①打断当前 `exec`——取消已有专门指令；
②另开一条 user 消息——多一轮角色边界，且与接到工具回复末尾的合同不符；③改写已组装请求——
在途字节无法收回。
-/
/-! D22 Mei 在 `--acp` 下成为面向文本会话的 ACP v1 **agent** 子集（stdio JSON-RPC），复用同一
Magpie + python 核；城已有的 harness **client** 可粘贴 `mei --acp` 入座，无须改 client 或 HTTP
`POST /acp`。一条连接一次 `session/new`；`mcpServers` 忽略；`resource_link` 以 name/uri 进入提示。
取消置位后不再启动下一 `post`/`exec`（不中断已在途的 HTTP）。失败收口用 `close` 保 spilled。
理由：锁定目标是「支持 ACP 的 harness 像工具一样调用 Mei」，对称面是 agent 而非再做一个 client。
被否：经 HTTP `/acp` 伪装、把 Mei 做成 MCP 工具、依赖 `agent_protocols`、同连接多会话隔离、
自动连 MCP、在途 HTTP 强制中断、在 `session/new` 前 spawn python。 -/
