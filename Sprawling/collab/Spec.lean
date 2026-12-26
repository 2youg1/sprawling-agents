-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Sprawling.collab.spec.Inbox
import Sprawling.collab.spec.Fanin
import Sprawling.collab.spec.Workshop
import Sprawling.collab.spec.Triage
import Sprawling.collab.spec.Claim
import Sprawling.collab.spec.Delivery

/-! # collab 的规格

`collab` 是「几个居民在同一栋楼里干活而不互相踩」的机械层。本文件是 crate 的规格入口，分部在 `spec/` 下，布局见 ARCHITECTURE.md §11「Specifications in Lean」。能写成定理的性质在分部里证明；本文件的十七节记录其余的要求、理由与决定，决定写作 `D<n>`，别处引作 `collab D<n>`。
-/

/-! ## 1 需求分解

| 模块 | 回答的问题 |
|---|---|
| `inbox`、`steer` | 一条消息怎么从一个居民到另一个，而重复投递不变成重复副作用（`spec/Inbox.lean`；本文件 §8 的 steer 一条） |
| `signal_desk`、`delegate_tool` 的投递语义 | 信与派活在什么时候、经哪扇门到达收信方，发信方被取消时那封信怎样（`spec/Delivery.lean`；D7–D11） |
| `reply_wait` | 一次同步 `send` 停在哪、等什么、何时一定结束（`spec/Delivery.lean`；D9、D15） |
| `workshop`、`fanin` | 一件活拆成多个节点后，谁按什么序跑、结果怎么收回来（`spec/Workshop.lean`、`spec/Fanin.lean`） |
| `pr` | 写代码的人不验自己的代码，由什么强制（`spec/Fanin.lean`） |
| `arbiter` | 两个居民不同意时，升到哪里（§8、D1） |
| `delegate_tool`、`handback` | 派一个代理去一个房间，以及它的结果怎么回到父房间（§8） |
| `signal_tool`、`goal_tool`、`workshop_tool` | 上面的机制怎么变成居民手里真能调的工具（§8） |
| `pr_tool` | 开 PR 与 worktree 为根的 run（§8） |
| `triage` | 一条外来信号该送到哪个 Address（`spec/Triage.lean`） |
| `claim_tool`、`claim_effect` | 认领、结项、拆分 `Roadmap.md` 上的一个节点，以及落地时哪一条效应要核盘上那份（`spec/Claim.lean`；§8、D6） |
| `archive_tool` | 把一条偏好、决定、更正或事实记上书架（§8、§14） |
| `citation` | 一条引文是否仍然指着被钉住的那份原文（§8） |
-/

/-! ## 2 验收标准

分部里的定理是模型对性质的证明：信不丢、不被消费两次、同一房间按 seq 到达、没人在的房间只敲一次门、每次同步等待都会结束、被取消的 run 拿过的信重新投递；重复投递不产生第二件、急件 lane 只装 Steer、pull 不超 bandwidth；验证者不是生产者、验不过没有 Artifact、PR 的验证者不是实现者；只派就绪节点、一个节点不派两次；污染件不自己开工、判不出就交给人；分一行要先握着它、桌子答应的效应落在派活那份计划上全部落下、一行被别人动过则本 run 对它的拆分落不下。每个分部各有一条「拿掉守卫即反例」的定理（咬得动的演示）。

Rust 实现对模型的一致性由测试检查，不由证明：每个模块旁的 `tests.rs` 经生产入口断言它在本文件 §8 或分部里的规则；两条判负线（`Artifact` 无公开构造子、`Pr<Open>` 拿不到验证者的名字）由 `tests/ui/` 的编译失败反例钉住；`tests/pr_flow.rs` 从外面走一遍开 PR、被拒、合并。
-/

/-! ## 3 假设与歧义

一层深（delegate 值上没有 delegate 方法）已在 `kernel::delegation` 定下，本 crate 只把它当作前提，不重议。

**未定：验证节点。** 今天 `Handback::of` 收一个 `done_check_passed: bool` 与验证者的名字，装配层以 `CITY_VERIFIER` 为验证者（`Sprawling/accounting/src/worker/dispatching/handback.rs`）。要定的是：验证是否改由另一地址上一个全新会话跑 `done_check` 后才铸 `Artifact`；验证者是否不得是图中任何实现者、改了代码须第三方再验；JOB 是否钉住被审文档的 Locator。能定下它的证据是一条测试：子 run 以 Done 结束而 `done_check` 失败时不铸 `Artifact`。

**未定：停下的节点对图做什么。** 一个节点以 `Handback::Stopped` 回程时，信投进父房间，join 不收它，所以依赖它的节点永远不就绪、图永远不汇合；装配层只在图删去之后才为父房间敲门（`Sprawling/accounting/src/worker/settling/landing/discharging.rs`），父房间因此不被叫醒，直到别的信到达。`spec/Workshop.lean` 的 `vectorStopped` 记着这条 trace。要定的是：停下的节点是让图关掉（与 D14 的父 run 被取消同一种关法），还是让父房间照样被敲门、由父 run 决定重摆或放弃。能定下它的证据是一次真实的图里停下的节点之后，父 run 读到了什么、它做了什么。
-/

/-! ## 4 现状分析

十九个模块（§1）。**`send` 在调用时生效，取走的信被拿着直到读过它的回答落账（D7、D8 已落进 Rust）。** `SignalDesk` 经它的 `Post` 写 `signal_enqueued`：城里的 `Post` 经 relay 把那一行交给记账线程，记账线程在把这一行展示给各个 fold 时把信投进收信房间（`accounting::worker::waking` 的 `deliver_sent`）：房间空着就进队列，有 run 在读就进那个 run 的 `Mailslot`，它在下一个安全点经 steer 那扇门或 `pull` 读到。安全点取走的信被 desk 拿着（`held`），run 的下一次 `SafePoint::BeforeWave`（此时这一回合的 `model_returned` 已落盘）才为它们各写一行 `signal_consumed`；run 在那之前离开，`take_inbox` 把它们放回队列最前，落地时为本房间敲一次门（`knock_for_returned`）。

敲门也在投递时：记账线程为每个在跑的 run 记着它说话的身份（房间、run policy、`KnockChain`，`accounting::worker::driving::flight` 的 `Speaker`），`deliver_sent` 投完信就为没人在跑的收信房间敲门，同一次展示之后 `answer_knocks` 开出那一跑，所以收信 run 的 `run_started` 在发信 run 的 `run_frozen` 之前。`delegate` 走同一条路：记账线程为每个在跑的 run 记着它的 `DelegateDesk` 与 `WorkshopDesk`（`accounting::worker::waking::handing` 的 `Handing`），展示那个 run 的 relay 行之后经 `DelegateDesk::hand_over` 取走这次调用新增的请求、当场开子 run，所以子 run 的 `run_started` 在父 run 的 `run_frozen` 之前（`accounting::worker::waking::delegating_tests`）。桌子在答应一次请求之前问装配层交来的 `StartCheck`，装配层判为开不起来的房间当场以工具结果拒绝（D18）；调用时判不了的拒绝在交接时到来：子房间开不起来，记账线程照旧写一行 `Refuse` 级诊断，并把一封 `Handback::unstarted` 的回程投进父房间，带着拒绝的码、主体与恢复语（D19）。同步 `send`（D9，`collab::reply_wait`）问出等待之后、停下之前到的回信由等待留着（D15）：发信那一波里后面的安全点把 `Mailslot` 倒进队列时，第一件来自所等房间的信不进队列，停下时它结束等待。D10 的投递时状态由投递处盖在信上（`Signal::delivered`，`SenderState`）：经 relay 投递的信盖 `running`，回程（handback）按子 run 的结局盖 `frozen` 或 `cancelled`；落地文字在 `@<address>` 之后、`pull` 的每一行在 `sender` 里写出它；从账本重建的信不带这个状态，因为账本不记它。失败的子 run 不回程，所以 `failed` 今天无处可盖。一个敲门在房间队列已空时被跳过（`answer_knocks`），因为它要叫醒读的那封信可能已被在场的 run 读过。

workshop 与 `spec/Workshop.lean` 的整段 trace 模型（性质 4–7，D14）在 Rust 里的样子：`lay_out` 那一刻摆出的图，记账线程在展示这次调用的行时经 `WorkshopDesk::take_underway` 收走、登记进 `Collaborating.workshops`，就绪的节点经同一张 `DelegateDesk` 当场派出；节点与父 run 谁先落地都行。父 run 落地时 `GraphAfter::of` 读它的结局：`Cancelled` 或失败关图（从 `workshops` 删去），在飞的节点照跑完、照回程，回程各自为父房间敲门。`take_underway` 只交出一次，交出之后同一个 run 的第二次 `lay_out` 仍被拒。`Underway::hand_next` 全有或全无：中途一个节点被桌子拒绝时，这一次调用不交出任何节点，也不把任何节点记为已派，桌子不留请求，因为模型里「已派」就是「已派出」（`workshop::tests` 的 `a_refused_ask_in_the_middle_of_hand_next_counts_nothing_as_handed`）。

本 crate 消费 kernel 的判定面：`kernel::gate::spawn`（经 `delegate_tool`）、`kernel::goal::detect_conflict`（经 `arbiter`）、`kernel::delegation`、`kernel::PlanTree`（经 `claim_tool`）。生产消费者是 `Sprawling/accounting` 的装配层：`accounting::worker::collaborating` 按房间保存 join、图与目标表，工人把各张桌子借给工具，在一轮活落地时取走效应并写账。
-/

/-! ## 5 权威信源

「多 Agent」的语义（一层深、干预五动词、实现者不自测、为什么赌多 Agent 的六条及其判负条件）；`architecture.toml` 里 collab 那些条目与 ARCHITECTURE.md §9 的七形状；`Sprawling/kernel/Spec.lean` 的 goal、repair、delegation 各节（§8-15、§8-16、§8-17）。
-/

/-! ## 6 命名统一

Signal、Inbox、Steer、Workshop、NodeContract、fan-in、Artifact、arbitration、Triage。概念名一律英文原词；该用什么词见 `docs/glossary.md`，不该用什么词见 `Tools/xtask/lexicon.toml`。模型里的声明名取同样的词：`Collab.Inbox.Signal`、`Collab.Fanin.Artifact`、`Collab.Workshop.handNext`。
-/

/-! ## 7 模块边界

三件邻居的活，及它们各自的主人：

- **物理隔离归 `storage::worktree`**：本 crate 决定谁干什么、谁拿着哪份草稿；一节点一棵树与磁盘上限归 storage。
- **人的干预动词归 `wire`**：`Steer`、`Cancel`、`Halt`、`Release` 从人那侧进城已有入口；本 crate 的 `steer` 只管居民发给居民的那一条通道，两条通道入口不同而落点相同。
- **处置与监护归 `runtime::watchdog`**：停滞依据与纠正到冻结的升级梯在那里，本 crate 不建第二套。

**协作工具为什么住在本 crate**：一件工具是 `kernel::tool` 缝的适配器，而适配器必须能命名它暴露的机制。`architecture.toml` 的 `[topology.crates]` 没有 runtime 到 collab 的边，runtime 恒不得指名 collab，所以 `Signal` 与 `GoalEntry` 的工具面拼不进 `runtime::tools`；放进装配层则把四百行判定塞进最脏的那个文件，且 citysim 测不到。故基础的三件工具在 runtime，协作工具在 collab。

**本 crate 无 I/O**，时间只作为参数进来。
-/

/-! ## 8 接口先行

签名的权威是 Rust 源码；这里记每个模块的形状与它为什么是这个形状。分部已规定的四个模块只记模型之外的要求。

**`collab::inbox`**（形状 2 值类型、形状 7 投影；性质见 `spec/Inbox.lean`）。`Signal::new`、`lane`、`enqueued_payload`、`consumed_payload`、`from_payload`，以及投递处盖的两个戳 `delivered`（`SenderState`，D10）与 `sent_by`（发信 run，D16），读作 `sender` 与 `run`，它们随信进出房间队列，不进账本那一行；`Inbox::new(capacity, bandwidth)`、`deliver`、`give_back`（被离开的 run 交回、没被读过的信，排在一切之前）、`pull`、`take_steer`、`pending`；`Mailslot`：房间队列借出期间城投信的那个口，`drop_in(signal, capacity)` 满则 `Shed`，`take` 按到达次序取空。

- 洪水交给 backpressure：`deliver` 返回 `kernel::Admission`，削峰判定住 `kernel::backpressure`，计数住队列；本模块不自定义第二套限流。
- 本 crate 没有 signal-unknown 码：载荷由本模块自写自读，kind 是穷尽枚举，一个本版本不认的 kind 只能来自更新的二进制写的 Ledger，那已由版本方向门（`E_LOG_VERSION_UNSUPPORTED`）拒在外面；同一个不认的 kind 在写入面也拼不出来（`SignalKind::parse` 拒它，报 `E_INVALID_ARGS`）。
- 两条线上形状各有一个 serde 结构，住 kernel 的 `SignalEnqueued` 与 `SignalConsumed`，写经 `Payload::of`、读经 `Payload::read`；`lane` 写出去给 crate 外的读者，回读时不采信，缺席即照旧推出。
- `Signal::from_payload` 是 `enqueued_payload` 的逆，否则投影重建要长出第二份 Signal 解析器。重建先筛后送：从 Ledger 收齐 `signal_enqueued` 与 `signal_consumed` 两组 id，只把未被消费的按原序 `deliver` 一遍，所以队列不需要「按 id 删除」。
- 读不回来的载荷在 `take_steer` 这条路上丢弃而不报错：调用点是一次 run 的安全点，除了继续，唯一的替代是为别人的一条损坏条目停掉这一跑；同一条载荷在 `pull`（模型自己那扇门）上仍大声报错，事实不会消失。

**`collab::steer`**（形状 2 值类型）。`Steer::from_person`、`text`：`Steer` 只装 User 说的话；`Letter::from_signal`、`from`、`run`、`kind`、`sender`、`text` 与 `LetterKind::{Steer, Reply}`：`Letter` 装居民说的话和城市盖在它上面的戳（D16）。居民的 steer 是 `signal send` 带 `kind: steer` 的一件 Signal，由 `SignalDesk::send` 写出，居民侧只能走 Inbox；正文在载荷的 `text` 键下，`Letter::from_signal` 从那里读。

- 两个入口、一个落点：人的 Steer 只从 control surface 进城，恒不走 Inbox；居民的 Steer 是一件插队首的 Signal。两者都追在下一次工具结果末尾，模型只需要认识一种形状。
- 人与居民是两个类型：`Letter` 的 `from` 是城市投递时盖的发信房间，而不是正文自称的那个，`runtime::conversation` 把它渲染进正文关不上的信封；只有 `Steer` 渲染成 `user:`，一件自称来自人的注入内容拼不出它。入口分立是安全要求，类型把它变成判定。
- Steer 不打断动作：它在安全点被消费（`runtime::turn`）；同一边界上 Cancel 压过 Steer，因为停是不可撤销的那个。
- 中断源先问人、再问本屋 Inbox（`SignalDesk::take_steer`），人压过居民；只读人的命令队列的中断源会让 `Letter::from_signal` 与居民的 steer 永远不发生。
- 属名就是回信地址：模型读到 `<letter from="@market/hana" …>` 时，读到的既是「这句话不是人说的」，也是 `signal` 的 `to` 该填什么。

**`collab::workshop`、`collab::workshop::underway`**（形状 2、形状 1；性质见 `spec/Workshop.lean`）。`NodeContract` 带 id、goal、depends_on、reads、write_domain、owner、done_check、stop 八个字段；`job_text` 落盘即该节点的 JOB.md，契约本身就是任务权威，机制在 prefix 零常驻。goal、owner、done_check、stop 四个字段不许空：空的停止条件是一个不会停的 run。图的权威是 `Roadmap.md`，本模块不另设存储；从路线图行生成契约的那一步没有，因为路线图的表格不携 `depends_on`。

**`collab::workshop_tool`**（形状 4 适配器）。`WorkshopDesk::new(who, joined, handed)`、`lay_out`、`take_underway`、`question`、`judge`、`accept`；`WorkshopTool` 的动词是穷尽枚举 `Op`：`lay_out`、`question`、`judge`。

- workshop 是派生的扇出，不是第二条派生通路：每个节点都过 `DelegateDesk::ask`，一层深与准入两道门是同一段代码，工具的 `Effect` 也是 `Spawn`。
- 节点 id 就是它的房间地址。房间、依赖、已派集合和 `Handback::node()` 都用 `NodeId::for_room` 取经内核校验的完整地址。原样保留内部空白，带空格的房间、含字面 `%20` 的房间和用下划线的房间各自独立。
- 工具的 `lay_out` 至少需要一个节点。`depends_on` 可省略，沿用 `null` 与空数组均无依赖的含义。有依赖时，即使只等一个房间，也用本次图中房间地址组成的数组。空图、字段类型错误、无效地址或找不到对应节点都在派发前拒绝整张图，改正后仍可在本次运行里提交。
- 第一批就绪的节点交给 `DelegateDesk::ask_all`。与单项 `ask` 共用派生门、楼界和开工检查，整批通过后才一次加入本次运行的队列。若预检后房间配置发生变化导致拒绝，不留下部分请求，原队列和已交出的位置不变，仍可重新布局。
- `lay_out` 只派 `Underway::hand_next(done)`，`done` 是这个房间的 join 已收下 Artifact 的节点。回答里 `schedule` 是整张图的序，`handed` 是这次派出的那一组，其余在 `waiting`。
- 下一组就绪集在 handback 到达时派出：摆出的 `Underway` 在调用时由装配层收走（`take_underway`，只交出一次），按房间与 join 并排保存（`Collaborating.workshops`）；一个节点的 handback 汇入父房间的 join 之后，装配层对同一个 `Underway` 调 `hand_next`，新就绪的节点按上一个兄弟节点的派法（同一个父 run、同一个 run policy）派出；全部汇合后这张图删去。父 run 被取消或失败时，它摆出的图关掉，没派的节点就此不派（D14）。再摆同一张图仍然允许，桌子带着这个房间的已派集开张，在飞的节点不会再派一次，新的 `Underway` 取代旧的。图只在内存里：进程重启后由这个房间后来的某个 run 再摆一次，join 已收下的节点被跳过。
- 一个 run 一张图：第二次 `lay_out` 即拒，一个 session 里两张图是「这次在造什么」的两个答案。不认的动词被拒绝，不舍入到无害的那个。两张桌子取锁失败时的拒词只有 `poisoned(which)` 一个家。
- join 属房间而不属 run：子 run 可能比派它的父 run 活得久，回程可能落在父房间的下一个 run 里，所以 `FanIn` 由装配层按房间保存，并与 Inbox 折自同一批 `signal_enqueued` 行。

**`collab::fanin`、`collab::pr`**（形状 2、形状 5 typestate；性质见 `spec/Fanin.lean`）。`pr_opened`、`pr_merged`、`pr_rejected` 的唯一权威是 `pr_tool::request`，它的键里有被审的 `commit`；`pr` 只有 `Open → Verified` 这一段判定。物理 merge 归 `storage::worktree`，只走 fast-forward，trunk 动过即退回重做。

**`collab::arbiter`**（形状 1 判定）。`Level` 有 `Serialize { after }` 与 `Arbitrate { with }` 两臂（D1）；`arbitrate(registered, candidate)`、`conflict_payload`。

- `goal_conflict` 的形状归 kernel：`conflict_payload` 把 `Level` 译成 `kernel::event::record::GoalConflict` 再经 `Payload::of` 写出；本模块只拥有「哪一级」。
- 检测进 kernel，仲裁不进：`kernel::goal::detect_conflict` 只答撞没撞，本模块答谁来仲裁。判序固定（机械在前、读在后），同一对目标恒落同一级，重放才可比。
- 机械可判的只有一种形状：双方都 claim 路径，且常设性一高一低，常设的先走。其余（两个常设、外部资源同名）都要读目标陈述，那是模型的活。

**`collab::delegate_tool`**（形状 4 适配器）。`Delegated { room, task, goal, kind, difficulty }`；`difficulty: Option<kernel::Difficulty>` 是父 Session 给城市选型的唯一新输入，不含 model／effort。`DelegateDesk::new(depth, building)`、`beside`（同一 depth 与 building、未派任何活：图在 run 结束后派的节点过同样两道门）、`ask`（门在这里被叫）、`asked`（`status.children` 的真值，含已交出的）、`hand_over`（装配层在展示调用写下的行时取走上次以来新增的请求）、`take`（图自己的桌子用：清空，没人从它报数）。

- 本模块是 `kernel::gate::spawn` 的生产调用者，一层深不是本模块的判定；拒绝文字是门自己的三段式。判决按 `GateOutcome` 的三臂（`Allow`、`Deny`、`Ask`）穷尽匹配，门多一种答复时编译器当场找到这里；派生门今天不答 `Ask`，若答，这次请求按待决处理，以门给的那个问题拒绝，而不是放行。
- 面向模型的那句话不提人：`disclosure` 说「要么给出房间，要么被拒」，`workshop` 的那一句同样。`difficulty` 的 JSON schema 只收 `easy`／`medium`／`hard`，描述要求按子任务判断难度，不要求父 Session 了解端点、价格或 effort；未知词以 `E_INVALID_ARGS` 拒绝，不近似成另一档。
- `kind` 在 `status.children` 标出这件是单个任务（缺省 `ephemeral`）还是持续工作（`resident`）。两者过同一道派生门，由目的房间的配置和当前 Session 选执行者，并按普通房间保存 Session 历史。模型从 `tool list` 的首句看到执行者归目的房间，`tool detail` 显示标签与历史的含义。无效标签的恢复语列出两个拼写和缺省。
- 深度是被携入的，不是推算的：一个自己推算深度的 run，错一次就是一个孙代理。
- 一次请求不是一个 run：工具答的是在哪个房间开，派活在调用时生效：记账线程展示这次调用写下的行时就为子房间开 run，不等父回合落定（D7）；开的是一个带着 task、goal 与父 run 的派活，而不是敲门，因为敲门开的 run 只读到「有人给你来信」，读不到它要做的事，也不带一层深要的 `parent`；子 run 的 `run_started` 携着那个房间。不新增 EventKind：父的 `tool_called{name:"delegate"}` 与子的 `run_started{addr}` 已经记了两遍。
- 代理不出楼：房间必须 `is_within` 父的楼，否则 `E_CROSS_BUILDING_DENIED`，并告知跨楼的正路是 `signal`。回程归 `handback`。
- 开得起来才答应：`StartCheck::new(judge)` 是装配层交给桌子的判定，`DelegateDesk::new(depth, building, check)` 收下它，`beside` 带着同一个判定。`ask` 依次问派生门、楼界、`StartCheck`，三者任一拒绝，拒绝原样成为工具结果，桌子不留请求（D18）。图的节点经同一个 `ask`，所以 `lay_out` 摆出的节点同样在调用时被判。

**`collab::handback`**（形状 1 判定）。`Handback::Finished(Artifact)` 与 `Stopped { claim, because }`；`of`、`from_completion`、`unstarted`（开不起来的子房间：`Stopped`，`because` 是拒绝的码、主体与恢复语，D19）、`by`、`node`（即子房间的地址）、`signal`、`from_signal`（`signal` 的唯一逆）。

- 父拿得到子的结果，经房间的 Inbox：回程走一件 `thread` 类的 `Signal`，父房间有 run 在读，信在它下一个安全点进它借来的队列，由 `pull` 读到；没有，信留在房间队列里，装配层在这个房间的图删去之后才为它敲门（`Sprawling/accounting/src/worker/settling/landing/discharging.rs` 的 `discharge`）：还有节点在外时每个节点各自回程，图汇合时叫醒一次，父 run 读到的是全部结果，而不是每回一个节点就开一跑。父房间没有图（单个 `delegate`）时，每次回程都敲门。`status.signals_pending` 自动报数。
- 城市做验证者，不是子自己：`Claim::verified` 拒生产者自验，而 `Completion::Done(Evidence)` 是城市观察到的事实。
- 一个拒不是一个错误：`of` 把 `verified` 的 `Err` 收成 `Stopped`，`because` 携拒词原文，因为在这条路上它是一个结果。不新增 EventKind：回程落在 `signal_enqueued` 里。
- `Handback::from_completion` 按子 run 的结局交回。`Done` 沿用 `of` 的验证；完成信只确认运行结束，不代替项目检查。`Limit` 保留限制、空回答和执行器拒绝这几种可能，`Cancelled` 说明运行被取消，二者均以 `Stopped` 交回。回信正文明确交回的房间，信的发送者照旧保留实际执行者。
- `Handback::in_workshop` 交回停下的节点时保留停因，在后面逐行列出直接等它的未派节点的房间和合同上的负责人。按节点号核对依赖，房间取实际派发所用的 `write_domain`。只看当前父房间的图和汇合集。图须已派出该节点，汇合尚未收下它。已派、已汇合的下游以及间接依赖都不列。停因同时到达父房间的信和人的回合读面，两边不各猜一份。信的正文另给出可按楼规读取的内容块位置。开不起来的子房间也循此路。图的状态、敲门和派活时机沿用 `spec/Workshop.lean` 的 `vectorStopped`。
- `from_signal`：不是 handback 的信号答 `None`，是 handback 而读不出的答 `E_WIRE_MISMATCH`，因为两者若都答 `None`，「子停了」与「这一行本 build 读不懂」在父那里就是同一种沉默；记下的验证者是生产者本人的那一行答 `Claim::verified` 自己的拒绝（`E_EVIDENCE_MISSING`），读回与写出过同一扇门。载荷的键住内部标签枚举 `HandbackBody`，写读两端同经它。
- 回信的 `room` 字段兼容旧的无空白节点名。带空白的值须通过 `Address` 校验，完成和未开工两种回信都能原样读回。分支等通用节点仍用 `NodeId::parse` 和原来的反序列化规则，禁止空白。
- 它不叫 `Verified`：本 crate 已有 `pr::Verified`，一个概念一个名字；两个同名项一出现，rustc 的诊断就不再剪短路径，读者从报错里也分不清是哪一个。

**`collab::signal_desk`、`collab::signal_tool`**（形状 4 适配器）。desk 是 run 那一侧，tool 是模型看到的那一面、只路由到 desk。`SignalEffect::{Enqueued, Consumed, WaitStarted, WaitEnded}`，后两臂是同步等待的开始与唯一的结束（D9）；`Post::new(write)` 是调用时写下一行信件账并据此行事的权威（城里是 relay 到记账线程）；`RoomMail { inbox, slot, post }` 三者一起借出；`SignalDesk::new(run, room, who, reach, at, mail)`（`at` 是本 run 的时刻，工具面没有时钟）、`pending`、`take_steer`、`answered`、`take_inbox`、`take_unread`，以及 `collab::reply_wait` 给它加的 `wait_out`、`wait_left`；`SignalTool` 两个 action：`send`（带可选的 `wait`）、`pull`。

**`collab::reply_wait`**（形状 1 判定；性质见 `spec/Delivery.lean` §6、§9）。同步 `send` 的那一半（D9、D15）：`ReplyWait` 记着等谁、哪一次发信问出的、停下时定的 deadline 与停下之前到的那件回信；`SignalDesk::wait_out(now)` 答 `WaitTurn::{Idle, Waiting, Replied(Letter), TimedOut { text }}`，`wait_left` 在 run 离开房间时结束等待并把留着的回信放回队列。一个 run 同时只等一件回信，第二次带 `wait` 的发信以 `E_INVALID_ARGS` 拒绝。

- Inbox 是借出的，不是拷贝的（D3）：整个 run 期间该房间的 Inbox 恰存一份，住在 desk 里，工人与工具共享一个 `Arc<Mutex<..>>`；驱动返回后无论成败都归还。
- `send` 在调用时生效（D7）：先写 `signal_enqueued`，再 `deliver` 到收件房间，因为投影只因一条已追加的事件而改变；收件房间有 run 在跑就在它下一个安全点收到，没有就敲门。发信 run 接着做自己的事，除非它要了同步（D9）。现状见 §4。
- 取走不等于消费（D8）：安全点取走的信先被那个 run 拿着，读过它的模型回答落账时才记 `Consumed`；run 在那之前离开，信回到队列并敲门。
- 发件范围由 `reach` 定界：`reach` 是发件人所属楼的地址，由装配层经 `city::Building::of` 算好传入，「一个地址归哪栋楼管」的权威在 city。越楼发件恒拒，报 `E_CROSS_BUILDING_DENIED`。`ToolMeta.effect` 是静态的（`Write { domain: room }`），逐件目标判定在工具内。
- id 不采时钟、不取随机：`{run}-s{n}`，`n` 是 desk 自己的计数器，重放同一段历史得到同一批 id，去重才有意义。
- `take_steer` 取走一件，在读过它的那次模型回答落账时记 `Consumed`（D8）；读不成插队信的那件当场记，因为没有模型会读它，再投一次只会在下一个安全点再拒一次。空队列与读不懂的信不合成一件事：前者 `Ok(None)`，后者 `Err`；安全点怎么处理这个拒绝由 `accounting::worker::driving::lane` 决定（`Sprawling/app/Spec.lean` §8-73）。
- `pull` 的结果带 `remaining`：`status.signals_pending` 是派活那一刻的事实，一个数字比一套让 status 活起来的机制便宜得多。投递失败不静默：`Admission::Shed` 入账的是事实而非成功。

**`collab::goal_tool`**（形状 4 适配器）。`GoalDesk::new(run, owner, booking)`；`GoalBooking` 是调用时判定目标登记的那个权威，城里是记账线程（`Sprawling/app/Spec.lean` §8-42-8）；`conflict_refusal(entry, level)` 拼出 `E_GOAL_CONFLICT`，第三段是那一级的可执行说法；`GoalTool::new(room, desk)`。

- 三层各守其职：`detect_conflict` 答撞没撞，`arbitrate` 答谁来仲裁，本模块只把条目拼好交给 `GoalBooking`，恒不自己判冲突、恒不自己定级。
- 登记在调用时由 `GoalBooking` 判定，桌子不留副本：并排派出的两轮活读同一份目标表，只凭副本两轮都会登记同一片地。权威按队列次序对全城的目标表 `arbitrate`，先写账（`goal_registered` 或 `goal_conflict`）再回答；它的 `Err` 原样交给模型，桌子不排任何效应。
- 撞了就不登记，拒词只在本模块拼一次；一个只说「不行」的拒绝会让模型换个说法再试。同一 run 内的第二次登记看得见第一次。不写第三种 `arbitration_verdict`：`conflict_payload` 已携着那一级，该事件留给真正跑过一场仲裁的 run。

**`collab::pr_tool`**（形状 4 适配器）。`OpenRequest { node, project, implementer, branch, commit }` 与它的 `payload`、`from_payload`、`merged_payload`、`rejected_payload`；`MergedRequest` 是 `pr_merged` 的键（`project` 定位实现方的私有仓库，`reviewed_commit` 被审的、`commit` 落地的、`verified_by`、flatten 的 `CommitAttribution`）；`RejectedRequest` 是 `pr_rejected` 的键（flatten 的 `request`、`by`、`why`）；`PrEffect::{Opened, Merged, Rejected}`；`PrDesk::new(who, room, branch, node, open)`；三个 action：`open`、`list`、`check`。

- 同一次运行只能通过 `pr open` 提交一次本项目的工作。其他项目的同名分支不阻止本项目提交。
- `pr list` 的每条请求返回 `project` 与 `commit`。记账线程用 `PrDesk::bind_reader` 按楼的读取边界限定列表与评审。运行开始时的可读请求里有重名分支的，`pr check` 必须带上列表中的 `project`，且只能由目标项目内的另一居民评审，即使其中一条已经提交评审。无重名时可只用 `branch`，仍可跨项目评审。指定了项目就只核对该项目。评审回执也写明项目。分支更新后，同名分支上的检查须指向新提交。选择 `tested` 的检查者把该值作为 `exec.check` 声明所测的对象。

- `pr check` 一次调用提交评审，检查者不用再发合并命令。通过验证后排入合并处理，答复写 `status = pending_admission`、`verified_by` 与 `reviewed_commit`。拒绝时写 `status = rejected`、`why` 与 `reviewed_commit`。两种答复都保留布尔字段 `merged = false`，因为调用当时尚未合并。同一请求交过评审就从本次 run 的待审列表移走，不能再投第二次。
- 收到 `pr open` 的等待答复后，后续驱动错误或取消仍会尝试保存这份提议。评审另行结算。模型驱动以 `Done` 或 `Limit` 冻结后才按已经提交的表决判准入和落地。空答和截断不产生评审。驱动出错或以 `Cancelled` 冻结时舍弃本次暂存的评审，已有候选仍待审。只有 `pr_merged` 确认合并，`pr_rejected` 给出拒因，分支更新时新的 `pr_opened` 指向下一次要看的提交。
- typestate 是走过的：`check` 内部真的造 `Claim`、`verified(true, self.who)`、`Pr::open(..).verified(&artifact)`，实现者不自测被检查两次：工具先拒（`E_GATE_DENIED`），类型再拒。
- `MergedRequest::closes` 在 Standing 与 Playback 两处按项目、分支和被审提交匹配合并。旧记录缺少 `reviewed_commit` 时按项目和分支匹配。同一项目与分支的新 `pr_opened` 替换待审提交。并发评审只对仍在等待的那个提交生效。被判的是一个 commit 而不是一条分支：`OpenRequest.commit` 记下开请求那一刻分支站在哪里，Artifact 的 digest 由它派生，看过一个 commit 的人没有为后一个背书。`pr_merged` 同时携被审的与落地的两个 commit，一个键装两个事实，Ledger 的链就断在 merge 这一步；`merged_payload` 是这一行唯一的成形处。
- 三条记录的形状留在 collab，因为它们的键里有 `NodeId`。没有树的 run 说得出自己没有：`open` 报 `E_TOOL_UNAVAILABLE` 并指向要审查的楼。谁得到树由楼说了算（`RULES.toml` 的 `review = true`，见 `Sprawling/city/Spec.lean` §8-2；D4）。

**`collab::triage`**（形状 1 判定；性质见 `spec/Triage.lean`）。`Reflex::{Discard, Notify, Light, Full}`、`Arrival`、`Rule`、`Landing { addr, reflex, because }`。`Triage::new(rules, fallback)` 在构造点拒空匹配串。`decide_with_rule` 的 `Routed<'_>` 携带这次命中的规则，`decide` 只取落点（D22）。

**`collab::claim_tool`、`collab::claim_effect`**（形状 4 适配器、形状 2 值类型）。`ClaimEffect::{Claimed, PutDown { exit: PlanExit }, Split { children }, Added { id, child }}` 与它的 `id`、`kind`（`Added` 为 `None`）、`line`（种类与载荷一起，载荷形状是 `kernel::event::record::RoadmapMoved`）、`apply`；`ClaimDesk::new(who, room, roadmap, booking)`、`take_effects`、`roadmap`（仅当本次 drive 改过）、`holding`、`abandon`；`Booking` 是调用时判定认领的权威（城里是记账线程）；`Pinner` 是 `finish` 把一个路径钉成 Locator 的那一扇门（D20），由 `ClaimTool::pinning` 交进来；`still_true(text, effect)`。七个动作：`list`、`claim`、`finish`、`block`、`release`、`split`、`add`。

- `Roadmap.md` 是唯一权威，不另立认领登记表：文件被人读、被 `PlanTree::progress` 数、被这个工具改，一处事实，三个读者。
- 七个动作长在同一条 catalog 行上：模型每一轮读的行数是成本，一行背后的动词数不是（§14 的字节上限）。
- 状态迁移由 `kernel::PlanTree` 从计划自身判：`claim` 只从就绪集里取（叶子、无人认领、依赖全绿），`finish`、`block`、`release`、`split` 只作用于本次 drive 认领的那个节点（D6）；拒词报出此刻的状态并指向一个真能拿的节点。
- 认领在调用时由 `Booking` 判定，桌子的副本先答：先让 `PlanTree::claim` 在副本上判，再问 `Booking`；`Booking` 拒绝时桌子不持有节点、不排效应、不改文本。`Booking` 记的是哪轮在飞的活持有哪个节点，只活到那轮活落地为止，所以它不是第二份登记表；它拿到整条 `ClaimEffect::Claimed`，因为那一行的种类与载荷只由 `ClaimEffect::kind` 与 `line` 定义。
- 一次 drive 只持有一个节点。计划门禁就是那个 `Held` 值：它由 `PlanTree::claim` 铸出，只能花在 `finish` 或 `stop` 上，没有第三个出口；一个只是结束了的 run 由 `abandon` 把它花在 `FrozeWithoutEvidence` 上，「认领了却没交代」在冻结之后不可达。
- `split` 只分本次 drive 握着的那一行，没握着就拒绝，拒词说这个 run 握着什么、恢复语叫它先认领那一行，桌子不排效应、不改副本（D6；`spec/Claim.lean` 的 `split_needs_hold`）。分完之后不再持有那根枝；写盘前把新文本重新解析并 `PlanTree::build` 一次，拆不出合法树就一个字节都不写。拆分结果带 `unfinished`：该节点下尚未 Done 的子节点数，由拆完的树数出。
- `add` 只在根下加顶层行，只有 `hall/mayor` 能调（D12）；它带 `parts`，每一份成为一个顶层行，编号接在最后一个顶层行之后；写进副本之前同 `split` 一样重新解析并 `PlanTree::build`，建不出合法树就一个字节都不写。回答带 `nodes`：新行的编号。
- `split` 与 `add` 的 `parts` 仍接收字符串（权重为一、无依赖）及原有对象；对象可带 `needs`，即已有行编号的数组。无效编号、缺失目标或重复目标拒绝整次调用。拆分时，已有节点不能经未完成的子树或继承的依赖反过来等待被拆分枝；这个检查在效应重放时同样生效，避免把枝卡在它自己的后继上。就绪集仍由 `PlanTree::ready` 决定。
- `list` 保留 `ready`、`in_progress`、`blocked`、`nodes_total`，另给 `done`（行及其可用的证据定位符）和 `pending`（相对派活时读到的计划，新出现或变化的行编号）；比较的是行而不是效应涉及的编号，因此拆出的子行各自可见，已完成的行也可以尚待写回。
- `block` 与 `release` 必须带一句原因，原因随记录走（`roadmap_blocked` 的载荷），不随表格走。哪一种记录由出口决定（`ClaimEffect::kind`）：绿是 `roadmap_finished`，红是 `roadmap_blocked`，交回是 `roadmap_released`，拆是 `roadmap_split`。效应穷尽，新增一个变体应当是写入处的编译错误。
- 效应怎么改文本只有 `ClaimEffect::apply` 一个定义：桌子在调用时用它改副本，工人落地时用它把同一组效应重放到盘上；`Split` 因此带着子节点的 weight 与 needs；Ledger 上原有 `roadmap_split` 的载荷只记录子节点的文字，依赖仍由计划表持有。`PutDown` 携 `PlanExit` 而不是一个动词，把出口的两条臂抄进第二个枚举，就是对「一个节点可以怎么离开」的第二份意见。`still_true` 问的是记录答不了的那个问题：盘上的文档现在是否仍然容得下这条效应。只有认领会答「不」——它要那一行仍是 `Not started`；放下与拆分只作用于本 run 握着的那一行，它们的新鲜由握持之前的那条认领担保（D6），`still_true` 不为它们另判一个期待状态。
- 并发口径：工人写盘前重读文件，把效应按次序重放上去，每条在前面几条留下的文本上问 `still_true`（`spec/Claim.lean` 的 `land`；`Sprawling/accounting/Spec.lean` §8-27）：本 run 拆出又认领的子行因此在那里；一条认领的行若已不是 `Not started` 则整组丢弃并留一条诊断，而不是覆盖；都对得上时只有本轮碰过的行改变。桌子答应的效应落在派活那份计划上全部落下（`admitted_lands`），工具答成功而落地一字不写只在别的写者动过那一行时发生，并且有那条诊断。

**`collab::archive_tool`**（形状 4 适配器）。`ARCHIVE_KINDS` 是封闭的四类（§14）。回忆是读，不是记：索引由 worker 在派活时从书架算出后交给桌子，盘上的文件才是真的。`record` 在调用时经装配层交来的 `Filer` 先写 `asset_archived`、再把条目落进这轮活写的树（kernel D24；审查楼的树在 lane 摆工作台时才放好，晚于开桌，故装配层在调用时读那棵树，而不是开桌时记下城根），`Filer` 答回落下的那一条，桌子把它并进自己读的那份书架，于是同一个 run 的 `recall` 读得到它；`searched` 是这次比对过的条目数。`Filer` 拒绝时它的拒词原样到模型，书架不多一条。落盘与记账归装配层，桌子只判定什么值得记。

**`collab::citation`**（形状 1 判定）。`Citation::new(quote, at: Locator)`、`quote`、`at`、`against(pinned, bytes) -> Reading`（纯函数）；`Reading::{Holds, OtherVersion, OutOfRange, Differs { found }}`。

- 最小写法是「引文加 `cas:` 或 `file:` Locator 区间」，不另立引用语法：Locator 是城市唯一的检索文法（glossary *Locator*），区间沿用 `L<from>-<to>`（1 起、闭）与 `B<from>-<to>`（0 起、闭）；不带区间表示引文可出现在整份版本中的任意位置。
- 比对前两侧都把连续空白压成一个空格并去掉首尾空白；再多一步（大小写、标点）就会让一条改了意思的引文被判为相符。
- 版本不同先于文字比对：引文指向另一个 hash，文字碰巧相同也不算核对过；改稿后旧的审查要失效，靠的就是这一步。
- 验证 run 逐条调用 `against`，非 `Holds` 的每一条都进它的报告；它是 `Reading` 而不是 `Result`，因为对不上是验证的结果，与 `Handback::Stopped` 同理。验证节点怎么跑仍未定，见 §3。
-/

/-! ## 9 工作流程

装配层为一轮活造桌子（`SignalDesk`、`GoalDesk`、`PrDesk`、`ClaimDesk`、`DelegateDesk`、`WorkshopDesk`、`ArchiveDesk`），把 `Arc<Mutex<..>>` 句柄交给对应工具注册进 bench；模型调工具，桌子判定并排效应（登记与认领在调用时问记账线程的 `GoalBooking` 与 `Booking`，归档在调用时经 `Filer` 落账落盘）；这轮活落地时工人取走效应，先写账再改投影；派出的代理在调用时开 run（D7），结束时经 `Handback::signal` 回到父房间的 Inbox，并汇入那个房间的 `FanIn` 与 `Underway`。
-/

/-! ## 10 实现逻辑

每个模块的实现规则写在 §8 与分部里。四个设计选择各有被否决的备选：

D3 工具怎么拿到活的跨 run 状态：把 Inbox 本体借给工具。被否决的是开一个 `peek` 让工具拿快照：它要在 `storage::EventQueue` 与 `collab::Inbox` 两处各长一个读面，还造出两份同时存在的队列，「谁才是顺序的权威」多了一个答案。借出方案零新接口，与装配层已有的 `interrupts` 借还同形；代价是借出期间工人手上没有该房间的队列，所以归还必须在成败两条路上都发生，一条断言盯着这件事。

D4 谁来定一个 run 写在哪：楼的规则说了算（`RULES.toml` 的 `review`）。被否决的是每个 dispatch 都领一棵树：它让每一次普通派活都付一次全量检出，并把「派一个居民改一行字」变成「还得再派一个来看一眼」。楼级开关把选择交回给人，并与 `confidential` 同形同位：一个已有的权威多一行。

D5 三件工具还是一件多臂工具：每个机制一件。被否决的是一件 `collab` 工具带 action 枚举：它省两份 schema 的常驻字节（工具表在缓存前缀里，这是真成本），但把三件变更理由不同的东西绑成一个接口，disclosure 只能写成一句拉长的话；模型按名字选工具，一个叫 `collab` 的工具不告诉它任何事。多出的常驻字节是两份空 schema 的量级。

D6 分一行计划要不要握着它：要，由桌子在调用时判，落地不再判。`ClaimDesk::split` 只分本次 drive 握着的那一行，没握着就以 `E_INVALID_ARGS` 拒绝，三段式的主体说这个 run 握着什么，恢复语叫它先认领那一行（`spec/Claim.lean` 的 `split_needs_hold`）；`still_true` 只问认领，不为拆分另判一个期待状态。理由有三条。其一，拆分于是走过认领，而认领在调用时由 `Booking` 对全城判、落地时对盘上那份判，所以从同一份计划派出的两个 run 不会把同一行各分一次（`split_of_moved_row_is_stale`）；不经认领的两次拆分都会落下，`kernel::spine::insert_children` 在已有子行之后接着编号，第二组子行不报错地长出来（`withoutHold_splits_twice`）。其二，拒绝在模型调用的那一刻到达，模型当场拿到下一步，而不是被告知分好了、落地时才被丢掉（`Tools/adversary/Spec.lean` §4 第八个发现）。其三，`split` 本来就是一个干着活的 run 发现活更多时说的话（`collab::claim_tool` 的模块注释），握着那一行是它的前提。被否决的是让落地按桌子看到的状态判、允许分一行没人认领的计划：那样的拆分绕过 `Booking`，并发的两次拆分都按 `Not started` 落下；要挡住它就得给拆分另立一种预订，那是「谁在动这一行」的第二个权威。代价是一个只想分计划的 run 多付一次 `claim` 调用。重开参数：出现只分计划、不干那一行活的角色（例如市长把一件事分给几栋楼，G4），而 `Booking` 能为一次拆分预订那一行时，改由预订判，桌子不再要求握着。

D7 信与派活在发出时生效（ruling）。`signal send` 与 `delegate` 在调用时写账（`signal_enqueued`，派活另有父的 `tool_called`），收信房间或子房间有 run 在跑，信在它下一个安全点（`runtime::turn` 的同一个 `consume_boundary`，`Sprawling/runtime/spec/Turn.lean`）进它借来的队列：`steer` 类的信经 steer 那扇门落进下一次请求，其余由 `pull` 读到；没有 run 在跑，装配层当场敲门开 run；发信方接着做自己的事。这是人的 ruling：原本的设计意图就是「发一个 steer 出去」。被否决的是落定后投递：信留在发信方的桌上，发信 run 冻结之后才落账、投递、敲门。它把一段多步的对话变成一串串行的 run，每一步都要等上一个 run 整个跑完；它也让派出的子 run 在父冻结之后才开，父因此看不到自己派出的活在跑。模型证明的是：信不丢（`Collab.Delivery.no_loss`、`sent_grows`）、不被消费两次（`consumed_once`）、一个房间按 seq 取（`take_is_oldest`，同一发信方的信因此按发出次序到达），重放读账本按 seq 得同一次序（`seq_is_send_order`）。workshop 摆出的图同理在调用时登记给父房间，节点与父 run 谁先落地都行（`spec/Workshop.lean` 性质 4–7，父 run 被取消或失败时怎样见 D14）。投递只读注入的时钟与账本次序，与平台无关：Windows、macOS、Linux 上同一段 trace 得同一结果。重开参数：出现一种信，它在发信方的工作落定之前到达会让收信方读到不成立的事实（例如引用一个还没写盘的文件）；那种信另立一个「落定后投递」的 kind，而不是改回全体。

D8 取走不等于消费：读过它的那次模型回答落账，才是消费（F8）。安全点取走的信由取走它的 run 拿着；那个 run 下一次模型回答落账（`model_returned`）时，它拿着的每一件各写一行 `signal_consumed`；run 在那之前离开房间（Done、失败、取消一样），它拿着的信回到房间队列，并为房间敲一次门（`Collab.Delivery.leave_requeues`）。已消费的不再回来（`consumed_stays`）。被否决的有两种。其一是「取走即消费」：被取消的 run 取走的信既不在队列里，也没有模型读过它，信就丢了（`withoutRequeue_loses`）。其二是「run 以 Done 结束才算消费」：一个模型已经读过、已经照着做了一半的信，在 run 被取消后会再投一次，副作用发生两次。以模型回答落账为界，被读过的信留在 transcript 里，下一个 run 从 handoff 读到它；没被读过的信重新投递。

D9 `send` 的同步开关。`send` 带一个开关，异步是默认：发完即返回。同步时发信 run 停在安全点，不调模型、不花 token，直到收信房间回一封信给它，或注入的时钟走到 deadline；deadline 是此刻加 `patience`。回信就是收信房间发给等待者房间的任何一封信；超时与回信都让 run 继续，超时的结果告诉模型没有回信。run 离开房间时它的等待一并结束。模型证明每个等待的 deadline 至多在此刻之后 `patience`（`wait_bounded`），时钟再走 `patience + 1` 拍后没有等待剩下（`waits_end`），所以两个互相同步等待的 run 由超时解开，不需要死锁检测。`patience` 的默认值是 240 秒，短于 provider 提示缓存的有效期：Anthropic 的 prompt caching 默认缓存 5 分钟、每次命中刷新，OpenAI 的自动缓存在不活动 5 到 10 分钟后清除；等待短于这个时长，回信到达后的下一次模型调用仍然命中缓存。它是 `collab::signal_tool` 的具名常量 `PATIENCE_MS`；城的配置里还没有替换它的那个值，要加时只在读配置处替换这一个常量（推断选择，待人确认）。停在哪个安全点：`BeforeAssemble`，下一次请求拼装之前（`accounting::worker::driving::lane`）。`BeforeWave` 在下一回合的模型调用之后，停在那里的 run 已经花了一次调用；停在拼装之前，等待的结局进入它接着发出的那次请求：回信是一封 `kind` 为 `reply` 的 `Letter`，超时是城市自己的话（D16），回信本身被拿着，到读过它的回答落账才消费（D8）。回信经 run 的 `Mailslot` 到达，与 steer 同一扇门，等待不读第二个队列；等待期间只问人与范围是否叫停，不取桌上的 steer，因为取 steer 会把 `Mailslot` 倒进队列。叫停时等待以 `left` 结束，写在停下的那一刻；进程死掉时没有结束行，读账本的一方把没配对的 `signal_wait_started` 读成 run 已离开。deadline 是停下时注入时钟的读数加 `PATIENCE_MS`，次序取自账本 seq，Windows、macOS、Linux 上同一段 trace 得同一结果。被否决的是没有上限的同步等待：两个互等的 run 永远停住，且一次长于缓存有效期的等待让下一次调用付整份前缀。

D12 空计划的第一行由谁写：这栋楼的 Mayor，经 `plan add`（kernel `spec/Share.lean` D25）。根的份额是整份计划，从来没有交给任何一方，所以六个动作都相对已有节点、空的 `Roadmap.md` 写不进第一行。`ClaimDesk::add` 只对 `hall/mayor` 开，在根下接着最后一个顶层行编号；`add` 复用 `split` 的 `parts`，`plan` 条目因此只多 33 B（`catalog_tests` 钉在 581 B）。加出的行是 `ClaimEffect::Added`，不写 `roadmap_*` 行，随计划文件写盘；`still_true` 对它答真，编号若在落地时已被别的写者占了，`apply` 拒绝，那次落地报错而不是改号，因为本 run 之后的 `claim` 用的是这个编号。被否决的有两种：其一，`add` 点名节点在它下面加子行——那就是 `split`，握持由 D6 判，第二个入口是第二个权威；其二，根归派活的 JOB——空计划里还没有可派的活。重开参数：除 hall 以外的楼也有了 Mayor 席位，或 User 改定根的持有者；只改 `ClaimDesk::add` 里那一条授权。

D10 发信方之后被取消或失败：信已经是历史，不撤回。收信方看到的信带着发信 run 在投递那一刻的状态（`SenderState` 的 `running`、`frozen`、`cancelled`；失败的子 run 不回程，所以「失败」今天没有一封信可盖，见 §4），由投递处从账本读出，写进落地文字 `@<address>` 之后；收信方据此决定还要不要照做。被否决的是取消时撤回已发的信：账本只追加，撤回要写第二条事实去否定第一条，而收信方可能已经照着做了，撤回只能让两边对「发生了什么」各持一份。

D11 一个房间同一时刻只有一个 run 读它的队列，连锁敲门由此有界。对账的结论：「一个房间同一时刻只有一个 run」在今天的代码里不成立：人的派活与 pursuit 可以在一个有人的房间再开一个 run，那个 run 拿到一份空的备用队列（`accounting::worker::rooms::RoomQueues::lend` 的 `QueueTenure::ASpare`）。成立的是更窄的那条：房间的队列同一时刻只借给一个 run，敲门在房间有人时推迟、等那个 run 离开再敲（`accounting::worker::waking` 的 `answer_knocks`），一个房间至多挂一次敲门（`accounting::worker::doorstep::Doorstep::queue`）。模型证明的正是这条（`knock_once`：敲门在 `knocks` 里不重复，有 run 在跑的房间不挂敲门）。A→B→C→A 的连锁因此不会在一个房间里叠出第二个 run：信落进那个房间的队列，由正在读它的 run 在安全点收到；连锁的长度另由 `CONVERSATION_HOPS_MAX` 封顶（`Sprawling/app/Spec.lean` §8-46-12）。被否决的是把规则加强成「一个房间一个 run」：它会拒掉人对一个忙房间的直接派活，而那是人有权要的东西。

D14 父 run 被取消或失败时，它的图关掉：不再派新节点，已派出的节点照跑完、照回程（推断选择，待人确认）。D7 之后节点在调用时就在跑，所以要定的不再是「派不派第一批」，而是父 run 以 `Cancelled` 或失败落地之后，后来就绪的节点还派不派。选关图有两条理由。其一，取消说的是人不要这一回合接着做下去，所以被取消的回合摆出的图在它落地时关掉（`Sprawling/accounting/src/worker/waking/handing.rs` 的 `GraphAfter::of`）；照派后继，就是在人喊停之后替那一回合开新活。其二，失败的回合没有落下它读过 handback 之后会说的话，图的后半段建在一个没写完的回合上；与取消同一种关法，「父 run 没有以 Done 或 Limit 落地就不再派」是一条规则而不是两条。已派出的节点不撤回，理由同 D10：它们已经是历史，各自有自己的 `Cancel`；它们的 handback 照样投进父房间，带着子 run 的结局。被否决的有两种。其一是不论父 run 怎样落地都派到图汇合：它让一次取消只停下父 run 自己，图照样把城里的活一节一节开下去。其二是取消父 run 时连带取消在飞的节点：那是一次撤回，一个子 run 已经写下的东西不会因此消失，且它把「停一件」变成「停一棵树」，后者已有 `Halt`。关法在模型里是 `spec/Workshop.lean` 的 `holds` 一处，在 Rust 里是 `GraphAfter::of` 一处：要改成照派，两处一起只改对 `cancelled` 或 `failed` 的答。模型只读动作次序，次序取自账本 seq 与注入的时钟，Windows、macOS、Linux 上同一段 trace 得同一结果。重开参数：人要一次取消也停下整张图里在飞的节点，或者失败的父 run 大多死在摆完图之后的一次 provider 瞬时错误上、而后半段图仍然成立。

D15 等待问出之后、停下之前到的回信，由等待留着。`send` 带 `wait` 返回时等待只是问出了，run 要到下一个 `BeforeAssemble` 才停下；同一波里更晚的安全点（`BeforeToolCall`、`BeforeSpawn`）照样经 `SignalDesk::collect` 把 `Mailslot` 倒进借来的队列，回信若在这段窗口里到，就落进队列、等待看不见它，run 白等到 deadline。所以问出等待之后，`collect` 把第一件来自所等房间、发给本房间的信留在 `ReplyWait` 里，别的信照常进队列；停下时（`wait_out`）留着的那件先于 `Mailslot` 被看，结束等待，被 run 拿着，按 D8 在读过它的回答落账时消费；run 在停下之前离开，`take_inbox` 与 `wait_left` 把它放回队列。模型是 `spec/Delivery.lean` §9：每一件到达的信恰在留着的与队列合起来的那一列里出现一次（`arrive_perm`：不丢，也不会既被等待拿着又被 `pull` 取走而消费两次），留下的恰是到达次序里第一件来自所等房间的（`kept_is_first_reply`）。在 `send` 之前就已在队列里的信不算回信：它不是对这一次发信的回答。被否决的有两种。其一是 Inbox 按发信方取：`storage::EventQueue` 只从队首取，按发信方取要把队列倒出再放回，而放回会被 `seen` 当作重复丢掉；其二是问出等待之后整段窗口不倒 `Mailslot`：别的房间的 steer 会一并被推迟到等待结束。次序取自账本 seq，Windows、macOS、Linux 上同一段 trace 得同一结果。重开参数：一个 run 可以同时等两个房间时（wire D34），`ReplyWait` 为每个等待各留一件。

D16 居民说的每一句进到窗口里，都装在同一个信封里：`<letter from="@<room>" run="<run>" kind="steer|reply" sender="<state>"><body></letter>`，正文与属性值里的 `<`、`>`、`&` 转义成 `&lt;`、`&gt;`、`&amp;`；User 的 steer 是 `user: <text>`，是唯一以 `user:` 开头的一块；城市自己的话（策略变更、同步等待超时）是 `city: <text>`（`runtime::conversation::Speaker::City`），不再借所等房间的名义。说话的是谁由类型带着：`collab::Letter`（`Letter::from_signal` 与同步等待的回信 `WaitTurn::Replied` 都给出它，回信的 `kind` 是 `reply`）由装配层映射成 `runtime::conversation::Speaker::Resident`，`runtime::conversation::Speaker::Person` 只在 `accounting::worker::desk` 构造；渲染只有一处，`runtime::conversation`，因为 fork 从账本重放 steer 时也要渲染，而 collab 不依赖 runtime。信里的 `run` 是写下 `signal_enqueued` 的那个 run，投递处（`accounting::worker::waking` 的 `deliver_sent`）把它盖在 `Signal` 上（`Signal::sent_by`），不从信的 id 里解析；它与 D10 的投递时状态一起随信进出房间队列（`collab::inbox::signal` 的队列外壳），因为账本那一行不带它们；从账本重建的信没有这个 run，信封就不写 `run`。账本上 `steer_received.source` 记 `user`、`city` 或 `@<room> run=… kind=… sender=…`，`runtime::conversation::Speaker::from_recorded` 读回；这一键之前写下的行只有 `@<room>`，读回成没有 run 与 sender 的 steer 信，所以旧账本照样能 fork，只是分支里那一句换上了信封。模型与证明是 `Sprawling/runtime/spec/Conversation.lean` §8-47-2。只有文字与类型，Windows、macOS、Linux 上一样。被否决的有两种。其一是每个居民一个 role：provider 只认 user 与 assistant 两种轮流的 role，没有第三种可以放别人的话，另开 user 消息又违背 §8-47 的入口不变量。其二是 JSON 块：正文进 JSON 字符串要转义引号与换行，模型读到的是一串转义字符而不是那封信，而且一个 JSON 块仍然和 `user:` 同在一条 user 消息里，它挡不住正文里换行后的 `user:` 被读成 User 的话，只是换了一层要逃出的引号。重开参数：provider 有了标明第三方说话人的 role。

D17 `signal` 登记 `RenderIntent::Signal`，`delegate` 登记 `RenderIntent::Delegate`（kernel `spec/Tool.lean` D37）。两件工具原先登记 `Generic`，页面只能按 `effect` 读成「写入 send」与「派生 <goal>」；登记了自己的意图之后，页面从这一次调用的 `args` 读出 `to` 与 `text`、`room` 与 `task`，一行读作「发给 <地址>：<正文开头>」与「交给 <房间>：<任务>」，`pull` 读作「取信」。信落进正在跑的 run（`delivered`）、进队列（`queued`）、还是敲门开一个新 run（`knocked`），在工具答复的那一刻还不知道，是记账线程投递时定的，所以投递的每一条路径（relay 的 `deliver_sent`、子房间的交接、一次落定里投递的信）经 `accounting::worker::waking::landing` 的同一个判定，在定的那一刻写一行 `signal_landed`（kernel `spec/Event/Record.lean` D38），rounds 折叠按 `SignalId` 把这一行配到发信那一次调用上，结果一栏画落点；配不上（这一行出现之前的账本）就画工具自己答的东西：`send` 答 `delivered` 与（同步时）`waiting`，`delegate` 答子房间与 `starts`。每封信恰一行落点、`knocked` 与 `knock_once` 的敲门同义，由 `spec/Delivery.lean` 性质 8 证明。被否决的是让工具答一个猜的投递结果：桌子在调用时不知道收信房间有没有 run，猜的答案会在敲门推迟时说错。判定只读进程里的房间表与敲门队列，Windows、macOS、Linux 上同一段 trace 得同一行。重开参数：一封信可以同时落进几个房间。

D18 能在调用时判的，在调用时判（`delegate` 的 `StartCheck`）。`DelegateDesk::ask` 在派生门与楼界之后问装配层交来的 `StartCheck`：它答一个房间此刻能不能开一个派来的 run，拒绝原样成为这次调用的工具结果，桌子不留请求，模型在同一回合里就能改房间名或告诉人。判定由装配层交进来，因为本 crate 只依赖 `kernel` 与 `storage`，读不到楼规、居民配置与已接入的模型；装配层用准入本身的那一半来造它（`Sprawling/accounting/spec/Worker.lean` 的 accounting D53），规则只有一处。`StartCheck` 判的是房间的文件说了算的那一半；它判不了的（已接入的模型、停摆、此后的准备与车道）在交接时才知道，由 D19 送回父房间。被否决的有两种。其一是工具照旧答「开始了」，失败只写诊断：父 run 永远不知道，它要是在等这个子 run 的回程，就等一封不会来的信。其二是由桌子自己读城的文件来判：那是准入的第二份规则，两份迟早不一致。重开参数：`kernel` 有了「一个地址能不能开 run」的判定面，或者交接与调用之间不再隔着记账线程的一次展示。

D19 开不起来的子 run，以一封 `Stopped` 回程回到父房间（`Handback::unstarted`）。子 run 在交接时被拒（`accounting::worker::waking::handing` 的 `hand_over_at_call`），记账线程照旧写那一行 `Refuse` 级诊断，再把一封回程投进父房间，走与完成的子 run 同一扇门：先写 `signal_enqueued`，再进房间表，为没人在跑的父房间敲门，写 `signal_landed`。它是 `Stopped`，`because` 写「it could not start」接着拒绝的码、主体与恢复语，模型据此改房间或告诉人；join 不收它，与停下的子 run 一样（§3 的第二个未定问题对它同样成立）。信不盖 D10 的投递时状态，因为子 run 从没有过状态；落地文字因此不写 `sender`。被否决的是第三臂 `Handback::Refused`：父 run 对它与对停下的子 run 能做的事相同（改了再派，或告诉人），join 对两者也相同，而第三臂要改 `wire` 的 `HandbackNote` 与客户端，多出的只是一个读者无从据以行事的区分。模型里它是 `spec/Workshop.lean` 的 `land x .stopped`：派出过的节点恰以一封停下的回程落地一次。重开参数：父 run 或页面需要对「没开起来」与「停下了」做不同的事。

D20 `plan finish` 的 `evidence` 可以是一个路径，由装配层交来的 `Pinner` 在完成那一刻钉成 Locator。`finish` 先按 Locator 文法解析 `evidence`，成功就原样收；不成功且工具带着 `Pinner`，就把它当作模型写的路径交给 `Pinner`：装配层用 `runtime::BoundReader::open` 判这个路径（与 `read` 同一个判定、同一个读界），读出整份字节，答 `Locator::cas(B3Hash::digest(bytes))`，计划里存的永远是 Locator（kernel `spec/Locator.lean` D27）；`Pinner` 的拒绝原样成为这次调用的结果，节点仍被握着。没带 `Pinner` 的工具（本 crate 的测试、`accounting` 里不读城的桌子）只收 Locator，拒词叫模型交 `cas:` 或 `file:`。判定由装配层交进来，理由同 D18：本 crate 只依赖 `kernel` 与 `storage`，读不到读界，由桌子自己读城就是读界的第二份规则。被否决的是让 `read` 每次答一个完整的版本、模型原样抄进 `finish`：每次读都付一次哈希与几十个 token，只为少数完成调用。重开参数：计划的证据需要指向文件的一个区间，或者 `kernel` 有了不经 `runtime` 判读界的面。

D21 没有竞价、公告板、个人权重与信誉。任何居民可以直接与任何可达的居民通信，不经过中心；对同一件事的争用由认领解决：目标冲突（`goal_conflict`）走 D1 的两级仲裁，计划节点的争用由 `plan` 的认领（`Booking`，`PlanTree::claim`）独立解决，不经 D1。被否的是让居民为活竞价、或按过往表现给居民加权分活的做法。MPT（arXiv:2610.22322 v2）里的竞价之所以有效，是因为竞价策略与行动策略一起做了后训练，学到的竞价给行动的训练提供了更有效的信号；一个不训练模型、常常同时运行同一个模型多个副本的 harness，收到的竞价只是同一个模型对同一件事的同一个猜测，排出的次序不携带新的信息。持久的个人权重与信誉又要求一个居民的上下文活过 provider 约五分钟的提示缓存，而城的做法相反：缓存冷了的居民不再唤醒来接新活，接手的新 run 读前任留下的 Memo、Handoff、JOB.md、提交与账本。重新打开它的参数：城开始训练它所用的模型，或一座城长期运行真正异质的模型、并在账本里积累了可以比较的按模型计的表现记录。

成本：每件工具在 catalog 里占一行，坐在缓存前缀里，一行背后的动词数不增加常驻成本，行数与字节数才增加（§14）。Signal 在 prefix 里占零字节，常驻的只有 `status` 的 `signals_pending`；pull 的 bandwidth 在接收方。拒词报出此刻的状态与一条可执行的下一步，因为只说「不行」的拒绝会让模型换个说法再试。
-/

/-! ## 11 边界枚举

每个模块在构造点或调用点拒绝的输入写在 §8 与分部里，拒词各自报出三段式：图的重名、悬空依赖与环；空的 goal、owner、done_check、stop；空的 Triage 匹配串；越楼的 Signal 与代理；装配层判为开不起来的代理房间（D18）；生产者自验；第二张图；不认的工具动词；无树的 `open`。
-/

/-! ## 12 错误处理

一个拒绝是三段式的 `AxError`：动作、主体、恢复。本 crate 的拒绝不改变任何状态：桌子在拒绝时不持有节点、不排效应、不改文本；判定在前、效应在后，效应只在一轮活落地时由工人写账。三处把一个拒绝当作结果而不是故障：`Handback::of` 把验证的 `Err` 收成 `Stopped`，`Citation::against` 答 `Reading`，`Triage::decide` 判不出时交给人。`from_signal` 分开「不是这一种」（`None`）与「是这一种而读不出」（`E_WIRE_MISMATCH`）。

D1 仲裁只有两级（ruling）。`Level` 只有 `Serialize` 与 `Arbitrate`，`arbitrate` 收两个入参，这是人的 ruling。第三级「升到人」在生产里不可达：唯一的生产调用点没有能让它成立的输入，门只答 Allow 或 Deny，被门拒掉的 run 不占地盘，也就无从与人相撞；一个不可达的级别仍会散布在公共面、账本载荷与恢复语里。一个居民读不定的冲突是一个设计问题，按设计问题进 Inbox。被否决的是用一个穷尽的 `Occasion` 枚举描述何时升到人：它把一个到不了的级别保留成一个更整齐的到不了的级别。

D2 没有草稿退回机制。房间没有版本，发言不带「作者所见的房间版本」进房间，也就没有退回作者、四路择一与 hold token。它要防的两种冲突各有权威：同一份文件的并发写由 `runtime` 的 `edit` 按每 run 读戳准入、按路径锁落地（`Sprawling/runtime/spec/Tools/Edit.lean` D106）与 worktree 隔离解决；同一件事的并发认领由 `kernel::goal` 的同资源相斥与 `arbiter` 解决，第三套机制就是第三个权威。`Signal` 的 `room_version` 在生产写点（`signal_desk` 的 `send`、`handback`）恒为 `Version::FIRST`。重开参数：出现一个真的会前进的房间版本，即有生产写点把 `room_version` 填成 `Version::FIRST` 以外的值，那时退回从那个写点长出来。
-/

/-! ## 13 依赖选型

拓扑硬约束：`kernel` 与 `storage`（`architecture.toml` 的 `[topology.crates]`）。新外部依赖逐次论证，无论证即不引。规格的分部不 import 任何别的 crate 的规格：本 crate 要的 kernel 概念（Signal 的种类、Artifact 的 digest）在模型里写成参数或最小的归纳类型。
-/

/-! ## 14 硬编码声明

`ARCHIVE_KINDS` 是封闭的四类：`preference`、`decision`、`correction`、`fact`。第五类要有理由，而「它不属于前四类」正是让分类腐烂的那个理由，所以拒词点名四类并问这是哪一类。

`plan` 条目的 581 B 上限：七个动作的 disclosure 加 schema 的紧凑 JSON，由一条断言钉住（`claim_tool::catalog_tests`）；四个动作时同一读法量得 548 B，`add` 复用 `parts` 只多 33 B（D12）。disclosure 里那句 *Must this be expanded?* 是 LLM First（ARCHITECTURE.md §9）的提醒，在缓存前缀里，零延迟、零花费；不追问、不设深度上限、不设审批。多出的动词放得进来，省下的字节来自把 Locator 文法从 schema 移进拒词：一句重复了拒词内容的说明，是每一轮都在付、只读一次的字节；schema 里没有的东西，模型第一次写错时会从三段式拒词里拿到。
-/

/-! ## 15 影响面

改一张桌子或一件工具的构造签名，波及 `Sprawling/accounting` 装配层造这张桌子的地方（`accounting::worker::workbench::desks`）；改记录的形状（`Signal`、`OpenRequest` 一族、`ClaimEffect::payload`）波及读 Ledger 的折叠与视图。改 `still_true` 或桌子对哪些动作要求握持（D6），波及落地的那一处 `accounting::effect::Claims::of`（`Sprawling/accounting/Spec.lean` §8-27），两边与 `spec/Claim.lean` 一起改。改分部里的模型，先改本文件对应的要求，再改 Rust 与它的测试。
-/

/-! ## 16 测试与约束

证明：分部里的定理由 `just models`（`lake build Spec`）证明，无 `sorry`、`admit`、`axiom`，`spec` 门判后两条的文本形状。咬得动的演示：`Collab.Inbox.withoutSeen_duplicates`、`Collab.Fanin.withoutGuard_self_verifies`、`Collab.Workshop.withoutHanded_hands_twice`、`Collab.Workshop.withoutCallRegistration_strands`、`Collab.Triage.withoutCap_starts_work`、`Collab.Claim.withoutHold_splits_twice`、`Collab.Delivery.withoutRequeue_loses`，各自说明拿掉哪条守卫后对应的性质不再成立。

实现一致性：逐模块 `tests.rs`；`tests/ui/` 钉住两条判负线；`tests/pr_flow.rs` 走一遍 PR；`cargo nextest run -p sprawling-collab`。模型的证明不是 Rust 实现的证明：两者之间由这些测试连着。
-/

/-! ## 17 文档关系

- `architecture.toml` 的 collab 模块与 `[topology].seams`。
- `docs/glossary.md` 的 Signal、Inbox、Workshop 等词条：词条改名时本文件与分部一起改。
- `Sprawling/kernel/Spec.lean` 的 goal、repair、delegation 各节（§8-15、§8-16、§8-17）与 §8-4（Signal 的线上形状）；`Sprawling/city/Spec.lean` §8-2 的 `review` 规则（D4）；`Sprawling/app/Spec.lean` §8-42-8（记账线程是 `Booking` 与 `GoalBooking` 的权威）与 §8-73（安全点怎么处理 `take_steer` 的拒绝）。这些节改了，重读本文件 §8 的对应条目。
-/

/-! `delegate_tool` 的 difficulty 缺失时保持默认；存在但不是字符串（含 null）时以 E_INVALID_ARGS 拒绝，不投递；字符串仅接受 easy、medium、hard。 -/
