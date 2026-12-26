-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# accounting::trace

规定 `Sprawling/accounting/src/trace.rs`。本文件是 `Sprawling/accounting/Spec.lean` 的一个分部；下面每一节保留它在 accounting 规格里的标签 §8-n，别处引作 `Sprawling/accounting/Spec.lean §8-n`，决定引作 `accounting D<n>`。

这一分部只有文字：它是说明文档，不是形式规格，这里没有一句是被证明的；它写下的接口形状与取舍由 Rust 的类型与 `accounting::trace` 旁的测试守住。
-/

/-!
### 8-16 accounting::trace：一个提交倒推到它之前的那些调用（形状 7 投影）

`trace` 回答拿着一个提交 oid 的人在 `whose` 之后问的下一句：这个提交是哪几次调用的结果。CLI（`sprawling whose --trace`，`Sprawling/app/Spec.lean` §8-136）是它的薄适配器；下一轮 playback 的调用归属与验收工具从坏提交归因到写它的居民，都读同一个值。

```rust
// accounting::trace
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace {
    pub commit: wire::CommitAnswer,   // 与 `Query::Commit` 的答是同一个值：run、actor、previous、parents
    pub calls: Vec<wire::Call>,       // 这个 run 在区间里的调用，按 seq 升序
    pub nearby: Vec<Nearby>,          // 同一栋楼里别的 run 在区间里的调用，每个 run 一项，按 run id 升序
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nearby { pub run: RunId, pub actor: Address, pub calls: u64 }
/// 只读。这座城没写过这个提交时 `Ok(None)`。
pub fn trace(city_root: &Path, oid: GitOid) -> Result<Option<Trace>, AxError>;
/// 经 `index` 读 `commit` 的 run 的行与区间里的行；只读 seq 小于 `commit.seq` 的行。
pub(crate) fn trace_through(index: &LedgerIndex, ledger_dir: &Path, commit: wire::CommitAnswer) -> Result<Trace, AxError>;
// 逐行折到宣告行时答 `Query::Commit` 的 `History` 见 §8-25。
```

- **提交的事实从 `views::ask` 来。** `trace` 先问 `Query::Commit`，这一步审计整条链、折叠视图（`Sprawling/app/Spec.lean` §8-167），所以「这座城写没写过它」与 `whose` 同一个答案；答不是 `Answer::Commit` 时就是 `Ok(None)`。
- **区间。** 上界是宣告这个提交的那一行（不含）；下界是 `commit.previous` 那一行（不含），没有 `previous`（这是这个 run 的第一个提交）时是这个 run 的第一行（含）。`previous` 是同一个 run 上一个宣告的提交（`views::commits` 的折叠）：别的 run 在中间的提交不是界，git 的父提交也不是，因为父提交可能出自别的 run 或人自己。
- **调用。** 这个 run 在区间里的 `tool_called`，经 `views::turns` 与各自的 `tool_result` 配对成 `wire::Call`：工具、subject、参数、结局、输出、`effect`、两个时刻与 `timing` 的读法只有 rounds 那一份。`turns` 只把一条 `model_called` 之后的调用归进回合，而区间的下界可以落在一个回合中间，所以往回读过下界之后，继续读到下界之前最近的一条 `model_called` 为止（含），折完再按 `Call.at` 只留区间里的调用。读的是本 run 的行（`LedgerIndex::run_seqs_before`），不读别的 run。
- **同楼的别人。** 区间里信封 `run` 不是这个 run、信封地址在 `city::Building::of(commit.actor)` 那栋楼里（`Address::is_within`）的 `tool_called`，按 run 计数；`actor` 是这个 run 在区间里第一条这样的行的地址。同一栋楼共用一棵工作树，这些 run 的写也可能落进这个提交，所以它们是本 run 之外的候选。只计数，不列调用。
- **第一次宣告。** 同一个 oid 可以被再次宣告（一次没有改动的检查点交回同一棵树），别的 run 也可以宣告它；视图为这个 oid 记的 run、地址与 seq 是最近那一次，`previous` 是第一次时的那个。`trace` 回答的是最近那一次。playback 要的是第一次宣告的那一行：它在视图折到那一行时问 `History::commit`，此刻视图里这个 oid 的 run、`actor`、`seq` 就是那一行的，再经 `trace_through` 按同一条区间规则求；所以它的答只取决于那一行及其之前的历史，以后的宣告与 cutoff 之后的行都改变不了它，playback 的复核才能逐字节重现（§8-17、§8-25）。
- **代价。** `ask` 之后再建一次 `LedgerIndex`，再按索引读两段：本 run 的行（倒着读到下界前最近的 `model_called`）与区间里的每一行（判同楼的别人）。读的行数与区间长度成正比；建索引与 `ask` 的审计各与账本字节数成正比，与一次性的 `whose` 同阶。playback 不走这条路：它不调用 `ask`、不重建索引，只按 walk 建的索引读这两段（§8-25）。
- **失败。** `ask` 的失败原样上抛；建索引与读行的 `StorageError` 经 `into_ax`；一行解析不了按 `EventRecord::parse_line` 的错误上抛，审过的链上出现它，说明账本在 `ask` 之后被改了；actor 落在保留子树里时 `Building::of` 的拒绝上抛（城写的提交不会落在那里）。
-/

/-! D28 `whose --trace` 的逻辑是读面上的一个模块 `accounting::trace`，从 `Query::Commit` 的答出发再读账本，不加线上查询；同楼的别人只计数

理由：区间的两端已经在 `CommitAnswer` 的 `seq` 与 `previous` 里，调用的读法已经在 `views::turns` 里；今天的读者是读盘的 CLI，下一轮的 playback 与验收工具都在本 crate 里或经本 crate 读。同楼别的 run 的写也可能落进这个提交，但把它们的调用与本 run 的并列，会把「候选」读成「原因」，所以只给条数与地址，要细看的人拿 `view --run` 去读。被否决的做法：①加 `Query::Trace`：线上多一个形状、`WIRE_V` 进一位、`wire.ts` 与 adversary 的门面都要跟着改，换来的只是把这几步搬到服务端，而 CLI 本来就读盘；②按 `Call.effect` 只留写调用：读调用决定了写什么，去掉它们就去掉了归因的一半证据，`effect` 留在每条调用上由读者判断；③区间以 git 的父提交或全城紧邻的上一个提交为界：两者都可能属于别的 run，会把别人的调用算成这个 run 的。重开参数：页面要显示一个提交的调用时（那时要一个线上查询，本模块搬到 `views` 后面作答）；或同一栋楼里几个 run 同写一棵树成为常态、条数不够区分时。
-/

/-! 同一间房交接后实际做过什么

`accounting::trace::handoff(ledger, predecessor)`（`Sprawling/accounting/src/trace/handoff.rs` 与 `Sprawling/accounting/src/trace/handoff/calls.rs`）只读一次账本。由 `storage::audit_observing` 在验链中折叠。只有链完整才返回 `HandoffReport`。不读工作树、不访问模型，也不把探针回答当作工具行为。与版本 1、2 的 `eval_run` 分列。

- 只看指定前任和同一地址上 `run_started.predecessor` 指向它的唯一继任者。前任必须已经冻结。前任没有有效开场、用城的占位 run、指向自己、前任与继任互指、关系冲突或有两个继任者时拒绝。只核对这对开场的直接关系，不追溯祖先链。没有继任者时 `successor` 为空，三项均为 `unknown`。
- `first_required_file` 比较交接单 `handoff_written.must_read` 的第一项与继任的完整文本读取。只认可同 run 内 `read` 调用与同名、同调用 id 的成功结果，`file_path` 和结果的 `path` 都须为相同的完整 Locator。普通路径不推测版本。空文本也能是全文；缺失文本、图片说明、部分读取、字节或行数不符、失败、只有调用或标记未变的答复都不能作证。出现目标位置的确认读取就引用那一条；只读到其他已固定的材料时引用最早的可比较结果。
- `first_roadmap_claim` 对照前任最后的未完成认领与继任第一次认领。比较节点号与去掉两端空白的事项。结项、拆分或阻塞只关闭对应节点。父节点拆分晚于子节点认领入账时，子节点仍可接续。放回待领的项仍可接续。此项不判断后来的工作质量。
- `repeated_external_request` 比较两侧有成功结果的外部请求（`egress`、`connector`、`spend`、`attach_user_browser`）。键为工具名、效应和参数的本地摘要。相同请求引用前任和继任各自最早可确认的结果，优先取继任中最早重复的一项。没有重复时只比较两边均有确证的集合，列举各自第一条。脱敏请求、缺失或脱敏的调用 id 不能确立同一性。显式失败及标有未明效应的回执不能证明成功。确认的是相同请求再次得到答复，不能据此认定远端副作用发生两次、判断幂等性或批准重试。
- `matched` 与 `different` 各附前后两条证据的 seq，`unknown` 不编造序号。缺读数、只拿到半个配对、还没结束就不能据此宣布没读或没重复。每个 run 最多跟踪 1024 个调用，超过上限时未证实的比较保留未知。只在内存里留摘要、关联信息和行号，不保留工具参数、文件正文或问题答案。检查 `Sprawling/accounting/src/trace/handoff/tests.rs` 与 `Sprawling/accounting/src/trace/handoff/tests/evidence.rs`。
-/
