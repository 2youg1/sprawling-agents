-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Sprawling.city.spec.Archive
import Sprawling.city.spec.Building
import Sprawling.city.spec.Check
import Sprawling.city.spec.CityTool
import Sprawling.city.spec.ConfigLayers
import Sprawling.city.spec.ConfigLayers.Ladder
import Sprawling.city.spec.ConfigLayers.Remote
import Sprawling.city.spec.Document
import Sprawling.city.spec.Format
import Sprawling.city.spec.Gitignore
import Sprawling.city.spec.Governed
import Sprawling.city.spec.History
import Sprawling.city.spec.Identity
import Sprawling.city.spec.Library
import Sprawling.city.spec.Library.Audit
import Sprawling.city.spec.Library.Install
import Sprawling.city.spec.Neighbourhood
import Sprawling.city.spec.NeighboursTool
import Sprawling.city.spec.Policy
import Sprawling.city.spec.Resident
import Sprawling.city.spec.Room
import Sprawling.city.spec.RulesTool
import Sprawling.city.spec.Schedule
import Sprawling.city.spec.Session
import Sprawling.city.spec.SpineFiles
import Sprawling.city.spec.Vocation
import Sprawling.city.spec.Watch
import Sprawling.city.spec.Wizard

/-! # city 的规格

`sprawling-city`（库名 `city`，目录 `Sprawling/city`）是城的空间与身份面：楼与房间、居民的身份、楼的规则、三层配置、楼里的文档与书架，以及城写下的第一批字节。

本文件是 crate 的规格入口，分部在 `spec/` 下，布局见 ARCHITECTURE.md §11「Specifications in Lean」。接口一节一节写在规定它的那个模块的分部里，每一节保留它的标签 §8-n，别处引作 `Sprawling/city/Spec.lean §8-n`；本文件 §8 列出每个标签住在哪个分部。标签被别的规格与 rustdoc 的引用锚住，所以不重排。决定写作 `D<n>`，放在它所管的声明正上方，或它所管主题的那个分部里，别处引作 `city D<n>`；D7、D12、D14、D15 是空号，§12 末尾列出其余每条住在哪里。

能写成定理的规则在分部里证明，Lean 模型是「必须守住哪些性质」的权威，Rust 代码是「怎样守住」的权威：配置梯子（`spec/ConfigLayers/Ladder.lean`）、写配置先过读者（`spec/ConfigLayers.lean`）、一个地址归哪栋楼管与建楼的三道拒（`spec/Building.lean`）、楼规的求值与写域（`spec/Policy.lean`）、读—判—换的锁（`spec/Document.lean`）、近的书架盖远的（`spec/Library.lean`）、审核绑在内容摘要上（`spec/Library/Audit.lean`）、自带 skill 只在成形时放一次（`spec/Library/Install.lean`）、治理文件在一切写域之外（`spec/Governed.lean`、`spec/Policy.lean`）、谁规划（`spec/Vocation.lean`）。其余分部只有节注释：它们写的是接口的形状、取舍与被否的备选，由 Rust 的类型与各模块旁的测试守住（§16）。
-/

/-! ## 1 需求分解

本 crate 是城的空间与身份面：

| 模块 | 这个模块回答的问题 | 分部 |
|---|---|---|
| `resident` | 谁在跑这个 Run（身份从哪来、给 prefix 贡献什么、做过什么） | `spec/Resident.lean` |
| `identity` | 城怎么称呼人与主 Agent，一个 session 冻下哪一版 | `spec/Identity.lean` |
| `policy` | 这栋楼里允许什么（confidential 四条、写域、出网） | `spec/Policy.lean` |
| `building` | 一栋楼怎么被建出来，以及一个地址归哪栋楼管 | `spec/Building.lean` |
| `config_layers` | 三层配置住哪三个文件，又怎么求成一份 `FrozenConfig` | `spec/ConfigLayers.lean`、`spec/ConfigLayers/Ladder.lean`、`spec/ConfigLayers/Remote.lean` |
| `spine_files` | 一栋楼开局有哪几份文档，一件活的 JOB.md 落在哪 | `spec/SpineFiles.lean` |
| `defaults` | 哪几份文档的默认文本归二进制，城里的副本是人改过的还是旧版默认 | `spec/SpineFiles.lean` |
| `schedule` | 到点发车：谁在什么节奏上自己开始 | `spec/Schedule.lean` |
| `watch` | 盘上的文件变了，谁该知道 | `spec/Watch.lean` |
| `library`、`archive` | 书架上有什么、怎么装上去、审过没有；一条记录存哪里、怎么找回来 | `spec/Library.lean`、`spec/Library/Install.lean`、`spec/Library/Audit.lean`、`spec/Archive.lean` |
| `wizard` | 建城向导 | `spec/Wizard.lean` |
| `room` | 一个地址是不是房间，会话没指名时开哪一间 | `spec/Room.lean` |
| `session` | 一段会话开始时清掉什么 | `spec/Session.lean` |
| `format` | 一份配置文件是哪一版写的，旧的怎样带到当前格式 | `spec/Format.lean` |
| `neighbourhood`、`neighbours_tool` | 这座城有哪些地方，我身边站着谁，我该跟谁说话 | `spec/Neighbourhood.lean`、`spec/NeighboursTool.lean` |
| `rules_tool` | 居民怎么读写自己楼的规则 | `spec/RulesTool.lean` |
| `gitignore` | 一栋楼的哪些字节进历史 | `spec/Gitignore.lean` |
| `vocation` | 一个地址上的居民是来建造的还是来规划的 | `spec/Vocation.lean` |
| `city_tool` | 市政厅对城市本身的那一扇门 | `spec/CityTool.lean` |
| `governed` | 治理这座城的三份文件 | `spec/Governed.lean` |
| `document` | 一份文档整个换上去，或者旧的留着 | `spec/Document.lean` |
| `handoff_form` | 交接表单的四节怎么读 | `spec/SpineFiles.lean` |
| `check` | 治理 TOML 的运行时判定、错处路径与可用的行列 | `spec/Check.lean` |
| `history` | 这个目录有没有城的历史 | `spec/History.lean` |
-/

/-! ## 2 验收标准

每个模块的验收是它分部里那几节的规则，各由模块旁的 `tests.rs` 经生产入口断言。身份这一面的验收：一个 Resident 跨两个 Run 存活，且**两次 Run 的 resident 段字节相同**（`a_resident_crosses_two_runs_with_the_same_identity_segment`，bin 侧从 `model_called` 的 segments 哈希取证）；无 `URBANITE.md` 的地址落为 Ephemeral 且段文本明说这一点。

分部里的定理是模型对性质的证明：

- `spec/ConfigLayers/Ladder.lean`：设置页答的值就是 run 被治理的值（`the_setting_page_and_the_run_read_one_value`）；最近说话的那一级胜并说出它是哪一级（`the_nearest_rung_that_speaks_wins`）；楼根会话与楼用同一个文件位置，梯子在楼根读两级、在房间读三级（`a_building_session_targets_the_building_file`、`an_address_that_is_its_building_reads_two_rungs`、`a_room_reads_three_rungs`，D36）；够不到的表即拒、够得到的照读、城那一级够得到每一张（`a_table_written_too_near_is_refused`、`a_rung_reads_the_tables_it_reaches`、`the_city_states_its_own_tables`）；读取为拒词补上路径并保留恢复语（`reading_keeps_the_parsers_recovery`，D8 (a)）；会话记录压过梯子上的 harness（`a_session_that_opened_on_a_model_keeps_it`、`without_a_record_the_nearest_harness_runs`，D6）。
- `spec/ConfigLayers.lean`：成功写入的文本能从同一 `LayerFile` 读回，拒绝保留原文，包括整份候选仍含该层够不到的表；经过任意多次写，能读回的配置始终能读回（`a_change_lands_only_what_the_reader_accepts`、`a_refused_change_leaves_the_file`、`a_change_that_writes_too_near_leaves_the_file`、`the_layer_on_disk_stays_readable`）；`[search]` 的 `Custom` 只接它选的那一家、选的不在列表里时不回落、在列表里时一定接得到（`a_custom_choice_reaches_only_its_selection`、`a_custom_choice_never_falls_back`、`a_listed_selection_is_reached`，D25）。
- `spec/Building.lean`：一个地址被它的楼管着，楼的楼是它自己（`a_building_holds_every_address_it_governs`、`a_building_is_its_own_building`）；保留子树不属于任何楼（`the_reserved_subtree_belongs_to_no_building`）；建起的楼恰是它自己的楼，房间与二次出生各拒（`a_created_building_governs_itself`、`a_room_is_not_a_building`、`a_second_birth_is_refused`）；移走的楼在一切写域之外（`a_removed_building_is_out_of_every_write_domain`）。
- `spec/Policy.lean`：不说 `confidential` 或 `write` 即拒（`a_rules_file_that_does_not_say_confidential_is_refused`）；机密楼没有出路（`a_confidential_building_has_no_way_out`）；机密楼的写域止于本楼，没写前缀就是整栋楼（`a_confidential_domain_stays_in_its_building`、`no_prefix_means_the_building_alone`）；楼规与桌面白名单在一切写域之外（`the_rules_are_out_of_every_write_domain`）；留着的规则就是现读的规则（`kept_rules_answer_what_a_read_would`，D3）。
- `spec/Document.lean`：不在的文档读作空（`a_missing_document_reads_as_no_bytes`）；文件动过即拒且不动（`a_moved_document_is_refused_and_left`）；同一版出发的两次保存只落先到的（`two_saves_from_one_version_land_once`）；锁里的 `n` 次加一恰好加了 `n`，锁外有反例（`increments_under_the_lock_add_up`、`without_the_lock_an_update_is_lost`，D17）。
- `spec/Library.lean`：一个名字留下最近一格书架上的那一件（`the_nearest_shelf_keeps_the_name`、`the_building_shelf_beats_the_city_and_the_outside`）。
- `spec/Library/Audit.lean`：显示为已审时轨迹里有对此刻这份摘要的审核（`audited_only_what_was_audited`），内容改成没审过的字节之后不显示为已审（`changed_content_is_never_shown_audited`）；取审核失败不改变书架（`failed_fetches_change_nothing`），也拦不住上架（`a_failed_fetch_never_blocks_an_install`，D19）。
- `spec/Library/Install.lean`：自带的每一件 skill 至多被放上书架一次（`a_builtin_is_placed_at_most_once`），成形之后被 User 拿下的一件不再回来（`a_removed_builtin_is_not_put_back`，D20）。
- `spec/Governed.lean`：三份治理文件在一切写域之外（`the_governed_documents_are_out_of_every_write_domain`）。
- `spec/Vocation.lean`：规划的恰是 City Hall（`only_the_hall_plans`）。

每个模型都带一个可实现的正常路径（一栋建得起来的普通楼、一栋列出网域名的普通楼、一次落下的保存、城那一层照读的表），所以这些保证不是从一个无法满足的前提推出来的。生产实现与模型的对应由 §16 列出的 Rust 测试检查；一条 Lean 定理证明的是模型，不是 Rust。
-/

/-! ## 3 假设与歧义

「Resident 住哪」取**地址即目录**：`<city>/<addr>/URBANITE.md`。Building 模板实例化后若改变目录形状，改的是 `urbanite_path` 一处。

**书架文档由页面写入（`PutShelved`）尚未实现，规则已定**：页面写的书架文档只经 `library::install`（§8-28，上架唯一的门），作为单文档包安装；写进已安装的包时生成新版本——暂存后整体替换（§8-27），不在原地改；每次写入在账本记一行 `skill_shelved`（kernel D23，`source = Page`；这个种类已在 kernel 的种类表里，今天只有新城成形放自带 skill 时写它）。wire 的 `PutShelved` 分支此刻仍答 `not_built`，客户端没有控件。

**升级后的模板过期检查尚未实现，规则已定**：`init` 布置的城文件（`Sprawling/city/templates/` 下的模板，`City.md` 在内）带上布置时所用模板的标记（模板内容哈希）；新二进制打开旧城的路径上挂一个检查，标记与二进制所带模板不符即如实说出哪份文件过期，并给出更新命令。标记与检查的挂点都还没有代码。

**`kernel::LayeredValue::resolve` 在这里有一份 Lean 读法**：kernel 的规格把「居民格、楼格、城格依次」写成 `Sprawling/kernel/spec/Config.lean` 里的散文，没有它的模型，所以 `spec/ConfigLayers/Ladder.lean` 定义了 `LayeredValue.resolve` 来陈述梯子的性质。它是那句散文的读法，不是第二条规则；kernel 的 `Config` 分部长出模型的那一次改动里，这个定义搬过去，梯子的分部改为 import 它。

模型自己的假设写在各分部的定理假设里，不写成公理：受保护的名字是参数 `protected_name`，它的唯一的家是 `kernel::address`（kernel D8）；`kept_rules_answer_what_a_read_would` 假设同一个戳读出同一份规则，这就是 D3 的重开参数；段的字符级文法、TOML 的文法与 serde 的拒词在模型之外，由 `Address::parse` 的判例表与各模块的测试守住。
-/

/-! ## 4 现状分析

二十四个顶层模块（§1）。生产消费者是 `Sprawling/app` 与 `Sprawling/accounting`：装配层在派活时读身份、规则与配置梯子，在建楼、开房间、写会话时调本 crate 的写面；`city_tool`、`rules_tool`、`neighbours_tool` 注册进 bench。
-/

/-! ## 5 权威信源

「空间、身份、历史」的语义（Resident 是身份、活跃 Run 才是开销；一个地址决定三件事）；`Sprawling/city/templates/URBANITE.md`（这份文件长什么样）；`architecture.toml` 里 city 那些条目。地址、保留子树与布局的模型是 kernel 的（`Sprawling/kernel/spec/Address.lean`、`Sprawling/kernel/spec/Layout.lean`），本 crate 的分部 import 它们而不重述。
-/

/-! ## 6 命名统一

Identity（两态）｜Resident｜Ephemeral｜Dossier｜URBANITE.md。**不引入「persona」「角色」「档案」**——概念名一律英文原词，一个概念一个名字。

Lean 里的名字与 Rust 的对应：

- `City.ConfigLayers.Ladder` 的 `Layer`／`Layer.ALL`／`read`／`tagged`／`resolve` ↔ Rust 的 `Layer`、`Layer::ALL`、`Ladder::read`、`Ladder::tagged`、`Ladder::resolve`。`LayerFile` 的 `city`、`at`、`parse`、`read` 与 Rust 同名；`parse` 参数 `contents`、`confined`、`tooNear` 分别是 `ConfigLayer::parse`、`ConfigLayer::confined`、`refuse::too_near`。`Confined`／`Confined.nearest`／`reaches` ↔ `refuse::Confined` 的类型和 `nearest`、`reached_from`，`Layer.depth` 对应 `Layer` 派生的 `Ord`。`settledHarness` ↔ `settled_harness`，`LayeredValue` ↔ `kernel::LayeredValue`。
- `City.ConfigLayers.change`／`land` ↔ `config_layers::write::change_at` 与它之后盘上的那份文件。候选判定与替换同样适用于 `migrate_mcp`。
- `City.ConfigLayers.Search.Configuration`／`supplier` ↔ `SearchConfiguration`（kernel 的 `config::search`）与 `config_layers::search::search_supplier`。
- `City.Building.of`／`holds`／`create`／`head` ↔ `Building::of`、`Building::holds`、`building::create`，`head` 是 `of` 取首段的那一步；`removed` ↔ `building::removal` 的落点。
- `City.Policy.evaluate`／`writeDomain`／`load` ↔ `policy::evaluate`、`BuildingRules::write_domain`、`RulesCache::load`；`Written`、`Granted`、`DomainReach`、`BuildingRules` 与 Rust 同名。
- `City.Document.revise`／`againstBase` ↔ `document::revise`、`edit_against`。
- `City.Library.scan`／`shelve` ↔ `Library::scan` 与 `reading::shelve`、`shelve_external` 的插入。
- `City.Governed.Governed`／`place` ↔ `Governed` 与 `Governed::path`；`City.Vocation.vocation_of` ↔ `vocation_of`。
-/

/-! ## 7 模块边界

**三件邻居的活，及它们各自的主人**（写「X 归 Y」而非「不做 X」）：

- 落盘与历史归 `storage`：本模块**读** `URBANITE.md`，写入与备份归 storage 与 checkpoint。
- Building 规则（confidential、写域、阅览室准入）归 `city::policy`：本模块只答「谁」，不答「他能做什么」。
- 身份的**呈现**归客户端（`RefRain/`）：Dossier 是数值，界面怎么画它是客户端的事。

workspace 内只依赖 `kernel`（`architecture.toml` 的 `[topology.crates]`），规格也只 import kernel 的分部与本 crate 的分部。
-/

/-! ## 8 接口先行

每一节的接口写在规定它的模块的分部里。标签照旧，按标签找分部：

| 标签 | 分部 |
|---|---|
| 8-1 | `Sprawling/city/spec/Resident.lean` |
| 8-2 | `Sprawling/city/spec/Policy.lean` |
| 8-2b | `Sprawling/city/spec/RulesTool.lean` |
| 8-36 | `Sprawling/city/spec/RulesTool.lean` |
| 8-3 | `Sprawling/city/spec/Building.lean` |
| 8-4 | `Sprawling/city/spec/ConfigLayers.lean` |
| 8-4b | `Sprawling/city/spec/ConfigLayers.lean` |
| 8-4c | `Sprawling/city/spec/ConfigLayers.lean` |
| 8-4g | `Sprawling/city/spec/ConfigLayers.lean` |
| 8-5 | `Sprawling/city/spec/SpineFiles.lean` |
| 8-6 | `Sprawling/city/spec/Schedule.lean` |
| 8-7 | `Sprawling/city/spec/Watch.lean` |
| 8-8 | `Sprawling/city/spec/Library.lean` |
| 8-9 | `Sprawling/city/spec/Archive.lean` |
| 8-10 | `Sprawling/city/spec/Wizard.lean` |
| 8-11 | `Sprawling/city/spec/Policy.lean` |
| 8-12 | `Sprawling/city/spec/Library.lean` |
| 8-12b | `Sprawling/city/spec/Library.lean` |
| 8-13 | `Sprawling/city/spec/Room.lean` |
| 8-14 | `Sprawling/city/spec/ConfigLayers.lean` |
| 8-14b | `Sprawling/city/spec/Session.lean` |
| 8-15 | `Sprawling/city/spec/Neighbourhood.lean` |
| 8-15b | `Sprawling/city/spec/NeighboursTool.lean` |
| 8-20 | `Sprawling/city/spec/Building.lean` |
| 8-21 | `Sprawling/city/spec/Gitignore.lean` |
| 8-22 | `Sprawling/city/spec/Vocation.lean` |
| 8-23 | `Sprawling/city/spec/CityTool.lean` |
| 8-24 | `Sprawling/city/spec/SpineFiles.lean` |
| 8-24b | `Sprawling/city/spec/Governed.lean` |
| 8-25 | `Sprawling/city/spec/Policy.lean` |
| 8-26 | `Sprawling/city/spec/Policy.lean` |
| 8-27 | `Sprawling/city/spec/Document.lean` |
| 8-28 | `Sprawling/city/spec/Library/Install.lean` |
| 8-28b | `Sprawling/city/spec/Library/Audit.lean` |
| 8-28c | `Sprawling/city/spec/Library/Install.lean` |
| 8-29 | `Sprawling/city/spec/Check.lean` |
| 8-30 | `Sprawling/city/spec/History.lean` |
| 8-31 | `Sprawling/city/spec/ConfigLayers.lean` |
| 8-32 | `Sprawling/city/spec/Policy.lean` |
| 8-33 | `Sprawling/city/spec/Identity.lean` |
| 8-34 | `Sprawling/city/spec/Policy.lean` |
| 8-39 | `Sprawling/city/spec/ConfigLayers/Remote.lean` |
| 8-40 | `Sprawling/city/spec/Document.lean` |
| 8-41 | `Sprawling/city/spec/SpineFiles.lean` |
| 8-42 | `Sprawling/city/spec/Format.lean` |
| 8-43 | `Sprawling/city/spec/SpineFiles.lean` |
| 8-44 | `Sprawling/city/spec/SpineFiles.lean` |

`spec/ConfigLayers/Ladder.lean` 没有标签：它是 §8-4 那条梯子的模型。`spec/SpineFiles.lean` 末尾的「模板的写法」一节讲 `Sprawling/city/templates/` 下每份模板的格式，同样没有标签。

**门面上换名**：`lib.rs` 按能力组织，不按文件组织，所以一个函数对外的名字可能与它所在模块里的名字不同（`config_layers::load` 对外是 `city::load_config`，`room::open` 对外是 `city::open_room`）；每一处换名写在规定它的那一节里。
-/

/-! D4 没有生产调用者的公开面不留

**决定**：本 crate 的每个公开函数都有一个生产调用者。所以没有单写强度的门（派活与会话都经 `write_session` 写强度），也没有搬家的判定（全仓没有一个动作会搬家）。

**理由**：一个只有测试在调的公开函数，是一条没有人在生产里执行的规则：它的测试证明的是一段不会跑的代码，而它的签名让读者以为那扇门是开的。单写强度的门还会让「强度写在哪一张表里」有第二个写者，与 `write_session` 各自拼 `[model] effort`。

**被否**：为将来的功能先立判定——搬家真的上线时，判定连同它的四条规矩（不是改名、历史留在原址、不落楼根、不碰保留子树）从 git 取回，那时它有第一个调用者，也就有第一个能判它对不对的测试。

**重开参数**：出现一个会搬家的动作，或一个没有会话记录却要写强度的生产调用点。
-/

/-! ## 9 工作流程

装配层派活（`accounting::worker::workbench::standing`；唤醒时 `accounting::worker::waking`）→ `Identity::load(city_root, addr)` → `segment_bytes()` 进 `FrozenPrefix` 的 resident 槽 → `who()` 成为 Ledger 的 actor。
-/

/-! ## 10 实现逻辑

纯 std：一次 `fs::read` 与一次 `B3Hash::digest`。`urbanite_path` 按地址分段 push，故不做字符串拼接，Windows 上也无分隔符问题。

### 选中与落选的设计

**A（选中）：`Identity` 两态枚举**。调用方拿到的东西自己会说自己是谁，段字节由它给出。
**B（落选）：`Option<Resident>`**。少一个类型，但每个调用方都要自己决定「None 时该给 prefix 什么」——那是一条散落在每个调用点的策略，且第一个忘记写的人会得到一个空的 resident 段。翻案条件：出现第三种身份（例如代表某人的临时身份），届时枚举照常扩，Option 则无法扩。

**安装的决定与动作（`library::install`，`Sprawling/city/spec/Library/Install.lean` §8-28）**

**A（选中）：`plan_install` → `PlannedInstall::apply` 拆两步，`install` 是两者的合成。** 全部拒绝发生在决定里，动作只能从决定里拿到（`storage::worktree` 的 `plan_merge` 同形）。TOCTOU 复查问的正是「决定之后、落位之前，世界动了没有」——这道缝不打开，复查就无处可查；批准面也在这道缝上：人按 `PlannedInstall::hash()` 批准一个具体哈希再让它落地。
**B（落选）：单一同步 `install` 四步全吞。** 入口最窄，但「安装中途目录被换」在单扇门内无法被测试模拟，除非往产品代码塞一个测试钩子；而钩子进产品代码正是本仓库明拒的东西。翻案条件：落位改由携带代际计数的文件系统原语完成（复查不再需要人为制造的间隙），届时合成回单扇门。

**配置文件名（`Sprawling/city/spec/ConfigLayers.lean` §8-4）**

**A（选中）：三层同名 `CONFIG.toml`，层级由位置决定**。读者记一个名字；把一份配置放错层是一个**位置**错误，而位置在目录树里看得见。
**B（落选）：每层各起一名**（`CITY.toml`／`BUILDING.toml`／`RESIDENT.toml`）。文件名自带层级信息，代价是三个名字要同时被记住，且放错层变成一个**拼写**错误——拼写错误要靠逐字比对才看得出。翻案条件：出现同一目录下共存两级配置的需求（例如一栋楼的默认与它自己作为房间的默认同处），届时位置不再能区分层级。

### 入窗的字节与它的代价

三层配置入窗零字节：`CONFIG.toml` 改的是请求字段（effort），不是模型读到的文本；新楼的 `RULES.toml` 经 `city::policy` 进判定面，其字节另经 building 段整份入窗——判定与阅读读的是同一串字节。

resident 段是模型每回合都读到的四段之一。`URBANITE.md` 建议 30 行以内：长的描述不会让 Resident 更能干，只会让每个回合更贵——这句话写在模板里，因为模板在场即教学。

邻里名册的常驻代价是一件工具的 disclosure 与 schema，名册本身**不进 prefix**：一栋楼的住户数会长，而每回合都付的字节不该随人口增长。模型读到的常驻新增只有 `status` 的一行 `neighbours: N`——它回答的是「值不值得问」，问出来的详情由工具在需要时交付，与 catalog 对 skill 用的是同一条渐进披露。
-/

/-! ## 11 边界枚举

无文件（→Ephemeral）｜文件存在但无读权限（→报错）｜空文件（→Resident，段为空字节；空描述是作者的选择，不是缺陷）｜地址含多段（`lab/room1`，逐段 push）。
-/

/-! ## 12 错误处理

`E_STORAGE_FATAL`（读不动一个存在的描述）：不可定义掉——文件系统权限是外部世界的事实，而静默降级是被明拒的替代。

`E_INVALID_ARGS`（`[context] second_threshold` 域外）：不可定义掉——值是人写的输入，类型把「构造后非法」定义掉了，「构造时非法」必须留码；钳位是被明拒的替代。

每个模块的拒绝、它的码与恢复语写在规定它的那一节里；失败之后什么保持不变是接口的一部分：`change` 被拒时文件一字不动（§8-4b，`spec/ConfigLayers.lean`），`edit_against` 与 `revise` 的判定拒了文档不动（§8-27、§8-40，`spec/Document.lean`），`create` 被拒的楼不留下任何东西（§8-3），`plan_install` 与 `apply` 之间来源被换时盘上一个字节不动、`register` 不被调用（§8-28）。

决定的条目与它们住的地方：

| 决定 | 标题 | 住处 |
|---|---|---|
| D1 | 定规：一个 run 不改写审判它自己的规则 | `Sprawling/city/spec/RulesTool.lean` |
| D2 | 定规：读界在调用时按目标所在楼现读规则 | `Sprawling/city/spec/Policy.lean` |
| D3 | 定规：一个 run 内按 (mtime, len) 留住他楼的规则 | `Sprawling/city/spec/Policy.lean` |
| D4 | 没有生产调用者的公开面不留 | `Sprawling/city/Spec.lean` |
| D5 | 定规：项目文件夹里的工作文档与对话记录恒不进 git | `Sprawling/city/spec/Gitignore.lean` |
| D6 | 定规：`[resident] harness` 上梯子，会话记录压过它 | `Sprawling/city/spec/ConfigLayers.lean` |
| D8 | 定规：拒词的恢复语归写拒词的那一处 | `Sprawling/city/Spec.lean` |
| D9 | 城外书架上的持有带着扫描读到的正文 | `Sprawling/city/spec/Library.lean` |
| D10 | 写入限制随派活走，不进 `RULES.toml` | `Sprawling/city/spec/Policy.lean` |
| D11 | 身份住在两份治理文档的身份区里，一个 session 在房间那一层冻一版 | `Sprawling/city/spec/Identity.lean` |
| D13 | 治理工具的 scope 用账本上的 scope 文字 | `Sprawling/city/spec/RulesTool.lean` |
| D16 | `[remote]` 只在城那一层，值照写下的读，判在开门时 | `Sprawling/city/spec/ConfigLayers/Remote.lean` |
| D17 | 读-判-换的门把此刻的字节交给判定，判定留在调用方 | `Sprawling/city/spec/Document.lean` |
| D18 | 模板与 `City.md` 住进 city 的包目录，不留在 `docs/` | `Sprawling/city/spec/SpineFiles.lean` |
| D19 | 审核状态从账本与书架摘要读出；审核在落位之后发起，不拦上架 | `Sprawling/city/spec/Library/Audit.lean` |
| D20 | User 加 skill 只经 `InstallSkill` 一扇门，自带的 skill 编进二进制 | `Sprawling/city/spec/Library/Install.lean` |
| D21 | JOB.md 用 `<from>` 写明交活的人，任务与目标转义后放进各自的节 | `Sprawling/city/spec/SpineFiles.lean` |
| D22 | `City.md` 写明哪种形状是 User 的话，信与居民交下的活只带那个居民的身份 | `Sprawling/city/spec/SpineFiles.lean` |
| D23 | `rules` 工具只读：说明不提供它恒拒的操作，也不留写面 | `Sprawling/city/spec/RulesTool.lean` |
| D24 | 房间的封条整张出现：暂存再改名，不用 `create_new` 加写入 | `Sprawling/city/spec/Gitignore.lean` |
| D25 | `[search]` 是三臂的值，`Custom` 不回落到缺省那一家，缺省那一家只在 `config_layers::search` 声明 | `Sprawling/city/spec/ConfigLayers.lean` |
| D26 | MCP url 用 `url::Url` 解析，凭据的名字与值仍由 `kernel::secret` 判 | `Sprawling/city/spec/ConfigLayers.lean` |
| D27 | `egress` 不写是不限主机，写了才判 | `Sprawling/city/spec/Policy.lean` |
| D28 | 配置的版本是文件里的一个数，缺省为 1，阶梯只在需要时改写 | `Sprawling/city/spec/Format.lean` |
| D29 | 默认文本归二进制，与某个已发布版本逐字节相同的副本开城时前移到本构建的默认 | `Sprawling/city/spec/SpineFiles.lean` |
| D30 | City Hall 的纪律分人设之前与人设之后两段，操作说明不留在人设文件里 | `Sprawling/city/spec/SpineFiles.lean` |
| D31 | 楼级 `City.md` 放在楼的保留区，近者替换远者 | `Sprawling/city/spec/SpineFiles.lean` |
| D32 | 人从页面立楼时，目录在不在由城看：在就收编，不在就新建 | `Sprawling/city/spec/Building.lean` |
| D33 | 页面能写的提示文档是 city 的一张名单，整份动作也在 city | `Sprawling/city/spec/SpineFiles.lean` |
| D34 | `[catalog]` 只写在城与楼两级，两级的表各自冻结 | `Sprawling/city/spec/ConfigLayers.lean` |
| D35 | 主机导入跳过名为 `.git` 的真实目录，同名的文件与链接不跳过 | `Sprawling/city/spec/Building.lean` |
| D36 | 每份配置的实际路径和层级共用一个值 | `Sprawling/city/spec/ConfigLayers.lean` |
| D117 | 楼配置的一帧从同一版本构造一个候选 | `Sprawling/city/spec/ConfigLayers.lean` |
-/

/-! D8 定规：拒词的恢复语归写拒词的那一处

**(a) 文件读取补路径，写入判拒保留具体的恢复语。**

**决定**：`LayerFile::read` 给解析拒词补一次实际文件路径，码、action、nearby 与恢复语由 `LayerFile::parse` 给出。检查由 `Finding::path` 提供路径；拒绝候选的写面带目标路径、写错误的码与 action，以及解析拒词的恢复语（§8-4b）。

**理由**：派活、设置页与 `sprawling check` 对同一份配置使用同一个解析器。`two_residents` 在 `[model] name` 与 `[resident] harness` 并存时给出 `/new` 或移除 harness 这两种修复。保留解析器给出的恢复语，调用方就能指出这两条具体的出口。

**被否**：每个入口自己按错误种类挑恢复语。每新增一种拒词，各入口都得跟着补。

**重开参数**：加入没有自带恢复语的配置来源时，须决定在哪一层为它构造恢复语。

**(b) harness 的墙钟上限是楼规的一键，缺省 60 分钟。**

**决定**：`RULES.toml` 的 `harness_minutes` 给一栋楼里每次 harness run 的墙钟上限，缺省 `HARNESS_MINUTES_DEFAULT = 60`，`0` 在解析时拒。

**理由**：上限回答的是「这栋楼肯让一个外来居民占一条 lane 和它的进程吃掉的内存多久」（pool 不设车道数，`Sprawling/app/Spec.lean` D34；新 run 的放行只看可用内存，§8-46-3 的内存闸），与 `review`、`confidential` 同是楼对它的居民立的规矩，而楼规由人写、run 改不了（D1）。放在 `CONFIG.toml` 的 `[resident]` 表里，它会爬城／楼／房间的梯子，一间房自己的那一层就能把上限写大，而那一层是会话写记录的地方。缺省给一个值而不是「不限」：不限时一个卡住的 harness 一直吃着别的 run 放行要看的那份可用内存，直到人发现，60 分钟够一次大的改动做完。

**被否**：①`[resident] minutes` 与 `harness` 并列：见上，房间一层能改楼的上限；②缺省不限、只靠停摆：卡住的 harness 要人来发现。

**重开参数**：放行不再看可用内存（`Sprawling/app/Spec.lean` §8-46-3 的内存闸），于是一个卡住的 harness 挡不住别的 run，或 harness 能在回合中间报告进度、城能分辨「在做事」与「卡住了」时。
-/

/-! ## 13 依赖选型

workspace 内只依赖 `kernel`（拓扑硬约束）。dev 依赖 `tempfile`。外部依赖如下，均在 workspace 钉版（不新增版本权威）。

`toml` 与 `serde`（derive）。理由：三层配置的格式是 TOML，而 `toml` 已被 `xtask` 消费（budgets.toml／lexicon.toml）；解析走 serde derive 加 `deny_unknown_fields`，使「写错的键」在反序列化那一刻失败。手写一个 TOML 子集解析器是可行的另一条路，已落选：它会把一个已有权威的格式变成本库自己的私有变体。

`url`（workspace 钉版）：MCP 与搜索供应方的 url 判定要按 WHATWG URL 标准读出 scheme、userinfo、host 与 percent 解码后的 query 参数（`spec/ConfigLayers.lean` §8-4b，D26）。它已在锁文件里（`reqwest` 之下），许可相同。落选的另一条路是手写切分，理由见 D26。

`cap-std` 与 `cap-fs-ext`（workspace 钉版）：技能包预检要按打开的目录句柄相对地列举与打开（§8-28），标准库只按路径打开。它们是安全 Rust 里的那一层 `openat`；其下的 `cap-primitives` 已在锁文件里（`wasmtime-wasi` 之下），许可相同。落选的另一条路是只收城自己控制的暂存区里的来源：它把「来源是谁的目录」变成一条安装方要遵守的约定，而不是由读法成立。

规格本身只 import 工具链的库、本 crate 的分部与 kernel 的分部（`Sprawling/kernel/spec/Address.lean`、`Sprawling/kernel/spec/Layout.lean`），`architecture.toml` 的 `[topology.crates]` 允许 city 依赖 kernel。
-/

/-! ## 14 硬编码声明

城里每一份文件叫什么、落在哪，权威是 `kernel::layout`：`ARCHIVE_DIR`、`BUILDING_SHELF`、`CONFIG_FILE`、`LIBRARY_DIR`、`URBANITE_FILE` 由本 crate `pub use` 转出而不复述，路径由 `CityLayout` 的十一个方法给出而不逐段 push。`spine_files` 的 `HANDOFF_FILE` 同样只是 `kernel::layout` 那一份的别名；房间的 `JOB.md` 只经 `job_path` 取，文件名留在 `kernel::layout::JOB_FILE` 一处。本 crate 自己定义的文件名只剩没进布局表的那几份：`RULES_FILE`、`DESKTOP_SCOPE_FILE`、`PREFERENCES_FILE`、`SCHEDULE_FILE`、`WATCH_FILE`、`GITIGNORE_FILE` 与 spine 剩下的那一组。

Ephemeral 段文本（私有常量，改它即改一个 Ephemeral 读到的第一句话）。

`PACKAGE_BYTES_LIMIT`（32 MiB，`library::install::precheck::walk`）：一件技能包文件字节的上限，理由见 §8-28。它是产品的界，不是按某一类机器调出来的数：包的字节要在内存里握两份，而技能的本分是文本和小脚本。

`CONFIG_FILE`（三层同名，理由见 §10）；新楼的 `RULES.toml` 字节不写在代码里，而是 `include_str!("../../templates/RULES.toml")`——它的权威是那份模板，路径写错在编译期就会被堵住；`Confidential` 模板对该字串做一处行替换（`confidential = false` → `true`），替换是否真的生效由 `policy::evaluate` 读回来断言。
-/

/-! ## 15 影响面

改身份、规则、配置梯子或书架的公开面，波及 `Sprawling/app` 的装配层（派活、建楼、开房间、写会话）与视图；改 `Sprawling/city/templates/` 下被 `include_str!` 的模板即改新楼与新城的第一批字节；加一件工具即 `ChatRequest.tools` 每回合多一条 disclosure 与一份 schema。
-/

/-! ## 16 测试与约束

三条：身份两态各一条；**段字节跨两次加载稳定**；Dossier 只计本人的 Run 且跨 Run 累加。bin 侧另有一条端到端断言（两次 Dispatch 的 resident 段哈希相同、run 段不同）。

建楼与配置九条：新建的楼被 `policy::load` 读回且 confidential 模板真的锁本地模型池｜二次出生恒拒｜reserved prefix 下建楼恒拒｜房间地址建楼恒拒且拒词指出该建哪栋｜下层配置盖上层｜**同一层写模型又写 harness 即拒，城自己的写路径也写不出这样的文件；房间有会话记录时梯子上的 harness 不生效，`/new` 之后生效**｜不认的键即拒｜**写在 `CONFIG.toml` 里的 effort 出现在真实出线请求体里**（bin 侧端到端，假 provider 录下请求体）｜**`usersbrowser` 的三种值各读回各的形状，`browser` 与它互不影响，confidential 楼写它即拒**。

技能安装六条（`library::install::tests`，CAS 绑定一例在 `Sprawling/app/tests/skill_install.rs`）：装上架的字节与来源一致且扫描读回的 `Holding` 整体相等｜同哈希重装幂等且盘上字节不变｜**plan 与 apply 之间来源目录被换即整体拒收**（盘上无文件、登记零调用）｜经符号链接的包（包目录本身或 `SKILL.md`）恒拒｜同格异哈希占名拒｜跨 section 同名拒。

自带 skill 一条（`accounting::worker::genesis::tests`）：新城成形之后城库的 `shipped` 格恰是包目录 `skills/` 下的每件 skill，二次成形被拒后书架不变（§8-28c）。

审核状态一张轨迹向量表（`library::audit::tests`）：上架、审、改、迟到的旧摘要审核、失败的取，逐行比对 `audit_state` 与 Audit.lean 的 `shown` 在同一条轨迹上的答案（§8-28b）。

读界两条：`kernel::address::tests` 的三类读者矩阵（本楼读本楼、他楼读非机密楼、楼外读机密楼，外加机密楼读自己、规则读不出）逐格判出 `ReadVerdict`，且本楼的读从不调用规则闭包｜bin 侧 `a_run_in_another_building_reads_nothing_of_a_confidential_one`：普通楼里的 run 按路径 `read`、再不带路径 `search` 机密楼里的文件，假 provider 录下的每一份请求体里都没有那份文件的字节，且最后一份带着 `E_GATE_DENIED`。

邻里名册六条：扫到的名册**不含我自己**且有人的与空的各自落在对的臂上｜`## Bring them` 在场时取它、缺席时退回第一段正文且跳过标题与引文｜同一座城扫两次字节相同（`read_dir` 序不得泄漏到答案里）｜`scope=city` 只交出楼名、不交出任何住户｜`.sprawling` 与 archive 目录都不是房间｜**模板仍然带着 `## Bring them` 这一节**（对 `Sprawling/city/templates/URBANITE.md` 的 `include_str!` 断言；模板改名而代码不改，就是一份永远退回正文的名册）。

`lake build Spec` 构建规格（`just check` 经 `just models` 调它），`cargo xtask gates spec` 检查未完成的证明。模型与生产实现由这些 Rust 测试作行为比对：

- 梯子：`config_layers::tests`（下层盖上层、不认的键即拒、写回往返）、`config_layers::ladder::tests`（解析拒词在梯子上带着文件、恢复语照旧）、`config_layers::resident::tests`（同一层两种居民即拒，会话记录压过梯子，`/new` 之后最近的 harness 生效）、`config_layers::remote::tests` 与 `config_layers::shelves` 的测试（城独占的表在楼层即拒）。
- 写配置：`config_layers::write::tests`（写面写出的字节读得回，读者不收的写不落）、`config_layers::session::tests`。
- 检查配置：`check::tests::a_config_is_checked_read_and_written_at_the_layer_that_owns_it` 验证同一设置在房间层由检查、读取与候选写入共同拒绝，在楼根会话按楼层通过。
- 楼：`building::tests`（新建、收编、四种拒）与 `building::removal` 的测试。
- 楼规：`policy::tests`（confidential 四条、缺键即拒、写域）、`policy::cache::tests`（戳不变不读盘、长度变了重读）。
- 文档：`document::tests` 的 `two_writers_of_one_document_do_not_overwrite_each_other`、`a_revision_reads_the_bytes_on_disk_and_holds_the_lock_while_it_decides`。
- 书架：`library::tests`（近的一格替换城库那一件）。
- 职分：`vocation::tests` 的 `city_hall_plans_and_every_other_building_builds`。

没有 Lean 模型的分部，其要求由类型与 `cargo nextest run -p sprawling-city` 的各模块测试守住：身份与 Dossier、身份区、spine 文档与交接表单、日程、watch、技能安装、向导、名册、归档、会话、房间、gitignore、`check`、`history`。
-/

/-! ## 17 文档关系

- ARCHITECTURE.md §11「Specifications in Lean」：本规格的布局；它改了，分部的路径与 `architecture.toml` 里 city 各行的 `spec` 锚点一起重看。ARCHITECTURE.md 模块表的 city 各行讲的是同一组模块。
- `architecture.toml` 的模块图：city 每一行的 `spec` 指向规定它的分部，`cargo xtask gates specalign` 检查锚点在盘上。
- `docs/glossary.md`：本规格用的词（Resident、Neighbourhood 等），`cargo xtask gates lexicon` 检查。
- `Sprawling/city/templates/` 下被实例化的模板：它们与 §8-3、§8-5、§8-41 同期改，因为模板的字节就是新楼与新城的第一批字节。
- kernel 的规格（`Sprawling/kernel/Spec.lean`）：地址与保留子树（§8-2，`Sprawling/kernel/spec/Address.lean`）、布局（`Sprawling/kernel/spec/Layout.lean`）、配置梯子的胜负与冻结（§8-22）、效果层对 `Govern` 的拒（§8-27）。它们改了，这里的 `Building`、`Policy`、`ConfigLayers/Ladder` 三个模型与 §8-2、§8-4 一起重看。
- runtime 的规格（`Sprawling/runtime/Spec.lean` §8-29、§8-30-1）：阅览室怎样把书架上的一件交给 run、模型选的路径怎样过读界；accounting 的规格（`Sprawling/accounting/Spec.lean`）与 sprawling 的规格（`Sprawling/app/Spec.lean`）：装配层怎样调本 crate 的写面。
- 引本规格的其他规格与 rustdoc 写 `Sprawling/city/Spec.lean §8-n` 或 `city D<n>`；本 crate 的 rustdoc 写规定它的分部。一节换了分部，它的标签不变，引用不必改。
-/
