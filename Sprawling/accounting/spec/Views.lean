-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# accounting::views 与 accounting::lineage

规定 `Sprawling/accounting/src/views.rs` 的公开面与 `Sprawling/accounting/src/lineage.rs`。本文件是 `Sprawling/accounting/Spec.lean` 的一个分部；下面每一节保留它在 accounting 规格里的标签 §8-n，别处引作 `Sprawling/accounting/Spec.lean §8-n`，决定引作 `accounting D<n>`。

这一分部只有文字：它是说明文档，不是形式规格，这里没有一句是被证明的；它写下的接口形状与取舍由 Rust 的类型与 `accounting::views::answering::stored::tests`、`accounting::views::versions::tests`、`accounting::views::tests`等 守住。
-/

/-!
`views::lines::summarize` 将已见开场且已冻结的 `RunHot.proof` 送入 `RunSummary.proof`。只在起止记录序号严格递增时交出两端。`CityView` 对最近的各个 run 一次给出这些引用、检查范围和结果。热视图中的 `RunView` 与逐出后从索引重放的 `RunView` 使用相同投影。生成摘要不从工作树、当前分支或提示文本补事实。检查结果不改变冻结原因，也不改变调度。

### 8-10 accounting::views 与 accounting::lineage：页面问的每个问题，从折叠里答（形状 7 投影）

```rust
// accounting::views
pub struct Views { /* 折叠状态，私有 */ }
impl Views {
    pub fn new(city_root: &Path) -> Views;
    pub fn over(ledger_dir: &Path) -> Views;
    /// 先审计整条链，再从合适的快照起步、只折尾部（`Sprawling/app/Spec.lean` §8-91）。
    pub fn rebuild(ledger_dir: &Path) -> Result<Views, AxError>;
    pub fn apply(&mut self, record: &EventRecord) -> Result<(), AxError>;
    /// 锁内只取小数据；读盘、读库、出网在 `Prepared::finish` 里做（`Sprawling/app/Spec.lean` §8-100）。
    pub fn prepare(&self, query: &wire::Query) -> Prepared;
    pub fn twin(&self) -> Result<Views, AxError>;

    // 服务中的城从外面交进来的五样东西（`views::served`）。都不由记录折出，重建不碰它们，`twin` 把它们带到另一份。
    pub fn found_on_this_machine(&mut self, report: wire::DoctorAnswer);
    pub fn lend_the_vault(&mut self, vault: Arc<Mutex<gateway::Custodian>>);
    pub fn ask_the_registry_through(&mut self, newest: fn() -> wire::ReleaseAnswer);
    pub fn ask_upstream_through(&mut self, newest: fn(&str) -> wire::DoctorUpstream);
    pub fn look_for_agents_through(&mut self, place: fn(&agent_protocols::SetUpDir) -> Option<PathBuf>);
}
pub enum Prepared { /* 锁放开之后还要做的那一步 */ }
impl Prepared { pub fn finish(self) -> wire::Answer; }
pub struct Published { /* 私有 */ }
pub fn answer_outside_the_lock(views: &Published, query: &wire::Query) -> (Seq, Result<wire::Answer, AxError>);
/// 不 serve 一座城，只从它自己的历史答一问。
pub fn ask(city_root: &Path, query: &wire::Query) -> Result<wire::Answer, AxError>;
pub fn turns<'a>(records: impl IntoIterator<Item = &'a EventRecord>) -> Vec<wire::Turn>;
pub struct Governance { /* 读侧那一份治理折叠 */ }
pub fn pursued(record: &EventRecord) -> Result<Address, AxError>;

// accounting::lineage
pub struct Lineage { /* … */ }
pub struct RunLine { /* 公开字段不变 */ }
pub fn lineage_of(ledger_dir: &Path) -> Result<Lineage, AxError>;
```

- **更早的结果**。收到 `PastRuns` 时取本次发布的 `next_unfolded`。释放视图后，`LedgerAsk::past_runs` 从账本索引按冻结序号取一页。每次只折一个 run，内存只保留当前摘要和本页结果。读入的尾部事件以这次发布为上界，即使晚于翻页游标也属于该 run。按 id 找回被逐出的运行、读取其花费也遵守同一发布边界。每条读回的记录须与索引的序号及 run 相符。冻结行和折出的结局序号不一致、账本短于已发布位置或读取失败，答带原因的 `Unavailable`。
- **单次运行的账本页**由 `LedgerAsk::run_history` 读出。`Prepared::finish` 在锁外读取时保留空页、还有前页与读取失败的区别。`RunHistory`、`Rounds`、`Evidence` 的失败都答 `Unavailable`，回合所报的起点见 §8-33。
- **发布后再读盘**。按照 wire §8-47d，`Views::ledger_ask` 取本次发布的 `next_unfolded` 作为 `as_of`。读者可以释放视图、刷新共享索引；只交付序号小于这条界线的记录。历史、逐出后的摘要与账单、工具用量所读的行仍要核对索引序号，其中按 run 读取时还要核对 run。不符按原读法的不可读行处理。城与单次运行的向前翻页还同时服从调用者给的更早上界，`Seq::FIRST` 前为空。区间补读保留原两个端点，只在本次发布内还有下一条时给出 `next`。回合、审批配对和证据共用单次运行的读法。已逐出任务的摘要、花费与全城工具用量也不得带入之后追加的行。发布先于该批记录的广播，因此收到实际缺口后仍可按广播的上界补读。
- **读面对这台电脑只有五个入口，都经 `views::served` 交进来。** `machine` 是城启动后 doctor 看到的那一眼；`vault` 是 worker 打开的那一个；`registry` 与 `upstream` 各问一次网络；`programs` 回答「这台电脑的搜索路径上有没有这个程序」。五个都是服务中的城交的，所以一份没人 serve 的 `Views`（重建、`ask`、测试）对它们一律答 `Unavailable`，不去碰这台电脑。
- **ACP 页的两问不碰这台电脑。** `Query::AgentCatalog` 答 `AgentCatalogAnswer`：`catalog` 是 `agent_protocols::Catalog::bundled` 的每一项，`added` 是城 `CONFIG.toml` 的 `[[agent]]` 行（`city::agent_rows`），`seated_in` 是今天就能读到的那一部分：城层或楼层的 `[resident] harness` 点名它的地址；`snapshot` 是快照的 `Date` 与 `ETag`；`detected` 是 `agent_protocols::detected` 的答案，读的路径经 `Views.places` 交进来（`look_for_agents_through`，D13），没人 serve 的 `Views` 答空表，不碰这台电脑。每个 offer 的 `spec_digest` 是 `Launch::digest`，`AddAgent` 把它带回来作同意。`Query::ParseAgentSpec { text }` 答 `agent_protocols::pasted` 读出的那一个 offer，读不出的整问以它的拒词作答（`AskOutcome::Refusal`）。两问都在快照放开之后作答，不经 `Views` 的五个入口。**答出去的 offer 记在 `accounting::offered::Offered`**：serve 的城经 `Views::remember_offers_in` 交进来一份，`detected` 的每一项与 `ParseAgentSpec` 读出的那一项各记一次（按启动说明的摘要，最多 64 项，满了丢最旧的），因为 `AddAgent` 只带回摘要，粘贴的原文与这台电脑上的线索都不在命令里；注册表的条目不记，同意时从附带的快照重取。`Offered::consented` 按摘要与来源取回那一项，没有就以 `E_CONFIG_INVALID` 拒，恢复语让人重开 ACP 页、从此刻的卡片再加一次。没人 serve 的 `Views` 不记。
- **对 `sprawling` 公开的是这一节列出的面。** 模块在 `sprawling` 里时 `pub(crate)` 的条目，搬过来以后是 `pub`：装配根、服务面与二进制照原样读它们。`Views::answer` 仍只在本 crate 的测试里存在；`sprawling` 的测试写 `prepare(&query).finish()`，那是生产走的同一条路。
- **`lineage` 与 `views` 同住本 crate，因为读者跨两处。** `sprawling view` 的 run 列表在二进制里，playback 的共享投影在本 crate 的读面里；二进制够得到本 crate，本 crate 够不到二进制。
- **依赖**：`views` 折叠 `storage::HotView`、`storage::Attribution` 与 `storage::LedgerIndex`，快照起步经 `runtime::replay::fold_ledger_dir`，所以本 crate 依赖 `storage` 与 `runtime`（`architecture.toml` 的 `[topology.crates]`，D14）。
-/

/-!
### 8-36 accounting::views::providers：设置页读回的 Provider 与配置梯子（形状 7 投影）

```rust
pub enum ProviderAsk {                                     // 快照握着时拷出的小数据；`Prepared` 是 pub，所以它也是
    Endpoints { held: wire::EndpointsAnswer, vault: Option<Arc<Mutex<gateway::Custodian>>> },
    Config { city_root: PathBuf, addr: Address, vault: Option<Arc<Mutex<gateway::Custodian>>> },
}
impl ProviderAsk { pub(super) fn answer(self) -> wire::Answer; }            // 快照放开之后
pub(super) fn endpoints_answer(book: &gateway::EndpointBook) -> wire::EndpointsAnswer;
pub(super) fn figures_answer(book: &gateway::EndpointBook, endpoint: &ProviderName, base_url: &str,
    face: DialectKind, models: &[wire::FiguresAsked]) -> wire::Answer;   // 快照握着时作答，不问金库
pub(crate) fn config_answer(city_root: &Path, addr: &Address, vault: Option<&Arc<Mutex<gateway::Custodian>>>)
    -> Result<wire::ConfigAnswer, AxError>;
```

- **答两问的一个模块**：`Query::EndpointView` 与 `Query::Config` 都要问金库每个账号的 Key 在不在（`Sprawling/wire/spec/Answer/Endpoints.lean` §8-85，`Sprawling/wire/spec/Answer/Config.lean` §8-86），而 `gateway::Custodian::describe` 会问平台的凭据服务，所以两问都在快照放开之后答，经 `Prepared::Provider`。账号到 `KeyState` 的映射只住这里，两问共用。
- **端点一问分两半**：快照握着时 `endpoints_answer` 从 endpoint book 写出每一行，`tuning` 由 `accounting::tuning` 的 `tuning_as_attached` 读回，`account_status` 留空；放开之后按每行 `tuning.accounts` 的次序填上。一个不指引用的账号是 `Anonymous`，不去碰金库；没有开着的金库（重建、`ask`、测试里没人 serve 的 `Views`）时每个带引用的账号是 `Unread`，不说成 `Missing`。
- **配置一问**：梯子照旧由 `city` 爬一次；`search` 的生效值与来源取 `city::settled_search`，城那一级的值取 `city::city_search`，缺省地址取 `city::default_search_supplier`，Key 状态只答城那一级 `Custom` 列出的供应方。
- **模型表的占位一问**（`Query::ModelFigures`，`Sprawling/wire/spec/Answer/ModelFigures.lean` §8-97、wire D58）：先把框里的文字与兼容格式经 `gateway::normalise_entered` 与 `Normalised::face` 归一化，再建一次 `MarketSnapshot::builtin()`，对每一行调 `gateway::Figures::resolve`：人的两格为空，provider 列表一级是这一行带来的两个数，此前登记一级是 `EndpointBook::registered(tag, endpoint, id)`，目录一级是 `lookup(id)`。`FigureSource` 到 `wire::FigureFrom` 的映射是穷尽的 `match`，住这里，与思考档的 `OfferSource` 同形。它只读端点账本与钉在二进制里的表，所以在快照握着时作答，不走 `Prepared::Provider`。归一化拒绝时整问是带原因的 `Unavailable`。
- **读不动就说读不动**：梯子、`[search]` 或金库的锁任一处失败，答复是带原因的 `Unavailable`（wire D47），不是一份缺了几项的答复。
- 验收：`accounting::views::providers::tests` 的 `every_key_state_is_read_from_what_the_vault_describes`、`the_search_answer_names_the_city_value_apart_from_a_building_override`；`accounting::worker::credentials::tests::accounts::readback` 的 `each_account_reads_its_key_state_and_the_tuning_reads_back_as_attached`（真实 worker 挂上三个账号，金库借出前全是 `Unread`，借出后按次序读出）；`accounting::tuning::tests` 的 `a_tuning_read_back_attaches_to_the_same_tuning`；`accounting::worker::credentials::tests::endpoints` 的 `the_placeholder_answers_what_a_pick_with_empty_boxes_registers`（真实 worker：问到的窗口、上限与来源，等于随后一次不带数字的 `SelectModel` 登记下的）；`accounting::worker::commanding::tests::configuring` 的两条（城一级 `[search]` 写下并读回、被拒的一帧什么都不落）。
-/

/-!
### 楼页配置读取（`accounting::views::building_page`）

`BuildingAnswer` 从 `city::own_layer` 读取这栋楼的实际楼层 `CONFIG.toml`，并将同一读取结果用于页面的 sandbox 与 MCP。配置被拒时，`BuildingAnswer.problems` 记录文件诊断，sandbox 与 MCP 使用已有的空展示，楼页仍交出文档、计划与房间等可读内容。独立读取保留了修复配置时需要看到的楼内容。直接解析配置文本会漏掉层级拒绝，整页拒绝则会使可读文档随配置一起消失。
-/

/-! D13 ACP 页的检测找厂商目录经 `Views.places` 这个 `fn` 指针，不经 `Machine`，也不在开城时算好

理由：这一问读的是此刻这台电脑上的目录与文件，与 `registry`、`upstream` 同形——没有状态、服务中的城交一次（生产交 `bin::doctor::host::place_set_up`，读厂商文档写的变量与家目录，`Sprawling/agent_protocols/Spec.lean` D19）、`None` 就答空的 `detected`（D10）；它不启动任何程序，所以不必等 `DoctorRefresh`。被否决的做法：给 `Machine` 加一个方法——`Machine` 属于 worker，读面拿不到它，而且 doctor 的逐项查法已经在 `bin::doctor::Machine::look` 里，再加一个方法就是第二条查法；在开城时把检测的结果算进 `DoctorAnswer`——那是一个线上的形状改动，而且人装完一个 agent，要等到下一次 `DoctorRefresh` 才看得到它。
-/

/-! D14 `views` 搬进来时，本 crate 加 `storage` 与 `runtime` 两条边

理由：`views` 折叠的就是 `storage` 的 `HotView`、`Attribution`、`LedgerIndex`，快照起步与 worker 的 `Standing` 共用 `runtime::replay::fold_ledger_dir` 的同一遍；worker 搬过来后本来也要这两条边（D11）。被否决的做法：把这两处读经端口交进来——端口会把一份折叠的权威分到两个 crate，与 D9 否决的是同一件事；把 `fold_ledger_dir` 挪进 `storage`——那改的是 `runtime` 的公开面，与这次迁移无关。
-/

/-! D16 `views` 的测试经 `worker::fixture::init_city` 造城，与 worker 的测试是同一个创世

理由：页面读到的城就是创世留下的城；测试用真正的 `worker::genesis::form`（带测试的手），市政厅的布局、创世两行与 `City.md` 改了，读面的测试跟着看到。被否决的做法：保留一份只写读面测试读到的东西的第二份创世——worker 搬进本 crate 之前确实这样做过，因为那时本 crate 够不到 `genesis`；它与真正的创世没有东西把两者拴在一起，一旦市政厅的布局变了，读面的测试就在一座不存在的城上判定。
-/

/-! D50 读面按事件种类作的判定，一个问题一个穷尽的 `match`，住 `accounting::views::kinds`

```rust
pub(super) enum Holding { City, SignalQueued, SignalTaken, Pursuit, Discarded, Restored, Claimed,
                          Commit, RunStarted, Asset, Ruling, Document, Prompt, Nothing }
impl Holding { pub(super) fn of(kind: EventKind) -> Holding; }      // Views::apply 问它
pub(super) enum Evidence { ToolResult, Finished, Nothing }
impl Evidence { pub(super) fn of(kind: EventKind) -> Evidence; }    // evidence_in 问它
```

`Prepared::Evidence` 保留 run 与可选上界，将读账本留给锁外的 `LedgerAsk`。`evidence_answer` 先调用同一 run 的 `run_history`，再从该页逐条取证据。游标取自记录页，不以第一条截图、完成记录或证据项数量推断。答复复述 run 与请求的原始上界。接口见 wire §8-21。

理由：`Views::apply` 与 `evidence_in` 原来各写一个带通配臂的 `match record.kind()`，靠 `#[expect(clippy::wildcard_enum_match_arm)]` 放行；kernel 加一种事件时编译器不会让这两处表态，新事件悄悄落进「什么都不做」。现在每个问题一张表：`of` 把 `EventKind` 的每一个变体写出来、归进本问题的一个类，调用处对类作穷尽的 `match`，于是加一种事件就是这里的一处编译错误，答它的人看得见所有同类。两张表放在一个文件里，因为它们回答的是同一种事（这一行对读面意味着什么），并排读才看得出哪种事件对哪个问题有意义。被否决的做法：①把 95 个变体直接写进 `Views::apply`——`holding.rs` 会超过 400 行，而且把「判类」与「折进去」混在一处；②给 `EventKind` 在 kernel 里加方法——读面的问题不属于 kernel。三个平台上相同：纯函数。

重开参数：同一种按种类的判定在 accounting 里还有约十处（`effect.rs`、`lineage.rs`、`playback/links.rs`、`views/city.rs`、`commits.rs`、`governance.rs`、`rounds.rs`、`worker/credentials.rs`）；它们各自迁进一张这样的表，属于各自所有者的改动。
-/

/-! ### 接口仍写在 sprawling 规格里的模块

下面这些模块的接口与取舍今天写在 `Sprawling/app/Spec.lean` 的这几节里，按标签列出；`architecture.toml` 里它们的行指向本分部，这张表把读者带到那一节。它们搬进本 crate 的规格是 D15 记下的下一步。

| sprawling 的标签 | 模块 |
|---|---|
| §8-17 | `accounting::views::governance` |
| §8-20 | `accounting::views::answered` |
| §8-37 | `accounting::views`、`accounting::views::holding`、`accounting::views::answering`、`accounting::views::published`、`accounting::views::asking`、`accounting::views::answering::history`、`accounting::views::archives`、`accounting::views::lines`、`accounting::views::tests`、`accounting::views::tests::folding`、`accounting::views::tests::roadmaps`、`accounting::views::tests::released`、`accounting::views::tests::released_ledger`、`accounting::views::governance_tests` |
| §8-39 | `accounting::views::building_page` |
| §8-50 | `accounting::views::evidence`、`accounting::views::cost_of` |
| §8-52 | `accounting::views::listing`、`accounting::views::hunks`、`accounting::views::standing_tests` |
| §8-53 | `accounting::views::commits` |
| §8-57 | `accounting::views::hearing` |
| §8-66 | `accounting::views::served`、`accounting::views::mcp_health` |
| §8-67 | `accounting::views::prefix`、`accounting::views::skills`、`accounting::views::git_status` |
| §8-100 | `accounting::views::city`、`accounting::views::prepared` |
| §8-105 | `accounting::lineage` |
-/
