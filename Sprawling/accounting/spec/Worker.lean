-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# accounting::worker

处理审查合并时，工作线程按候选提交分别记本次 run 已派发的检查与已有零退出码的检查。普通 `exec` 成功不能让无关的候选通过 `tested`，一次失败的日常查询也不推翻已有的测试证据。拒绝、超时、仅得后台句柄都不算通过。检查对象以完整提交号为准，其他提交和另一个 run 均不能继承这份记录。审查准入从冻结的 run 读取最后一轮已采纳的策略。只送达而尚未在波次边界采纳的策略不能提前生效。通过评审的工具答复只确认已提交评审，落地结果仍由工作线程写入账本。驱动返回错误或写下 `Cancelled` 时舍弃该 run 暂存的通过与拒绝，候选仍待审。供应方报错、重试耗尽、中断退避都可能留下取消记录。模型驱动的 `Done` 与 `Limit` 允许结算已提交的评审。空答或截断的最后一答只影响任务是否完成，本身不构成投票，也不替代准入证据。harness 走独立路径，不持有评审桌。

`pr open` 已答复等人检查时，即使后续驱动返回错误或取消，也照旧尝试为本项目保存候选并写 `pr_opened`。最终待审列表以实际写入的记录为准。驱动出错或已取消的运行没有显式提议时，沿用原来的检查点范围、忽略规则和敏感内容扫描，把未保存的改动钉在本次运行的私有检查点，写 `checkpoint_committed`，不自动发起提议或改动主干。没有改动就没有额外检查点。

待审请求沿用本次运行的读取边界。本楼可评审自己的项目，其他楼的机密项目或规则不可读的项目不能列出，也不能指定评审。开桌、列出、评审和结算分别检查读取边界，失去读取权限的表决不再生效。

结算和重放只关闭对应的项目、分支和被审提交。旧合并记录没有 `reviewed_commit` 时按其原有的项目和分支关闭，保留其他项目的同名分支。迟到的旧提交评审不能移除已更新的候选。重放规则改变时按 `Sprawling/accounting/spec/Views/Snapshot.lean` §8-24 从账本重建旧的 Standing 快照。

规定 `Sprawling/accounting/src/worker.rs` 与 `Sprawling/accounting/src/worker/hands.rs`：城的唯一写者，和它从外面收下的手。本文件是 `Sprawling/accounting/Spec.lean` 的一个分部；下面每一节保留它在 accounting 规格里的标签 §8-n，别处引作 `Sprawling/accounting/Spec.lean §8-n`，决定引作 `accounting D<n>`。
-/

/-!
### 8-11 accounting::worker：城的唯一写者，和它从外面收下的手（形状 1 数据 + 形状 4 适配器）

```rust
// accounting::worker::hands（形状 1 数据）
/// worker 伸向这台电脑的每一只手，构造时一次交进来。
pub struct Hands {
    pub vault: gateway::Custodian,                       // 生产：Custodian::probe 打开的那一个；脚本：Custodian::in_memory()
    pub clock: Arc<dyn Clock + Send + Sync>,             // §8-3
    pub monotonic: fn() -> Instant,                      // 量时长的单调钟：派活准备、mcp_tools、probe 的用时（`Sprawling/app/Spec.lean` §8-129-2）
    pub machine: Box<dyn Machine + Send>,                // §8-4
    pub read_memory: fn() -> Memory,                     // `Sprawling/app/Spec.lean` §8-46-3
    pub read_volume: fn(&Path) -> Option<kernel::degradation::VolumeSpace>,   // `Sprawling/app/Spec.lean` §8-116
    pub reveal: fn(&Path, &kernel::Address) -> Result<(), AxError>,         // `Sprawling/app/Spec.lean` §8-60
    pub browsers: Browsers,                              // `Sprawling/app/Spec.lean` §8-45-2
    pub desktop_program: DesktopProgram,                 // `Sprawling/app/Spec.lean` §8-4d
    pub recipe_for: fn(&str) -> Result<&'static Recipe, AxError>,
    pub exec_host: ExecHost,
    pub seat_lane: SeatLane,                             // 每条车道在自己的线程上开头调一次，答的东西活到车道结束；生产交 `bin::serving::placement::seat_lane`（`Sprawling/app/spec/Serving/Placement.lean` D46）
    pub affinity: runtime::backlog::RunAffinity,          // sprawling D103 的值，车队原样交进 Backlog::with_affinity
    pub shares: runtime::Shares,                         // 车队的表给每个 run 的份额；生产交 `bin::serving::placement::run_shares` 的答案（同一分部 D47），本 crate 只转交给 `runtime::Backlog::with_shares`
}
pub type SeatLane = fn() -> Box<dyn std::any::Any>;
/// exec 工具取自这台电脑的三件事。
pub struct ExecHost {
    pub python: fn() -> Option<PathBuf>,                 // 宿主解释器；不可用时为 None
    pub shell: fn() -> Option<PathBuf>,
    pub pwsh: fn() -> Option<PathBuf>,                   // PowerShell 7；低于 7 的不算（runtime D30）
    pub confinement: fn(kernel::SandboxArm) -> Result<runtime::tools::Confined, AxError>,
    pub container: fn() -> Result<runtime::tools::ContainerRuntime, AxError>,
}
pub type Browsers = fn(&Path, &storage::BlockOrigin, &city::BuildingRules) -> Result<Vec<Box<dyn kernel::Tool>>, AxError>;
pub type DesktopProgram = fn() -> std::io::Result<PathBuf>;

// accounting::worker::pool
pub struct Memory { pub physical: u64, pub available: u64 }
// accounting::worker::health
pub struct Health(/* 私有 */);   // 记账线程的两个计数，别的线程可读（`Sprawling/app/Spec.lean` §8-98）

// accounting::worker
pub struct RunWorker { /* 私有 */ }
impl RunWorker {
    pub fn new(city_root: &Path, log: Diagnostics, hands: Hands) -> Result<RunWorker, AxError>;
    pub fn over(city_root: &Path, log: Diagnostics, hands: Hands, opened: (JsonlLedger, OpenReport)) -> Result<RunWorker, AxError>;
    pub fn holding(city_root: &Path, log: Diagnostics, hands: Hands, held: (JsonlLedger, OpenReport, Standing)) -> Result<RunWorker, AxError>;
    // 换掉其中一只手的门照旧：with_models、with_connectors、with_clock、with_machine、with_browsers、with_desktop_program
}
// accounting::worker::genesis
pub enum Adopt<'a> { Nothing, Named(&'a [Address]) }
pub fn form(city_root: &Path, adopt: Adopt<'_>, hands: Hands) -> Result<InitReport, AxError>;
// accounting::worker::attend
pub fn attend(worker: &mut RunWorker, desk: &CommandDesk);
// accounting::worker::chain_halt
impl RunWorker { pub fn chain_under_audit(&mut self) -> ChainUnderAudit; }   // 挂上 halt，交回审计线程要的 halt、账本目录与位置
```

```rust
// bin::assembly::production（形状 4 适配器，留在 sprawling）
pub struct SystemClock;                                  // 墙钟，唯一被许可的采样点
pub fn hands(vault: gateway::Custodian) -> accounting::worker::Hands;
pub fn init_city(city_root: &Path) -> Result<InitReport, AxError>;          // form(city_root, Adopt::Nothing, hands(Custodian::probe))
pub fn form_city(city_root: &Path, adopt: Adopt<'_>) -> Result<InitReport, AxError>;
```

**收口带着它是怎样停的**（`accounting::worker::lifetime::closing`、`accounting::worker::desk`）：

```rust
pub enum Closing { Chosen { by: ClosedBy, mode: wire::CloseMode }, Broken { cause: String } }
pub enum ClosedBy { Console, Page, InterruptSignal, BreakSignal, Terminate, TerminalLost }
impl CommandDesk {
    pub fn close(&self, why: Closing);   // 先到的缘由作数；mode 为 Interrupt 时同时记下 interrupting
    pub fn interrupt(&self);             // 收口中升档：从此每条 lane 在下一个安全点读到 Cancel
    pub fn interrupting(&self) -> bool;
}
```

`Chosen` 带上谁关的城与怎样对待还在跑的 run，交接照实写：`Drain` 写「every run under way landed before this line」，`Interrupt` 写「runs still under way were stopped at their next safe point」，`overview` 点名 `by`（控制台的 `/quit`、同一台电脑上的页面、哪一种信号、终端没了）。**原因**：一份把 `Interrupt` 写成「nothing was interrupted mid-command」的交接会让下一任以为每条 run 都按自己的步调落了地；一份把信号写成人主动选择的交接同样说了没发生的事。**否决的方案**：只给 `Chosen` 加一个布尔 `interrupted`——它说不出是谁关的，而服务管理器的 `SIGTERM` 与人的 `/quit` 对下一任是两件事。`Interrupt` 不写 `city_halted`：后台命令经 `Backlog::halt(None)` 停下，lane 在安全点经 `CommandDesk::interrupt_for` 读到 `Cancel`，下次开城这座城不是冻着的。从哪一面、由哪个事件进入收口的权威是 `Sprawling/app/spec/Console/Lifecycle.lean`；本 crate 只照 `Closing` 写交接，不判断缘由。关城路径上的失败经诊断写出，不直接写终端：终端此刻可能已经没了，而写一个没了的终端会 panic。

- **`Hands` 只装直接碰这台电脑的东西。** 墙钟、doctor、内存与卷的计数器、文件管理器、浏览器、正在运行的可执行文件、需求表、exec 的解释器与引擎，以及 vault。它们各自的生产实现住在 `sprawling`，由 `bin::assembly::production::hands` 一处装好。`ModelFactory` 与 `Connectors` 的生产实现不在里面：`GatewayModels` 与 `Residents` 随 worker 住在本 crate，由 `new` 装上（D18）。
- **构造器收一个值，不收九个参数。** 生产的调用方写 `RunWorker::new(root, log, bin::assembly::hands(vault))`；换掉一只手写 `Hands { clock: …, ..hands(vault) }`，或者构造之后调原有的 `with_*` 门。
- **worker 读的每一个时刻都经 `hands.clock`**，包括打开账本、`holding` 为 `last_tick` 取起点、`form` 写创世两行的时刻（§8-3）。
- **exec 的判定留在 worker，读数来自主机。** `limits.shell` 为假时 worker 根本不问 `exec_host.shell`；「坏掉的不交给 run」是 doctor 的判定，所以 `ExecHost` 的路径函数只交可用的那一份（`doctor::host::usable_python`、`usable_shell`、`usable_pwsh`），`limits.interpreter` 决定问 `shell` 还是 `pwsh`；Python 臂用宿主解释器，围栏由楼所选的臂提供，不再另选执行引擎。
- **工作树交出时，运行目录已经存在。** 原生运行和外部代理共用借树入口，检出后先让 `city::prepare_checkout_room` 补齐本次地址，再记 `WorktreeOpened`。准备目录或落账失败都先交还未交付的租约，不让调用方拿到半开的工作树。
- **装配根只留自由函数与直接碰主机的生产适配器。** `bin::assembly` 里剩下：`production`（上面四项）、`listening`（占端口、开写者）、`attending`（起写者线程、接上视图折叠线程与广播，交回 vault 与 `Health`）、`chain_watch`（起审计线程并报告）、`dropping`（拖进对话框的文件）。它们只经本节与 §8-10 列出的 `pub` 面碰 worker。
- **失败**：构造器与 `form` 原样传账本、CAS、`city` 与 `Standing::fold` 的 `AxError`，本节不另造错误码。
- **`Command::Wake`**：装配读取城的 `Watch`，先用现存楼筛规则，再交 `collab::Triage::decide_with_rule`。只用这次命中的规则判事先许可（`city::Watch` §8-7、collab D22）。许可项经 `Unasked::Arrival` 派工，命中未许可规则或落在候补处只给诊断。正文仍以外来 taint 交给 run。
- **测试的手**：`accounting::worker::fixture::hands()` 交一份不碰主机的 `Hands`——内存里的 vault、读墙钟的测试钟、一台什么都没有的机器、宽裕的内存与卷、拒绝的文件管理器、空的浏览器表、拒绝的桌面程序、拒绝的需求表、没有解释器与 shell。要真的某一只手的测试，自己换上那一只。
-/

/-! D10 没有状态的主机读写经构造时交进来的 `fn` 指针进来，和 `read_volume` 一样；只有持有状态的适配器（`Machine`、`Connectors`）才是 trait

理由：一个只包一个函数的 trait 没有第二个方法可换，脚本场景交一个自己的 `fn` 就够了，而且 `fn` 指针不装箱、不经虚表。被否决的做法：一个把内存、卷、随机令牌、打开文件管理器与浏览器捆在一起的 `Host` trait——这些做法的失败各不相同，脚本为了换掉其中一个就得实现全部。
-/

/-! D11 `relay`、`pool`、`desk` 与 `drive_run` 和 `RunWorker` 在同一次改动里搬

理由：它们成环——`relay` 经 worker 的账本写，`pool` 的每条车道跑 `drive_run`，`drive_run` 经 `relay` 写回，`desk` 为 worker 排队命令；先搬其中任何一个，都要一个指回留在 `sprawling` 的 worker 的临时端口，而下一次改动就会删掉它。被否决的做法：一个一个搬、中间架临时端口——每个临时适配器都是一个只活一次改动的第二权威。
-/

/-! D12 装配根留在 `bin::assembly`：只留自由函数与直接碰主机的生产适配器

`listening`、`attending` 的起线程那一半、`chain_watch` 的起审计线程那一半、`dropping` 与 `production`（`SystemClock`、`hands`、`init_city`、`form_city`）。理由：它们起线程、绑端口、造城的目录、装生产的手，是 ARCHITECTURE.md §3 说的知道每个具体类型的那一层；worker 搬走之后，它们对本 crate 的依赖是朝内的。`impl RunWorker` 的块一个也不留（D17）。被否决的做法：把 `genesis` 整个留在装配根——它的三个方法是 worker 的用例，而 worker 自己的测试要经它造城（D19）。
-/

/-! D17 `impl RunWorker` 的块全部住本 crate；装配根里混着两种东西的三个文件先拆开再搬

理由：Rust 只允许在定义类型的 crate 里写固有 `impl`，而 `attending`、`chain_watch`、`genesis` 各有一半读 worker 的私有字段。拆法按「谁起线程、谁碰主机」：循环 `attend`、挂 halt 的 `chain_under_audit`、造城的 `form` 与三个造楼方法随 worker 走；`spawn_worker`、审计线程、`init_city`/`form_city` 两个生产入口留下。被否决的做法：在 `sprawling` 里用扩展 trait 给 `RunWorker` 加方法——调用方要先把 trait 引进作用域，而 trait 方法仍然碰不到私有字段，只能再开公开的门。
-/

/-! D18 `GatewayModels` 与 `Residents` 随 worker 搬进本 crate，`Hands` 只装直接碰这台电脑的东西

理由：worker 自己的测试有上百处经生产的 `GatewayModels` 对一个回环地址上的假 provider 说话，经 `Residents` 连一个 conformance 子进程；两者留在 `sprawling`，测试就得在本 crate 再写一份 dialect 头加 `gateway::adapter_for`，那是「一个 `Chosen` 怎样变成适配器」的第二个权威。它们自己不碰主机：出网在 `gateway` 的适配器里，起进程在 `agent_protocols` 的链接里，worker 探端点、读 MCP 健康时本来就经这两个 crate 伸手。被否决的做法：把模型工厂与连接表也放进 `Hands`——测试的手要么复制生产实现，要么换成脚本，后者会改变几百条测试测的东西。
-/

/-! D19 worker 的测试经 `worker::genesis::form` 与 `fixture::hands()` 造城

理由：`init_city` 在 worker 的测试里被调用一百多次，它必须在本 crate 里可达；`form` 需要的时钟与 vault 本来就是交进来的手。`bin::assembly::production::init_city` 只把生产的 `Hands`（`Custodian::probe` 打开的 vault）交给同一个 `form`。被否决的做法：测试继续经 `sprawling` 造城——本 crate 不能依赖 `sprawling`，dev-dependency 成环会链接两份 `accounting`，类型对不上。
-/

/-! D20 宿主的手是一个值 `Hands`，由构造器收下

理由：搬过来以后 `new` 叫不出 `sprawling` 里的适配器，生产的那一份只能从外面来；九样东西总是一起到、一起用，是一个值（AGENTS.md）；参数上限是四个。换一只手有两种写法：结构体更新语法，或者构造之后的 `with_*` 门。被否决的做法：`Host` trait——D10 已否决，理由不变（脚本为换一只手要实现全部）；`fn` 指针组成的结构体没有这个代价。九个参数——超出 4 的上限，而且每个调用点都要把九样东西排一遍。
-/

/-! D21 vault 也放进 `Hands`

理由：生产的 vault 打开的是这台电脑的凭据服务（`Custodian::probe`），脚本给的是内存里的一份，它与其余几只手一样是构造时从外面交进来的；放进去以后三个构造器都不超过四个参数。被否决的做法：把 `vault` 与 `log` 捆成一个值——两者没有共同的意思，捆起来只是为了凑参数个数。
-/

/-! D22 驾驶 lane 的线程从 `accounting::worker::pool` 起

理由：`pool` 与 `relay`、`drive_run`、`RunWorker` 成环，必须一起搬（D11）。`docs/ARCHITECTURE.md` §10「Thread ownership」列出 `Sprawling/accounting/src/worker/pool.rs`；lane 交回结果后可以等补完备树再结束（`Sprawling/app/spec/Supervising.lean` D21）。被否决的做法：经 `Hands` 交一个起线程的 `fn`——它只有一个实现，而且只是把 `std::thread::Builder` 换个名字。
-/

/-! D53 `delegate` 在调用时问的，是准入里由城的文件判定的那一半（`accounting::worker::dispatching::agreeing` 的 `seat_from_files` 与 `start_check`；collab D18）

`agree_to_work` 先问停摆（记账线程的状态），再经 `seat_from_files` 判房间的文件：地址归哪栋楼（保留子树被拒）、楼规读不读得出、房间点名的 harness 认不认得、confidential 楼与点名模型的派活是否拒绝 harness；然后才选模型、造适配器。`start_check(city_root)` 把同一个 `seat_from_files` 包成 `collab::StartCheck`，以派来的活的样子问（`Asked::handed_down`：不点名 session，也不点名模型，与 `hand_over_at_call` 造的 `Assignment` 一致），交给 `open_desks` 造的 `DelegateDesk`。它只读城根下的文件，所以在 lane 的线程上、工具回答之前就判完，不必等记账线程。停摆、已接入的模型与之后的准备在交接时才判，拒绝按 D54 回到父房间。理由：规则只有一处，派活的门与人的门问的是同一个函数；只读文件的那一半不需要记账线程的状态。被否决的做法：像 `GoalBooking` 那样在调用时把整份准入送到记账线程去判：lane 每次 `delegate` 都要在记账线程的队列上排一次，且交接时照样可能被拒（车道池、会话形状、存储），D54 那条路省不掉。重开参数：交接与调用之间的窗口里，已接入的模型或停摆的变化成为常见的拒绝来源。

子房间启动后交回结果和启动前退回拒因，都以委派时已经校验的 `Address` 标明来源。地址里的空格不改变汇合时节点的身份。
-/

/-! ### 父房间的阻塞说明

`accounting::worker::dispatching::handback` 送出子房间的回程之前，将此刻父房间的图和汇合集借给 `collab::Handback::in_workshop`（collab §8）。已停与未启动的回程都带回它挡住的直接后继与负责人，完成的回程照旧。没有图时不凭旧消息猜测依赖。只在落地时说明，不改变图、重派或另外敲门。

已启动的子 run 根据原来的 `Completion` 生成交回信。只把 `Done` 交给城市验证者确认结束。`Limit` 可能来自空回答、达到限制或外部执行器报告的拒绝（`Sprawling/runtime/src/run/harness.rs` 的 `HarnessStop::Refusal`、`Sprawling/runtime/spec/Run.lean` §8-37），`Cancelled` 表示取消。回信与对话都不得凭这两个结局宣称项目检查失败。
-/

/-! D54 交接时开不起来的子 run，写诊断，并以 `Handback::unstarted` 回到父房间（`accounting::worker::waking::handing` 的 `hand_over_at_call`、`accounting::worker::dispatching::handback` 的 `deliver_unstarted`；collab D19）

`dispatch_into_lane` 拒绝时，`hand_over_at_call` 照旧写那一行 `Refuse` 级诊断，然后 `deliver_unstarted` 把子房间的交代（房间、「没有开起来」、拒绝与恢复语）存进内容库，来源记作父 run 与子房间，由它造 `Stopped` 回程，写在父 run 名下：信的 id 是 `handback-<父 run>-<n>`，`n` 是这次请求在父 run 的 `DelegateDesk` 上的序号（从 0 起），同一 run 两次派往同一个房间也得两个 id，重放得同一个 id；写信的是子房间的地址。之后与 `deliver_sent` 同一条路：进房间表、以子房间为说话者为父房间敲门（父 run 还在跑时敲门推迟，父 run 读过就跳过），写 `signal_landed`。投递本身失败也只写诊断，不打断同一批的其余请求。理由：子 run 从没有过 run id，信只能写在叫它的那个 run 名下；序号来自桌子，桌子是这些请求的唯一记录。被否决的做法：以时钟读数或内容摘要作 id：同一毫秒、同一拒绝的两次请求会得同一个 id，第二封被房间的去重丢掉。

同一张图在交回信落地后派出的后继节点由 `hand_down_what_is_ready` 逐项交给 `dispatch_into_lane`。一项被拒，经与首批相同的 `report_unstarted` 记诊断，交回停止说明并按原策略敲门。拒绝和回信失败都不丢掉同批的其余项，不给尚未启动的节点造 run 或完成物，也不重派。只有通过图与派活桌的整批检查后才开始逐项派发。

后继节点没有父 run 派活桌上的位置。`RequestPlace::After` 以触发这次就绪检查的子 run 和这批中的位置命名，信的 id 是 `handback-<父 run>-after-<触发的子 run>-<n>`，位置从零起，含同批正常启动的项。父 run 仍取自交下来的任务，缺席时保留落地错误。前缀与首批的数字位置分开；同一房间、相同的拒绝也各有一封。
-/

/-! ### 已经运行的子房间交回完成依据

`accounting::worker::dispatching::handback` 的 `deliver_handback` 把房间、执行者、结局和子 run id 固定在交回的内容块里。结束为 `Done` 时，按 `Completion::extend_payload` 写下冻结行引用的事件序号和种类，保持原顺序。只交引用，不复制正文或参数。一次模型回答只能说明有回答，项目的验收条件另行核对。`Limit` 与 `Cancelled` 不列引用，不进入汇合。没有开起来的子房间仍走 D54。

同楼的父房间按信里的定位符读取说明。块的来源仍是子 run 和子房间，读取仍过原有的楼规。信、回放和后继调度沿用 collab §8 的 `Finished`、`Stopped` 两种结局。已固定的旧说明按原字节读取，无须补写。
-/

/-! ### 交接读数

`accounting::worker::probing` 在交接前后各问一次。版本 2 按模型写明的题号归位，重复、缺席与空白都留空；没有明确题号时逐行读，空行仍占一题。只认从 1 到题数的编号，越界数字本身不切换到编号读法。题号可用句点、右括号或顿号，含全角形式。句点后紧跟正文时，要有另一处题号印证才按题号读，以免单独的文件名被挪到另一题；句点后紧跟数字的写法保留小数含义。调用前已停下、模型调用失败、返回的消息不可读或不含文本块时，该侧用 `Probe::unavailable`；收到空白文本块时仍有读数，按缺答计。两份答卷与比较写进同一条 `eval_run`，只报告字面异同与缺测（`Sprawling/app/spec/Assembly.lean` §8-39）。不因缺测再发请求。
-/

/-! ### 选区图像与会话提交

`accounting::worker::dispatching::images` 验证 PNG 编码与尺寸并将裁图原始字节写入对应 run 的 CAS。派遣使用实际路由模型的输入能力。Steer 依据 `run_started.image_input` 与指定 run 的房间验证图片，收到该 run 的 `steer_received.idem` 后才回执。run 结束时未被消费的 Steer 带原请求键拒绝。同一键核对第一结果。历史续聊以房间与起始 seq 选择原会话、从其尾部恢复对话，写入 `session_began`，不会打开新段或读当前段的 Handoff。
-/

/-! ### 楼的 ConfigureBuilding

`ConfigureBuilding` 的语义拒绝发生在治理文件写入前（`Sprawling/wire/spec/Answer/Catalog.lean` §8-99）。阈值由 `SecondThreshold` 判，外部 skill pin 先核对，再用 `city::write_building_config` 校验请求需要的 RULES 和楼级 CONFIG 候选。候选失败时原字节保留，且没有 `building_configured`。成功后需要改的 DESKTOP 仍用现有文档写门，全部成功才记 `building_configured`。跨文件出现 I/O 失败时报告错误，之前已原子替换的独立文件可能已经提交。
-/

/-! ### 接口仍写在 sprawling 规格里的模块

下面这些模块的接口与取舍今天写在 `Sprawling/app/Spec.lean` 的这几节里，按标签列出；`architecture.toml` 里它们的行指向本分部，这张表把读者带到那一节。它们搬进本 crate 的规格是 D15 记下的下一步。

| sprawling 的标签 | 模块 |
|---|---|
| §8-4d | `accounting::worker::workbench::desktop` |
| §8-17 | `accounting::worker::folds::tests::vocabulary` |
| §8-31 | `accounting::worker::driving::placing`、`accounting::worker::driving::tests::placing` |
| §8-38 | `accounting::worker::desk` |
| §8-39 | `accounting::worker::lifetime`、`accounting::worker::fixture::rules`、`accounting::worker::fixture`、`accounting::worker::recording`、`accounting::worker::genesis`、`accounting::worker::genesis::tests`、`accounting::worker::genesis::adoption_tests`、`accounting::worker::naming`、`accounting::worker::folds`、`accounting::worker::folds::collaboration`、`accounting::worker::folds::tests`、`accounting::worker::folds::tests::standing`、`accounting::worker::folds::tests::history`、`accounting::worker::building_page_tests`、`accounting::worker::credentials`、`accounting::worker::credentials::signing`、`accounting::worker::credentials::endpoints`、`accounting::listed_facts`、`accounting::worker::credentials::environment`、`accounting::worker::credentials::tests`、`accounting::worker::credentials::tests::signing`、`accounting::worker::mcp`、`accounting::worker::dispatching`、`accounting::worker::dispatching::agreeing`、`accounting::worker::dispatching::running`、`accounting::worker::dispatching::handback`、`accounting::worker::dispatching::tests`、`accounting::worker::waking`、`accounting::worker::waking::tests`、`accounting::worker::workbench`、`accounting::worker::workbench::standing`、`accounting::worker::workbench::desks`、`accounting::worker::workbench::servers`、`accounting::worker::workbench::tests`、`accounting::worker::freezing::frozen_handoff`、`accounting::worker::freezing`、`accounting::worker::freezing::tests`、`accounting::worker::freezing::tests::prefix`、`accounting::worker::freezing::tests::dispatches`、`accounting::worker::freezing::tests::lineage`、`accounting::worker::freezing::tests::ceilings`、`accounting::worker::driving::tests`、`accounting::worker::driving::tests::turns`、`accounting::worker::driving::tests::confidential`、`accounting::worker::driving::tests::ledger`、`accounting::worker::driving::tests::sieving`、`accounting::worker::settling`、`accounting::worker::settling::desks`、`accounting::worker::settling::landing`、`accounting::worker::settling::tests`、`accounting::worker::settling::tests::ending`、`accounting::worker::settling::tests::landing`、`accounting::worker::settling::tests::succession`、`accounting::worker::settling::tests::halting`、`accounting::worker::reviewing`、`accounting::worker::probing`、`accounting::worker::probing::probe`、`accounting::worker::reviewing::tests`、`accounting::worker::reviewing::tests::kept`、`accounting::worker::reviewing::tests::landing`、`accounting::worker::reviewing::tests::refusal`、`accounting::worker::plans`、`accounting::worker::plans::tests`、`accounting::worker::plans::tests::rows`、`accounting::worker::plans::tests::goals`、`accounting::worker::plans::tests::graph`、`accounting::worker::commanding::routing`、`accounting::worker::commanding::governing`、`accounting::worker::commanding::tests`、`accounting::worker::commanding::tests::answering`、`accounting::worker::commanding::tests::clockwork`、`accounting::worker::commanding::tests::entrance` |
| §8-40 | `accounting::worker::driving::tests::rules_account` |
| §8-41 | `accounting::worker::freezing::run_slot`、`accounting::worker::commanding`、`accounting::worker::commanding::door`、`accounting::worker::commanding::entrance` |
| §8-42 | `accounting::worker::booking`、`accounting::worker::registering`、`accounting::worker::relay` |
| §8-43 | `accounting::worker::driving` |
| §8-46 | `accounting::worker::fixture::provider`、`accounting::worker::rooms`、`accounting::worker::rooms::tests`、`accounting::worker::driving::owing`、`accounting::worker::driving::flight`、`accounting::worker::driving::entering`、`accounting::worker::driving::lane`、`accounting::worker::driving::tests::flight`、`accounting::worker::settling::landing::discharging`、`accounting::worker::settling::landing::filing`、`accounting::worker::plans::pursuing`、`accounting::worker::pool` |
| §8-50 | `accounting::worker::credentials::tests::endpoints`、`accounting::worker::workbench::engine` |
| §8-55 | `accounting::worker::commanding::configure` |
| §8-60 | `accounting::worker::commanding::tests::revealing` |
| §8-62 | `accounting::worker::credentials::endpoints::admitting`、`accounting::worker::credentials::probing`、`accounting::worker::credentials::tests::probing`、`accounting::tuning`、`accounting::tuning::tests` |
| §8-64 | `accounting::worker::commanding::machine` |
| §8-71 | `accounting::worker::credentials::endpoints::choosing` |
| §8-79 | `accounting::worker::dispatching::session_shape`、`accounting::worker::dispatching::session_shape::tests` |
| §8-81 | `accounting::worker::credentials::tests::kept` |
| §8-82 | `accounting::worker::folds::session`、`accounting::worker::freezing::inherited`、`accounting::worker::commanding::sessions`、`accounting::worker::commanding::sessions::tests`、`accounting::worker::commanding::sessions::tests::origin` |
| §8-84 | `accounting::worker::driving::tests::instruments` |
| §8-85 | `accounting::worker::freezing::model_note`、`accounting::worker::freezing::tests::model_note` |
| §8-86 | `accounting::worker::dispatching::session` |
| §8-87 | `accounting::worker::dispatching::custody`、`accounting::worker::dispatching::custody::tests` |
| §8-90 | `accounting::worker::chain_halt` |
| §8-91 | `accounting::worker::folds::views_start`、`accounting::worker::folds::views_start::tests` |
| §8-98 | `accounting::worker::health` |
| §8-101 | `accounting::worker::folds::standing_start`、`accounting::worker::folds::standing_start::tests` |
| §8-107 | `accounting::worker::commanding::restoring`、`accounting::worker::commanding::tests::restoring` |
| §8-110 | `accounting::worker::credentials::held`、`accounting::worker::collaborating` |
| §8-111 | `accounting::worker::doorstep`、`accounting::worker::plans::held`、`accounting::worker::plans::tests::holders` |
| §8-112 | `accounting::worker::keeping_warm` |
| §8-113 | `accounting::worker::dispatching::preparing` |
| §8-114 | `accounting::worker::commanding::removing`、`accounting::worker::commanding::removing::tests` |
| §8-116 | `accounting::worker::commanding::shedding`、`accounting::worker::commanding::tests::shedding` |
| §8-121 | `accounting::worker::opening_cost` |
| §8-124 | `accounting::worker::dispatching::harness`、`accounting::worker::dispatching::harness::tests`、`accounting::worker::dispatching::harness::tests::turn`、`accounting::worker::driving::harness`、`accounting::worker::driving::harness::turn` |
| §8-133 | `accounting::worker::dispatching::tests::experiment` |
| §8-145 | `accounting::worker::dispatching::preparing::tests` |
-/

/-!
### 8-37 从 vault 删一把 Key（`accounting::worker::credentials::signing`；`Sprawling/wire/spec/Command/Kind.lean` 的 `ForgetSecret`，gateway D33）

```rust
impl RunWorker {
    pub(in crate::worker) fn forget_secret(&mut self, reference: &str) -> Result<(), AxError>;
}
```

- **先问还有谁在用。** 引用读不成 `secret:realm/name` 就以 `SecretRef::parse` 自己的拒绝作答，它点名哪一段不合文法。然后按下面的次序找第一个还点名它的地方，找到就以 `E_CONFIG_INVALID` 拒，主题说出引用与那个地方（「provider `example`」「the city's [search] supplier `brave`」「[[mcp]] `exa` at `hall`」「[search] supplier `brave` at `hall`」），恢复语叫人先从那里拿掉它：①端点簿里每个端点的 `AttachedEndpoint::references()`；②城那一层的 `[search]`（`city::city_search`，设置页编辑的就是它）；③每一栋楼此刻生效的配置（`city::load_config` 在楼的地址上，即城与楼两层合起来）里的 `[[mcp]]` 的 env／headers 与 `[search]` 各供应方的账号。房间自己那一层不读：一个房间的 `[[mcp]]` 点名一把删掉的 Key，它下一次 run 以 `E_CREDENTIAL_MISSING` 点名这个引用，人从那里知道去哪改。
- **再删。** 交给 `Custodian::forget`，环境变量提供的 Key 在那里被拒（gateway D33）。删成之后对这个引用调 `Connectors::invalidate`，与 `PutSecret` 同一个理由：一条常驻连接在打开时兑付了这把 Key，之后一直带着它。
- **不写账本。** `secret_captured` 记一把 Key 进了 vault，是因为之后的 run 会兑付它；删掉之后没有任何 fold 读「这个引用曾经有值」，端点簿与配置才是谁在用哪个引用的记录，而它们在删之前已经不点名它。被否：新种类 `secret_forgotten`——一个没有读者的种类，只多一张要对齐的表。
- 页面上的发出点是账号编辑器移除账号之后那一行「同时删除 Key」（client D93），排在移除那一帧之后；城按到达次序执行，所以列表被拒时这一帧因 ①被拒。
-/
