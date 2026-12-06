-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-! # Calyx 的规格

`Calyx/` 是生产终端壳（非 Archetype）：托住 harness 给人键入与阅读的外圈。
它同时服务 sprawling 城控制台与 Mei 无头 Face。整壳（输入、终端模式切换、编辑器、
菜单、屏面编排、Mei/城交互面、进程启动缝）以 Zig 为唯一实现；帧渲染叶在
`Calyx/ffi`。Rust 只保留城 / wire / kernel（及必要时的 child 宿主）适配，经窄
ABI 向壳供事件、执行壳发起的城动作。WebUI（未来 `RefRain/`）是另一消费者，
本规格不拥有它。
-/

/-! ## 1 需求分解

| 单元 | 责任 | 语言 |
|---|---|---|
| 终端壳 | 原始模式、按键/粘贴/缩放、编辑器、斜杠菜单、终端模式切换、屏面编排、OSC 7501、Mei 与城交互面、`--replay` 与 `mei` 解析 | Zig（`Calyx/shell`） |
| 帧叶 | scene → 一帧字节 | Zig（`Calyx/ffi`） |
| 城宿主 | 城进程的生命周期、`wire` 记录、斜杠/房间动作、关闭与配对等须触达 accounting/kernel/wire 的调用 | Rust（窄 ABI） |
| Mei 核 | 无头 `mei` 进程本身 | 独立二进制；壳负责 spawn/停组 |
| 装配 | `sprawling-calyx` 链宿主；`calyx` 二进制由 `Calyx/build.zig` 产出；`@sprawling/mei` 归档携 `mei`+`calyx` | Zig + Rust 宿主 |

Calyx 不实现模型环、不声明工具、不注入 AGENTS。Mei capture 的 session owner 由 Calyx 担任：
每次 run 以独占创建取得独立捕获目录；名字含进程号与进程内单调计数，同名既有目录保留并尝试下一候选。
Calyx 通过 `MEI_CAPTURE_CREATED=1` 把空目录交给 Mei。成功段保留 session 所有的 spilled 文件，
失败或取消段整目录回收，只有确认未写盘时才删除。
-/

/-! ## 2 验收标准

- 交互：`calyx` 在工作区打开 Mei 后端；`MEI_BIN`、同目录 sibling、或 PATH 名 `mei` 解析无头核；
  `/new`/`/n`、`/resume [jsonl]`/`/r [jsonl]`、`/quit`/`/q`、Esc 保持 Console §8-174 的会话边界；
  无参 `/resume` 恢复刚离开的非空会话。`/e`/`/effect` 打开 Magpie `reasoning_levels` 的二级选单，选择下一次请求的 effort。
  横幅显示 cwd、已有 Git 分支和已加载的 `AGENTS.md`；composer 显示实际或 requested model/effort、会话累计 `step` 和会话累计输入 token；
  已用量是 `input_tokens + cache_creation_input_tokens + cache_read_input_tokens`，不是累计多轮账单。
  `/usage` 显示记录中的每次供应商响应的完整 usage JSON，包括缓存读取、写入和供应商特有字段。
  命中汇总只使用供应商同时报告可比输入总量与缓存读取量的响应。回放、恢复与进行中的任务均可查看。
  状态行在当前列宽内排版：room 名保留可见，过长 offer 以省略号截断；不得为画不下的 offer 预留空白挤掉 room。
  运行中用一处活动状态区分等待模型和执行工具；`mei.obs` pulse/model/route/usage 不落成 Note；图片块只显示简短图片提示，不显示 base64；Esc 在 Windows 上结束子树。
  Mei 视口在进入时清屏并立刻画出贴底的 composer；转写（含用户自己的每一轮）整帧重画，长答复向上滚动，输入框留在窗口底部；终端尺寸变化按新的列宽重排。`/ ` 打开 Mei 自己的命令菜单。方向键只在输入的最前／最后（或正在翻历史时）召回历史，否则在多行间移动，宽字符按列对齐。Python 调用默认折叠，显示状态与耗时，可展开输入、输出或两者。Mei 横幅不写 WebUI 提示。城继续使用主屏增量帧。
  Esc 仅清草稿或停止当前 run，空闲时不动作，绝不退出 Calyx；只有 `/quit`/`/q` 关闭终端面并回收其子树。
  `/resume <jsonl>` 在切换前拒绝空文件、损坏行与不满足 Mei 消息契约的日志，诊断为 `E_MEI_SESSION` toml 块；无参 `/resume` 在无非空前会话时提示明示路径。
  成功回合将 Mei 发出的 `mei.obs system_prompt` 和 `mei.obs session` 与消息一同提交，恢复时由 Mei 读取快照与会话 ID。转写省略这两行。
  任务进行中提交的普通文本是 Steer：写入该 run 的 `MEI_STEER_PATH` JSONL，不启新进程、不杀组；
  Mei 在下一波工具结果末尾消费它。运行中可用 `/usage` 查看用量，Esc 停止当前运行，`/quit` 关闭终端面；其余斜杠命令等待任务结束。
- 城：`sprawling` 经宿主 ABI 进入同一套 Zig 壳；斜杠、远程钩子、生命周期与今日 Console 合同一致。
  CLI 的 Esc 每次只执行一个动作：关菜单、清草稿，或向宿主提交 `/stop`，复用当前房间的
  run 选择和空闲反馈。安静宿主的 Esc 请求回到 CLI，尚未确认的 `/quit` 用 Esc 取消确认。
- 无头 `mei -p`、`mei --resume` 与管道 stdin 不依赖 Calyx 进程。
- 每个交互 run 的 capture 目录只经子进程环境传入；成功时保留 spilled，失败或取消时删除整个未提交目录。
  删除只发生在本次 run 独占创建的目录上，既有同名目录永不删除；日志已写盘或回滚失败时一律保留文件。
  会话追加先在内存中预留行，再持锁检查日志基线并写盘，因此写盘成功后不再有分配失败；
  基线已被另一实例推进时拒绝旧段并要求重新 resume；写盘失败而回滚成功才算"确认未写入"，回滚失败为不确定。
  导入在测量文件长度与读取历史期间持共享锁，于是历史与 `log_len` 来自同一快照，导入后的 stale 检查仍然有效；导入返回前释放该锁。
  追加诊断可持有静态文本，完全耗尽的分配器也不会使错误路径 panic。
- 读行：实时 stderr、`--replay` 与会话导入共用一个可增长读行器（`Calyx/shell/mei_line.zig`）与同一上限
  32 MiB；超过上限是一次带 `E_MEI_LINE` 诊断的失败，不是静默停止，也不是被截断的行。
- `Calyx/src` 不得再含壳实现（输入/终端模式切换/编辑器/菜单/屏面编排/按键/Mei 交互面）；由
  Calyx 壳残留门禁与 `zig build test`（`Calyx/`）守住。
- **兼容回归**（生产门）：Mei 交互与无头、城控制台斜杠、帧叶 vt100 对照。
  城生命周期的 Rust 宿主测试重放 160 个转移向量。Zig 壳测试由宿主态帧驱动，检查按键动作的回传与终端呈现。
- **模糊测试**：对 argv/`--replay`、编辑器输入、termio 字节流、scene 写叶（含既有敌意字节）、
  城宿主→壳事件载荷，在 `ReleaseSafe` 下跑种子循环（或同等 fuzz）；结果仅为良类型事件/状态或拒绝，
  从不陷阱。
- **压力 / 内存**：编辑器与屏面重绘在可检测泄漏的分配器下循环；C ABI 缓冲越界路径只答
  BufferTooSmall；帧之间不累积泄漏。默认 `zig build test` 至少含一处 GPA/泄漏断言。
- `cargo test -p sprawling-calyx --lib`、`cargo test -p sprawling-console-ffi --lib`、
  受影响的 sprawling 装配与 Mei 测试绿色。
-/

/-! ## 3 假设与歧义

- 现代终端；Zig 钉 0.17.0（与 `Sprawling/desktop/ffi/zig-version` 同钉）。
- 不单独发布 `@sprawling/calyx` npm 根包；Mei 核进程内不链 Calyx。
-/

/-! ## 4 现状分析

Zig 壳源在 `Calyx/shell`，由 `Calyx/build.zig` 构建可执行文件与静态库；帧叶在 `Calyx/ffi`。
Rust `sprawling-calyx` 只保留城/Mei 宿主适配与对外库面（`sprawling` 的 `pub use calyx::console`
经宿主转发进 Zig）。Console 合同正文在 `Sprawling/app/spec/Console.lean`（本 Spec 引用之）。
-/

/-! ## 5 权威信源

- User ruling：顶层 `Calyx/`；生产包；服务 sprawling 与 Mei；Mei 不含壳；整棵 Calyx 迁 Zig；
  零未来债务（不得半迁、不得留下待拆脚手架）。
- `Sprawling/app/spec/Console.lean` §8-174（Mei 斜杠与会话）。
- `Mei/Spec.lean` 进程 Face。
-/

/-! ## 6–17

命名：产品名 Calyx；crate `sprawling-calyx`；二进制 `calyx`（Zig 产出）。禁止在 Mei 核内复制 TUI 类型。
-/

/-! D1 Calyx 是唯一终端壳权威；城与 Mei 后端都是它的适配。 -/
/-! D2 Mei 交互只经进程 Face spawn 无头 `mei`。 -/
/-! D3 不设 Archetype 前缀；本包为生产面。 -/
/-! D4 `@sprawling/mei` 归档与平台包同时携带无头 `mei` 与交互 `calyx`；npm 根包暴露 `mei` 与
`calyx` 两个 bin（同一 shim）。入口名 `calyx` 恒 exec 面并设 `MEI_BIN`；入口名 `mei` 在 TTY
且无 `-p`／`--resume`／`--acp` 时 exec `calyx` 并设 `MEI_BIN`，否则 exec 无头核（含非 TTY
stdin）。理由：一次完成要求无参 TTY 与显式 `calyx` 均可进交互；无头 `--resume`／`--acp` 是核
旗标，不得被面吞掉；「Mei 不含壳」约束的是核进程不内嵌 TUI，不是拒绝同归档并列二进制。被否：
只发无头核、强制人另装 `sprawling` 并手写 `MEI_BIN`；把 Calyx 链进 `mei` 进程；TTY 上把
`--resume`／`--acp` 交给只认 `--replay` 的 `calyx`。 -/
/-! D5 Mei 状态行采用会话累计值。每条助手响应加一步，包括 Mei 以 `tool_wave_unpairable` 观测记录的响应。provider 返回的输入、缓存创建和缓存读取 token 求和后计入同一会话。部分缺失的历史用量显示为未知或下界。恢复重放已保存的统计观测，`/new` 清零。每次请求的窗口比例省去，同一段历史被多次读取时确实产生多份会话输入 token。理由：提交新任务与运行模型工具只改变会话内的计数，单次请求读数不能满足会话累计口径。 -/

/-! D22 Cargo 构建 Calyx 时，渲染叶包通过 `cargo::metadata=zig_source` 交出其 Zig 源目录，
壳的构建脚本从 `DEP_SPRAWLING_CONSOLE_LEAF_ZIG_SOURCE` 取得目录并传给 Zig 的
`-Dconsole-leaf`。Zig 的本地缓存放在 Cargo 的 `OUT_DIR`，归档内的源码目录保持只读。
元数据缺失或无法解码时，`E_CALYX_ZIG_SOURCE` 指明壳的 Cargo 清单和移除构建脚本覆盖的办法。
直接在仓库的 Calyx 目录运行 `zig build` 时使用 `ffi/zig`。
理由：Cargo 将壳和渲染叶归档为独立的包，渲染叶是其 Zig 源的唯一拥有者。被否：从壳查找
嵌套的 Cargo 包，发布归档没有该目录；在壳的包里再携带一份渲染叶，两个拷贝会漂移。
验收：分别解开 `cargo package` 生成的壳和渲染叶归档后，通过原构建脚本构建壳与可执行文件。 -/

namespace Calyx.SessionTotals

structure Totals where
  steps : Nat := 0
  input : Nat := 0
  missing : Nat := 0
  deriving DecidableEq

def response (totals : Totals) (tokens : Option Nat) : Totals :=
  ⟨totals.steps + 1, totals.input + tokens.getD 0,
    totals.missing + if tokens.isNone then 1 else 0⟩

theorem response_counts_without_usage (totals : Totals) :
    response totals none = ⟨totals.steps + 1, totals.input, totals.missing + 1⟩ := by
  simp [response]

theorem response_accumulates_across_submissions (totals : Totals) (first second : Nat) :
    (response (response totals (some first)) (some second)).input =
      totals.input + first + second := rfl

end Calyx.SessionTotals

/-! D17 Mei 的退出显示由结束结果与诊断决定。进程失败投影 `Failed`，服务端截断在诊断中写明 `max_tokens`。理由：通用错误标作 `Limit` 混淆传输、协议、启动和截断，误导恢复操作；城仍以账本 `Completion::Limit` 表示确实发生的上限。 -/

/-! D18 Mei 的活动行与工具结果

等待模型时在紧凑的区域绘制由连续细竖纹组成的明暗叠浪，并标为 `thinking`。Ghostty 与 Kitty 直连时使用透明像素图层复现细纹。较小窗口和其他终端使用字符绘制，标签在每个窗口尺寸保持原位。收到工具开始观测后，浪纹向右收拢成两道短笔画，标签改为 `python running`。两道笔画以 2600 ms 为一轮交替收放。工具返回后，成功的笔画折成 `✓`，失败的笔画停顿后分出一点成为 `!`。收势为 1000 ms，随后保持 250 ms。转写与诊断即时绘制，工具行保留对应结果标记。任务失败时立即显示 `Mei failed` 并收势，包括等待模型时失败和工具刚返回后失败。任务成功时显示 `Mei done`，已有工具收势在原位画完。新任务清除上一活动，新工具开始取代上一工具收势，取消结束活动。历史回放显示静态结果。

壳单调计时，只在活动笔画变化时重画对应终端格并恢复输入光标。新内容、交互和窗口变化走正常帧；窄窗优先留标签。设置 `CALYX_REDUCED_MOTION=1` 时直接绘制各阶段的稳定形状。用简短状态和低幅动作保持阅读节奏，重复快捷键和耗时说明让位于工具名。输入光标由终端持有。
-/

namespace Calyx.Activity

inductive Phase where
  | thinking | running | done | failed
  deriving DecidableEq

def endingMs : Nat := 1000
def holdMs : Nat := 250

def visible (phase : Phase) (age : Nat) (next : Option Phase) : Option Phase :=
  match phase, next with
  | _, some .running => some .running
  | .done, next => if age < endingMs + holdMs then some .done else next
  | .failed, next => if age < endingMs + holdMs then some .failed else next
  | _, next => next

theorem finish_holds_when_reply_arrives (age : Nat) (h : age < endingMs + holdMs) :
    visible .done age none = some .done := by
  simp [visible, h]

theorem next_call_takes_precedence (phase : Phase) (age : Nat) :
    visible phase age (some .running) = some .running := by
  cases phase <;> rfl

end Calyx.Activity

/-! D19 Windows 控制台使用 UTF-8 输出代码页。`termio` 与控制台模式一起记录并恢复代码页，部分初始化失败亦恢复。理由：同一帧的宽字符依赖 UTF-8 解码，默认代码页会令实际终端列数偏离帧的测量。 -/

/-! D21 控制台按可见窗口绘制，各入口拥有自己的终端标识

在 Windows 宽窗口中无参启动 `sprawling` 并确认创建城市。CLI 的 composer 贴住可见窗口底部，城市目录右侧放得下时显示监听地址与 `/web` 提示。所有平台的城市主屏帧由 `Screen.frameEntries` 查询 `termio.size()`，尺寸查询失败时由 `termio` 统一回退。固定以 80 列 × 24 行绘制会在较高窗口中抬高输入框，也会让足够宽的窗口丢掉提示。

终端初始化从入口接收标题与光标样式。城市写入 `sprawling · closing this window stops it`，Mei 从首次写入起使用 `mei`。OSC 7501 的状态报告从调用者接收应用标识，Mei 发送 `app=mei`，清除序列保持不带应用标识。共享初始化写入城市标题再由 Mei 覆盖会在终端上短暂暴露另一入口的身份。

安静宿主在备用屏中央分别画地址、`Enter WebUI · Esc CLI` 和配对操作，每行独立居中。浏览器可打开私有跳转文件时，Enter 自动完成首次配对。WSL 使用普通地址，首次配对用下述组合键。

D21a 安静宿主按住 Ctrl+G 才显示开页码。一次新的组合键按下只请求一次，重复键不签发。宿主 `pair_code` 的 `arg` 是请求编号，`pairing` 结果以该编号的 4 字节小端序及 1 字节状态（0 为码、1 为失败说明）开头；只接收当前按住时那次请求的结果。G 松开、最后一个 Ctrl 松开、焦点丢失或离开安静宿主时擦掉码，松开无关键不影响显示。码放不下时提示拉宽；点击可见码的任一字符复制全文。签发与复制反馈在备用屏显示四秒，码不写入主屏转写。终端输出失败后停止绘制，仍尝试恢复备用屏、输入报告、光标与 raw 模式。Windows 用控制台键与鼠标记录及 Unicode 剪贴板。Unix 在备用屏请求 Kitty 按键释放、修饰键和基础布局键报告，以及焦点和鼠标报告，经 OSC 52 交给终端写剪贴板，终端可以拒绝该请求。终端不能报告释放时仍可按 Enter 开页。选择两个左手按键避开功能键层；单键和切换式显示会意外触发或让码在操作者松手后留在屏上。Enter 始终可用，Esc 回 CLI。回环浏览器的有效期和兑换见 `Sprawling/wire/spec/Reception/Pairing.lean` §8-95。

验收：`zig build test` 检查长城市目录在给定窗口中的贴底布局与 `/web` 提示，以及 Mei 和城市的 OSC 应用标识与清除序列。安静宿主的输入回放检查只签发一次、忽略迟到结果与无关键释放、按住时仍可用 Enter。渲染测试检查完整码、窄屏提示和可点击区域。Kitty 回放用基础布局 G 匹配 Ctrl+G，Windows 焦点记录清除失去释放事件的 G 状态。
-/
/-! D5a Calyx 拥有交互 session 的 spilled captures，并按 run 回收未提交目录。理由：只有 Calyx 持有正式日志的追加结果，能区分成功、确认未写入与回滚后不确定；Mei 在进程边界前无法作出最终保留决定。路径可跨 Python 进程与 resume 使用；Python 退出不等于 session 所有权结束。目录由 Calyx 独占创建，只有这个创建事实授权失败、取消与析构时的递归删除；回滚失败的追加视为"可能已写盘"，不删除任何捕获文件。被否：由 Mei 在解释器退出时决定交互 session 的最终保留（看不到其后的日志追加结果），以及只凭进程号、时间和计数生成的路径删除既有目录（可能删除其他 run 的内容）。 -/
/-! D6 `calyx` 二进制是壳的装配根；墙钟采样在进入壳时注入，库面仍可接收宿主提供的时刻。 -/
/-! D7 整壳 Zig；Rust 只做城/线/核宿主

决定：`Calyx/shell` 是终端壳的唯一实现（输入、终端模式切换、编辑器、菜单、屏面编排、按键映射、
Mei 与城交互面、启动参数与 `mei` 程序解析、Mei 子进程生命周期）。`Calyx/build.zig` 是 Calyx
下全部 Zig 的构建权威，产出 `calyx` 可执行文件与供宿主链接的静态库。帧叶仍在 `Calyx/ffi`，
壳在进程内直接调用叶，不再经 Rust 画帧。Rust 仅实现窄宿主：把 `wire`/accounting/kernel 的
记录与动作接到壳的 C ABI；既有 `unsafe` 仍只出现在 `Calyx/ffi`（及若壳静态库由该包链接时的同包
包装）的未触及旧文件中，新增与变更文件由 `xtask unsafe` 判零，迁移契约见 `Calyx/ffi/Spec.lean` D13。壳侧 C ABI 使用调用方持有缓冲与显式长度；可分配逻辑取 `Allocator` 参数。Zig 钉保持
0.17.0，除非另有 SPEC 改钉。

城进程的启动、停止与交接由 `calyx::console::lifecycle::step` 决定，模型见
`Sprawling/app/spec/Console/Lifecycle.lean`。城宿主把 `Face` 经 C ABI 投影给 Zig，
壳按收到的面切换终端并把请求送回宿主。浏览器、信号和 worker 完成事件也进入同一个宿主状态机，
因此将转移复制给壳会让无终端的城与交互城使用不同的规则。Zig 的 `lifecycle.zig` 只保存投影的面及载荷。

机器门禁：`cargo xtask residue`（或同等 Calyx 壳残留检查）拒绝 `Calyx/src` 下壳实现路径的回归
（编辑器、终端模式切换、按键、菜单、屏面编排、UI 主循环、Mei 交互面等）；允许的 Rust 路径仅宿主与
库根。`zig build test` 在 `Calyx/` 下覆盖壳与叶。

理由：人的立场要求整棵 Calyx 为 Zig，且禁止半迁与未来拆脚手架成本。城的 tokio/`wire` 类型留在
Rust 是宿主边界，不是壳实现。

被否：①只迁启动缝或只加深帧叶——半迁；②Rust/Zig 双实现并行——永久债务；③导出面使用隐藏全局分配器。

代价：城记录泵与斜杠动作须经 ABI；一次迁移动作面大，但完成后无第二套壳可漂移。
-/

/-! D23 城终端在 UI 线程依序消费暂存的转写、通知和房间状态。输入、账本订阅及宿主回调共用同一终端会话。
每轮只从通知和账本各取至多 64 项，沿账本顺序生成转写，首帧、选择变更或一批提交后的状态只取一次。
通知信道随终端的消费端关闭。先取尽全部提交再入定长队列会挤掉已生成的转写，通知转发线程持有宿主又会使自己的发送端一直存活。

房间状态按小端序紧密排列：等候数 u32、活动标签 u8（0 空闲、1 等待模型、2 执行工具）、
房间、模型及等候文字的三个 u32 字节数，随即是三段 UTF-8；执行工具时再带 u32 字节数和工具名。
壳只在整帧可读时换入新状态。活动标签以工具调用为先，运行中无调用则为等待模型。
关闭确认的动作只在活动区显示，确认期间其他操作提示让位。
poll 的长度超过接收区时表示完整事件需要的空间，事件仍居队首；壳扩容后取同一事件。
安静宿主保留最近 512 条转写，按进入次序回放。每条独立拥有正文，淘汰和回放后释放；共用一块长期 arena 会保留已淘汰的全部旧正文。
-/

/-! D24 城 CLI 的 `/stop` 取消屏上正跟踪的 run，前提是已发布的视图证实它已开始、
未冻结、地址是当前房间。先用 `RunView` 查前台 run；无前台 run 或仍需确认时从 `CityView.runs` 读取同样条件的候选。
无前台 run 且有唯一候选就发送已有的 `Cancel`。零个保留空闲提示。前台 run 已结束但还有别的候选，
或无前台 run 而候选不止一个时，逐个给出带 run ID 的 `/wire cancel` 命令，等人选择。
城市视图拒答时报告无法确认；不能把读失败解释为空闲。无参 Esc 走同一入口。
只靠转写记忆会漏掉仍在运行的房间；用另一条运行接替刚冻结的前台目标会中止操作者没有选中的活。
`a_reselected_room_stops_its_only_published_run` 经正常 CLI 与 `CommandDesk` 验证选择；
历史城市的 PTY 复验验证 `cancel_received` 与 `run_frozen` 到达同一 run。
-/

namespace Calyx.RoomStop

def inRoom (here : String) (started : List (Nat × String × Bool)) : List Nat :=
  started.filterMap fun (id, addr, active) => if addr = here ∧ active = true then some id else none

theorem anotherRoomCannotEnter (here there : String) (id : Nat) (rest : List (Nat × String × Bool))
    (different : there ≠ here) : inRoom here ((id, there, true) :: rest) = inRoom here rest := by
  simp [inRoom, different]

theorem frozenCannotEnter (here : String) (id : Nat) (rest : List (Nat × String × Bool)) :
    inRoom here ((id, here, false) :: rest) = inRoom here rest := by
  simp [inRoom]

end Calyx.RoomStop

/-! D8 console 场景条目的本地时刻经 `console_ffi::zone` 读，chrono 已出树

决定：`calyx::console::local_time::local` 把一条记录的 UTC 毫秒渲染成「本地午夜以来的秒」（`Calyx/ffi/Spec.lean` §8 的 `TimeOfDay`），经 `console_ffi::zone::seconds_since_midnight`；系统时区由 OS 按那一刻自己读，Calyx 不再依赖 chrono。

理由：RUSTSEC-2026-0543（chrono 全部版本停止维护，2026-11-17 发布）经 Calyx 的直依赖进锁，release 的 advisories 门按设计在任何暴露下保持红色；console 场景时刻是 chrono 在树里的最后一个一产业务用途，其余时间需求已由自研 UTC 时钟（`runtime::clock`）与 std 承担。

被否：①`deny.toml` 登记 ignore——清除条件在上游手里；②chrono 换 `time`/`jiff`——`runtime::clock` 已覆盖 UTC 数学，这两个只为取本地偏移而来；③「当前偏移」算术——跨夏令时边界的旧时刻差一小时，OS 按时刻换算与 chrono 旧行为等价（细节与 SAFETY 前提在 `Calyx/ffi/Spec.lean` D12）。
-/

/-! D9 Mei 短命令与无参恢复归 Calyx：`/n` 等价 `/new`，`/r` 无参恢复刚离开的非空会话，`/q` 等价 `/quit`；`/e` 只改后续请求，不伪造当前 route 已确认。模型切换不另做 `/m`，由 Magpie 路由拥有。Esc 只停止，不退出。 -/

/-! D13 composer 优先显示房间与紧凑会话读数

决定：在同一行先给房间完整可用宽度，剩余空间才画 offer。Mei 的紧凑会话统计和请求档位
位于模型标识之前；统计不被长模型名挤掉。理由：地址决定输入去向，统计能说明最近的工作，
模型的长路由标识可以省略。被否：按比例分给地址与模型，使窄窗丢失房间的末段。
-/

/-! D14 交互恢复先验证可续聊性

决定：`Session.import` 在一个共享锁下验证导入快照。消息契约见 `Mei/Spec.lean` 与
`Mei/src/resume.rs`：第一条消息是 user，role 是 user 或 assistant，content 是字符串或数组，
最后一条消息是带 `stop_reason=end_turn` 的 assistant。Mei 的观测记录保留在快照中，
但不影响消息边界。失败返回带具体位置的 `E_MEI_SESSION`，当前会话与转写继续可用。
已落盘的完整会话在追加取消的统计观测后仍能恢复。只读 `--replay` 保留对不完整转写的支持。
理由：在接受路径时报告问题，让用户在发送新任务前知道恢复结果。被否：等下一次发送时由核拒绝，
使界面先投影一个不能续聊的会话。
-/

/-! D25 输入与退出的两个边界

括号粘贴把 LF、CRLF 和 CR 各自解释为一个换行，保留空行。不同终端发送不同形式的换行，
输入不丢失段落边界。子进程标准输出的读线程独占其管道直至读完，wait 只回收进程及仍由
进程对象拥有的资源。否则快速成功退出时可能提前关闭管道，把成功误报为读失败。
-/

/-! D12 任务进行中的普通提交是 Steer，经 `MEI_STEER_PATH` 投递给无头核

决定：Calyx 在每次 run 的 capture 目录**旁**独占创建 `{capture}.steer.jsonl`（兄弟文件，
不写入 capture 目录内），经子进程环境 `MEI_STEER_PATH` 交给 Mei；人在进程仍在时提交的
非斜杠文本追加一行 `{"text":"…"}` 并 flush，不 spawn 第二个 `mei`、不关闭当前组。斜杠在
运行中仍提示「Esc 才停止」。Esc 仍是杀组取消，与 Steer 分立。理由：核的落点是「接到最新
tool_result 末尾」（`Mei/Spec.lean` D21），面只需提供不打断的投递缝；文件 JSONL 跨平台、
可与 capture 同生命周期回收；capture 目录必须保持空才能被 `MEI_CAPTURE_CREATED` 采纳，
因此 steer 不得落在目录内。被否：①保持「运行中拒绝一切输入」——人无法改道；②经仍打开的
stdin 混写 prompt 与 steer——无头 `read_to_string` 合同与 argv `-p` 长度限制都会被撕开；
③打断当前 python 调用——取消已有指令；④steer 放进 capture 目录——破坏空目录采纳。
-/

/-! D10 实时、回放与会话导入共用一个可增长读行器，单行上限 32 MiB

决定：`Calyx/shell/mei_line.zig` 拥有「一条 Mei 消息行」的读取、上限与超限诊断；实时 stderr、
`--replay` 与 `Session.import` 都经它，整行读出后才算一条消息，超限以 `E_MEI_LINE` 结束该次运行、
回放或导入。理由：一条消息行是一个完整 tool_result，可以携带图片的 base64（单图上限 5 MiB，
base64 约 6.7 MiB），而固定的 4 KiB/64 KiB 缓冲、两个互不相干的上限与「读不全就 break」会让实时面
与回放在含图会话上静默停住，`/resume` 另有整文件 64 MiB 的第三个上限。上限 32 MiB 覆盖一次
python 调用允许的图片总量与 JSON 信封。被否：①加大固定缓冲——仍是静默悬崖，且每条行都占满；
②无上限——内存无界；③按行截断——伪造观察；④保留整文件上限——同一规则的第二份副本。
-/

/-! D11 Mei 面流式呈现：活动区草稿 + ≤360 Hz 合并提交

场景：1k+ TPS 的模型（或同等速率的 `mei.stream` 增量行、突发回放）在 Calyx CLI 上输出；
人在 360 Hz 显示器上阅读。若每个增量立刻整帧重画，终端写入积压、撕裂，键入被拖住。

决定：
1. 进行中的助手正文只进活动区 `Replying`（`Calyx/ffi` 词表），不写转写；完整答复、
   `mei.stream` 的 `commit`、或 run 结束时的未提交草稿，才写成一次 `Entry.Reply` 进回滚。
2. `Calyx/shell/mei_present.zig` 拥有呈现节拍：脏状态由事件（记录、流增量、键、粘贴、
   缩放、结束）置位；呈现至多 `MAX_HZ = 360`（最短间隔 `1_000_000_000 / 360` 纳秒）。
   键/粘贴/缩放/结束强制立即呈现。中间帧不排队。保留的转写在入日志时深拷贝到
   `log_arena`（D16 记下它由 Mei 面持有），呈现前不借用 `frame_arena` 或 `Seen` 的可变字段（含 `model`）。
   子进程记录和完成事件在队列首次变为非空时唤醒界面，与终端输入共享系统等待。排空队列时一并复位通知。
   显示节拍、回放、关停期限或事件源不可用时的兼容路径使用计时器。
   开面、提交任务和任务结束时各请求一次 Git HEAD 查询。查询在工作线程执行，通过同一队列更新横幅。查询期间的重复请求合并为一次续查。
3. 线型：`{"type":"mei.stream","kind":"delta","text":…}` 追加草稿；
   `{"type":"mei.stream","kind":"commit"}` 把草稿提交为 `Reply`。完整
   `role`/`content` assistant 行仍按既有投影；若当时有草稿则先丢弃草稿再投影完整正文。
4. 会话 JSONL 收完整消息行、恢复所需的 `mei.obs system_prompt`、`mei.obs session` 和供应商 `mei.obs usage`。
   失败的已建立会话可追加已收到的 usage 与累计计数，继续排除未完成的消息。`mei.stream` 不进 `pending` 追加。
5. 本决定只约束 Calyx CLI（Mei 面）；不改 RefRain；不强制 Mei 核改 D2 非流式 HTTP——
   核仍可发完整消息，壳侧节拍对突发完整行与增量行同样生效。

理由：显示刷新是观察上限；超过 360 Hz 的帧对人不可见却占用写入与排版。草稿进活动区
守住「转写只写一次」（`Calyx/ffi/Spec.lean`）。节拍与脏位在壳，叶子仍无时钟（D1）。

被否：①每行一帧——高 TPS 下必然积压；②把增量写入转写——污染回滚且与 write-once 冲突；
③用动画/跳秒制造「在动」——违背「不发明运动」；④无上限帧队列——延迟无界；
⑤在 RefRain 或 Mei 核内做帧合并——锁定范围是 Calyx CLI。

验收：`mei_present` 的节拍与深拷贝单测（源 `model`/临时缓冲释放后副本仍可读）；
`mei_observation` 对 delta/commit 与完整行的投影；含 `Replying` 的叶/vt100 帧；
`zig build test`（`Calyx/`）与受影响的 `console_ffi` 测试绿色。
-/

/-! D16 Mei 视口整帧重画，城继续用主屏增量帧

决定：Mei 保留转写并在备用屏按终端列宽整帧重画，composer 锚在底部。默认随尾，Ctrl+End 恢复随尾。滚轮、拖选起点和已选范围使用原始转写条目、展开片段及正文中的逻辑位置。新内容、卡片切换或尺寸变化后，视口重新定位已保存的位置。折叠锚点所在片段时回到该卡片表头。拖选松开时复制按下位置到松开位置之间的内容，软折行保留原有间隔。Unix 与 Windows 尺寸事件立即重排正文，只有没有事件源时回退到尺寸比较。方向键在多行输入内按视觉列移动，在文本开始、末尾或正在翻历史时召回历史。斜杠菜单选中 `/effect` 后进入可用强度选单。直接键入 `/resume` 或 `/r` 时一次 Enter 即恢复上个会话，从命令列表选择时可先补出路径参数。Python 卡片的四种显示为折叠、输入、输出与两者，状态与折叠用分立的单色符号，思考卡片则单击展开正文。活动状态按 D18 在同一位置跟随实际事件。Mei 使用终端的光标配置。横幅保留工作区、Git HEAD 和 Mei 已加载的 AGENTS.md 标记。

Git HEAD 查询为符号分支和分离 HEAD 共用 500 ms 截止时间，超时省略横幅的 Git 标签。Windows 先限时等待子进程，再读取管道已有内容，因为同步管道可能阻塞在读取截止判断前。窗口依照现有安全范围显示 Python 文字。进行中的助手草稿只在当帧尾部画出。已保存的转写深拷贝在 Mei 面持有的 `log_arena`。城控制台使用主屏增量帧、主机自己的回滚与原有斜杠菜单。

每个转写条目至少占一行。排版范围由窗口行数、原始阅读锚点、待滚动行数和选区端点决定，横幅固定显示。卡片编号在条目进入转写时绑定，使窗口外的工具数不参与帧构造。

草稿在提交或被完整助手消息取代时，把草稿的阅读锚点和拖选端点迁到首个回复正文条目。标题和思考条目有独立位置。草稿结束而没有回复正文时，清除指向草稿的临时位置。

理由：增量帧把新行写进上一次活动区的位置，再用绝对坐标把活动区贴到可见窗口底部。窗口变高、答复变长或宽字符把行数算偏时，活动区盖住已经画出的用户句和上一段答复，而且旧行不会按新宽度重折。Mei 是一轮轮的对话，需要的是锚住的输入和会滚动的转写；城的日志仍然要终端自己的回滚。

被否：①让城也进入备用屏——失去主屏回滚，与帧叶「窗口尚有空行时活动区贴底」的决定冲突；②只在启动时清一次屏——尺寸变化和长答复仍盖住旧行；③把 Python 源码继续放进转写正文——人无法把它收成一行耗时。

验收：`viewport` 与 `mei_view` 的帧断言（清屏、无 `/web`、用户句仍在、长转写只留尾部、CJK 窄宽折行不同、四态折叠）；编辑器的行间移动与历史召回；`mei_observation` 的用户句与 Python 耗时；`cd Calyx && zig build test`。
-/

/-! D15 `Calyx/build.rs` 把 cargo 目标映成 Zig `-Dtarget`，与帧叶同一映射

决定：`sprawling-calyx` 的 `build.rs` 读 `CARGO_CFG_TARGET_{ARCH,OS,ENV}`，按与
`Calyx/ffi/build.rs` 相同的三元组映射调用 `zig build -Dtarget=…`（经 `Calyx/build.zig`
的 `standardTargetOptions`），再链接 `sprawling_calyx_shell`。`linux`+`musl` 映为
`{arch}-linux-musl`；`linux` 其它 env 映为 `{arch}-linux-gnu`；Windows/macOS 同帧叶。
对 musl 目标不发出 `dylib=c`/`pthread`/`m`——静态 musl 发行件由 rustc 自己链 libc。

理由：release 的 Linux 行是 `x86_64-unknown-linux-musl` 静态链接；宿主上的 `zig build`
默认编 glibc，壳归档里留下 `pread64`/`mmap64`/`arc4random_buf` 等名字，musl 不提供，
链接 `sprawling` 失败。帧叶早已按三元组 `zig build-lib`；壳缺同一规则。

被否：①只在 CI 设 `ZIG_TARGET` 或改 `release.yml`——权威应在包的 build script，与 cargo
target 同一次构建绑定；②为 musl 另开 feature 跳过壳——静态 Linux 归档必须带 Calyx；
③继续显式 `dylib=c` 给 musl——与 `crt-static`/`static-pie` 冲突。
-/

/-! D20 Calyx 可执行文件交给 Cargo 的 profile 目录

决定：工作区共用 Cargo 的目标与构建根时，构建脚本从 `OUT_DIR` 找到最近的 `build`
祖先，将 Zig 产出的 `calyx` 安装到其父级 profile 目录。文件名由 Cargo 目标系统决定，
Windows 目标带 `.exe`。Mei 的归档入口在同一个 profile 目录读取这份可执行文件。
Cargo 监视交付的可执行文件，以便删除它后一次构建能将它补回。安装副本采用
`build.zig` 的修改时间：生成时刻晚于 Cargo 启动脚本的时刻，把它作为输入会让
已经交付的壳和下游包在下一次构建再次编译。壳、渲染叶和构建规则仍各自触发重建。
读取规则文件时间失败时返回 `E_CALYX_RULE_TIME`，给出规则路径与系统错误；给安装副本设置时间失败时返回 `E_CALYX_FACE_TIME`，给出目标路径与系统错误。两者均以本次构建失败退出。

理由：Cargo 1.100 在 `build` 内增加了包目录，固定向上三层会写入中间产物目录。两代
Cargo 布局的 profile 与 `build` 关系一致，按目录职责定位保留对最低支持工具链的兼容。
被否：固定增加一层会使旧工具链生成的文件离开 profile 目录。
验收：`just dist-mei` 后运行 `just archive-mei`，归档包含同一次构建产出的 Calyx 和 Mei。
-/
