-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Sprawling.city.spec.ConfigLayers.Ladder

/-!
# city::config_layers

规定 `config_layers`、`config_layers::write`、`config_layers::settled`、`config_layers::session`、`config_layers::resident`、`config_layers::mcp`、`config_layers::search`、`config_layers::search::section`、`config_layers::catalog`、`config_layers::context`、`config_layers::cache`、`config_layers::clock`、`config_layers::refuse`（`Sprawling/city/src/` 下同名的文件）。三层配置住哪三个文件、怎么求成一份 `FrozenConfig`、怎么写回去。本文件是 `Sprawling/city/Spec.lean` 的一个分部；下面每一节保留它在 city 规格里的标签 §8-n，别处引作 `Sprawling/city/Spec.lean §8-n`，决定引作 `city D<n>`。
-/

/-!
### 8-4 city::config_layers（形状 1 判定／求值，兼任文件名权威）

```rust
pub use kernel::layout::CONFIG_FILE;               // 文件名的权威在 kernel::layout
pub enum Layer { City, Building, Resident }        // 穷尽三级，与 kernel::LayeredValue 同形
pub fn path(city_root: &Path, addr: &Address, layer: Layer) -> Result<PathBuf, AxError>;
pub struct ConfigLayer { /* model / harness / effort / sandbox / mcp / search / second_threshold / clock_stamp / keep_warm / shelves / naming / remote / agents / catalog —— 私有 */ }
impl ConfigLayer {
    pub fn parse(text: &str) -> Result<ConfigLayer, AxError>;   // 只判字节内容，不带文件位置
    pub fn model(&self) -> Option<&str>;                        // 这一级冻下的模型，照写下的读回
    pub fn effort(&self) -> Option<Effort>;
    pub fn sandbox(&self) -> Option<&SandboxLimits>;   pub fn mcp(&self) -> Option<&[McpServer]>;
    pub fn search(&self) -> Option<&SearchConfiguration>;      // [search] 一节（§8-4c）
    pub fn catalog(&self) -> Option<&ExposureTable>;           // [catalog] 一节（§8-4g）；只有 City 与 Building 级可以
    pub fn second_threshold(&self) -> Option<SecondThreshold>;
    pub fn clock_stamp(&self) -> Option<ClockStampGranularity>;   // §8-31
    pub fn keep_warm(&self) -> Option<KeepWarm>;                  // [cache] 一节
    pub fn naming(&self) -> Option<B3Hash>;                       // 会话冻下的命名版本（Identity 分部）
    pub fn shelves(&self) -> Option<&[String]>;                 // 这一级声明挂载的外部书架目录；只有 City 级可以（§8-8）
    pub fn remote(&self) -> Option<&RemoteRoute>;              // 这一级选的远程门通路；只有 City 级可以（§8-39）
}
pub fn load(city_root: &Path, addr: &Address) -> Result<FrozenConfig, AxError>;
pub fn own_layer(city_root: &Path, addr: &Address) -> Result<ConfigLayer, AxError>;
pub fn settled_effort(city_root: &Path, addr: &Address)
    -> Result<Option<(Effort, Layer)>, AxError>;      // 值连同说出它的那一级
pub fn settled_second(city_root: &Path, addr: &Address)
    -> Result<Option<(SecondThreshold, Layer)>, AxError>;  // 第二道阈值，同上
pub fn settled_harness(city_root: &Path, addr: &Address)
    -> Result<Option<(String, Layer)>, AxError>;       // 房间下一段会话交给哪家 harness，连同点名它的那一级
pub fn write_second_threshold(city_root: &Path, addr: &Address, layer: Layer,
    threshold: SecondThreshold) -> Result<(), AxError>;    // 与 write_session 同一扇门
pub fn keep_warm(city_root: &Path, addr: &Address) -> Result<KeepWarm, AxError>;   // [cache] 爬梯，一层不说即 Off
pub fn freeze_naming(city_root: &Path, addr: &Address, version: B3Hash) -> Result<(), AxError>;   // 写地址自己那一层

// config_layers::ladder（crate 内）
impl Layer {
    pub(crate) const ALL: [Layer; 3];                               // 由远及近；与 Layer 由同一张表 rungs! 声明
    pub(crate) fn file(self, city_root: &Path, addr: &Address) -> Result<PathBuf, AxError>;
}
pub(crate) struct LayerFile { /* 路径与文件实际所处的层级 —— 私有 */ }
impl LayerFile {
    pub(crate) fn city(city_root: &Path) -> Self;
    pub(crate) fn at(city_root: &Path, addr: &Address, requested: Layer) -> Result<Self, AxError>;
    pub(crate) fn path(&self) -> &Path;
    pub(crate) fn parse(&self, text: &str) -> Result<ConfigLayer, AxError>;
    pub(crate) fn read(&self) -> Result<ConfigLayer, AxError>;
}
pub(crate) struct Ladder { /* Vec<(Layer, ConfigLayer)> —— 私有，由远及近 */ }
impl Ladder {
    fn read(city_root: &Path, addr: &Address) -> Result<Ladder, AxError>;
    fn tagged<T>(&self, stated: impl Fn(&ConfigLayer) -> Option<T>) -> LayeredValue<(T, Layer)>;
    fn resolve<T>(&self, stated: impl Fn(&ConfigLayer) -> Option<T>) -> LayeredValue<T>;
}
```

**一条梯子是一个值**：`Ladder::read` 按 `Layer::ALL` 由远及近取 `LayerFile`，实际层级与请求一致才读，每个落点只读一次。`LayerFile::at` 决定实际层级，`tagged` 决定哪一级填 `LayeredValue` 的哪一格，`rungs!` 一次声明 `Layer` 与 `ALL`。今天 `kernel::LayeredValue` 只有三格，所以增加一级时，`kernel::config` 与本模块在同一次改动里走完。

**来源与值一起答**：`settled_effort` 与 `load` 爬同一条梯子，区别只在它把说出这个值的那一级留着而不是丢掉。只被告知结果的设置页说不出「这是这间房自己写的」还是「这是全城都有的」，于是它只能把三份文件各读一遍、把同一条梯子再爬一次——**同一个问题两个答案，就是从第二次爬梯开始的**。谁压过谁仍由 `kernel::LayeredValue::resolve` 判：`tagged` 只负责「哪一级填哪一格」，`resolve` 是 `tagged` 去掉那一级，所以这条映射在本 crate 里只有一处。`None` 是整条梯子什么都没说，也就是这座城有意把强度交给供应方，而不是替人填一档。`settled_second` 是同一条路的第二个值：第二道提醒阈值也说得出是那一级写的。

**写面与读面同源**：`write_second_threshold` 与 `write_session` 走同一扇门（读—改—写整份 `CONFIG.toml`，别人写的键原样保留），收的值已经是 `SecondThreshold`——域在那一个构造点判定过，写面不再判一次；要值的字符串形状或拒因句式，答案在 `kernel::config`。

**`own_layer` 回答「这个地址自己写下了什么」**：城或楼的默认值不算房间的选择记录。`own_layer` 与会话写面都请求 `Layer::Resident` 的落点（§8-14）。地址就是楼时，`LayerFile::at` 把这个请求归到 `Building`，所以楼根会话照读楼层写下的 `[search]` 与 `[catalog]`。楼页也从同一个楼层文件读设置。

**门面上换名**（`lib.rs` 按能力组织，不按文件组织）：`load` 已归 `policy`，故本模块对外是 `city::load_config`；`path` 对外是 `city::config_path`；`building::create` 对外是 `city::create_building`，`created_payload` 对外是 `city::building_created_payload`（名字读起来就是它记的那个事件）。

- **文件名只有一份，层级由位置决定**：City 层住 `<city>/.sprawling/CONFIG.toml`（reserved prefix 内，因此任何 Resident 的写域都永远叠不上它——「Agent 改不了自己的配置」因此是判定而非推理）；Building 层住 `<city>/<building>/.sprawling/CONFIG.toml`；Resident 层住 `<city>/<addr>/.sprawling/CONFIG.toml`（§8-11）。三处同名，读者认一次就认得完。
- **配置生效、检查与提交共享层级判定**：`LayerFile::city` 取城根配置，`LayerFile::at` 以实际落点确定级别。`LayerFile::parse` 解析内容并拒绝超出该级可写范围的表。生效读取、检查与落盘前的候选校验都走本方法；`ConfigLayer::parse` 仍是无位置的公开内容解析。地址就是楼时梯子只保留 City 与 Building 两级。
- **缺文件不是错，读不动才是**（同 `resident`）：未声明即每级 `None`，落到 `kernel::consts_policy` 的缺省；一份存在却读不出的配置报 `E_STORAGE_FATAL`。
- **读拒词带着文件，其余照解析器说的**：`LayerFile::parse` 的拒词不带路径，`LayerFile::read` 补一次实际路径，码、action、nearby 与恢复语照原样交出（D8 (a)）。
- **不认的键即拒**（`deny_unknown_fields`）：静默忽略一个拼错的键，会产生「我设了 effort 而什么也没发生」这个无从诊断的状态。本版读哪些键，由 `ConfigFile` 的字段给出，此处不复述；拒绝文字也不复述这张键表——serde 的报错点名不认识的键、列出该表接受的键，恢复语只从原文里取出报错所在的那张表头（`[model]`、`[[mcp]]`）并说改哪一节。`[clock]` 只受理 `stamp` 一个键（§8-31）；`zones` 仍拒，写它得到的是 serde 点名这个键的那句拒绝而不是一份沉默。
- **梯子不在本模块重建**：下层胜上层由 `kernel::LayeredValue::resolve` 给，冻结由 `kernel::config::freeze` 给；本模块只回答「哪三份文件、怎么读」。一条规则一个权威。
- **effort 属 `FrozenConfig` 而非 `LiveConfig`**：改它会作废 message cache breakpoints，因此改动只影响下一个 Run（理由已写在 `kernel::config`，此处不重述只遵守）。

**`[[mcp]]` 一节**：`CONFIG.toml` 第三节 `[[mcp]]`（表数组）。`label` 解成 `kernel::ServerLabel`，非法即拒并报出是哪一份文件；`kernel::ReservedNamespace` 里的名字也拒（`E_CONFIG_INVALID`，读面与写面同一个 `mcp::validate`），因为 label 是这台服务器每件工具在 catalog 里的命名空间（`Sprawling/runtime/spec/Catalog.lean` §8-60）；其余字段按这台服务器怎么够得到分两组：

- **`command`（非空）＋ `args`（缺省空表）＋ `env`（缺省空表，形如 `env = { API_KEY = "secret:mcp/apps" }`）**——城所在的机器上的一个程序。写成表而不是 `NAME=value` 行的列表：文件里一个名字只出现一次，也没有谁要去切一个人写的字符串。
- **`url`（非空）＋ `headers`（缺省空表，写法同上）＋ `transport`（`"http"`｜`"sse"`，缺省 `"http"`）**——一个地址。`transport` 是闭集而不是自由文本，拼错在写它的地方就被拒，而不是变成一台没人够得到的服务器；缺省取 `http`，因为「发一条消息过去」正是一个 url 的本义。

两组各自成行：`command` 与 `url` 同时出现即拒（读者要去猜），两者都不出现也拒。`command` 一行再写 `transport` 同样拒——命令走它自己的管道，再指一条流就是一行说了两种 transport。两张表的值都可以是 `secret:realm/name` 引用，兑付不在本模块（`Sprawling/app/Spec.lean` §8-4／§8-15）。同一层内标签不得重复；跨 scope 的规则见下面的 `[[mcp_ref]]`。**不在本模块的事**：进程怎么起、起不来怎么办、confidential 楼凭什么拒——那三件全在装配层（`Sprawling/app/Spec.lean` §8-4），本模块只回答「三份文件说了什么」。

**`[[mcp_ref]]`：楼只引用，不复制定义**（kernel D117、city D112）：

```toml
[[mcp_ref]]
label = "docs"
definition = "<server-definition-b3>"       # 旧引用迁移前可缺席
tools = { docs_search = "<tool-definition-b3>" }  # 旧引用迁移前可缺席；空表＝明确不选工具
```

- **定义恰好一个 scope**：`[[mcp]]` 是定义，通常只在城层；楼的 `[[mcp_ref]]` 按 label 选择并携 pin，不携 command、URL、args、env 或 headers。引用集合最靠近可写在楼层，空 `mcp_ref = []` 也算声明并明确一个也不用；最近一级写下引用集合即决定选择。没有引用的旧楼层以本层 `[[mcp]]` 作为旧式选择，没写任何选择的楼沿用城层定义。
- **重名不遮蔽**：同 label 的跨 scope 等值定义在迁移时改成引用；不同定义只有在近层行写 `conflict = true` 时才作为这栋楼自己的定义保留，否则 `E_CONFIG_INVALID`。引用点名一个没有可见定义的 label 同样拒，恢复语指向保留或恢复定义，或删除同 label 的 `[[mcp_ref]]`。
- **迁移**：开城时把等值楼行改写为无 pin 的旧引用；真正不同的楼本地定义保留并显式写 `conflict = true`。`migrate_mcp` 在文档锁内以无位置的 `ConfigLayer::parse` 解读已有楼文件，辨认旧定义，不让它成为生效配置。没有实际迁移时返回 `Ok(false)` 且保留原文字节，楼的错层设置仍可在开城后检查和修复。需要落地的候选必须经目标 `LayerFile::parse`，拒绝保留原文并返回写错误；修复后可重试，成功后再迁移返回 `Ok(false)`。第一次 run 把当时列出的服务器定义与工具填成初始 pin 后，引用不再是旧式。缺 pin 的旧配置是唯一的自动准入路径；已有 pin 后的新工具、改工具或消失工具都按 drift 处理，绝不自动接受。
- **`[skills.pins]`**：Reading Room 的名字到 canonical manifest digest。非空表最靠近可写在楼层，空表算作没有 pin；`[skills] shelves` 仍只在城层，两者可同节而作用域分别判断。旧阅览室第一次 run 把当时解析到的候选填成 pin；之后安装同名新候选不移动 pin。保存目录时经既有 RULES 与 CONFIG 写门一起更新名字、档位和 pin。
- **写面**：`write_mcp_references` 整张替换楼层引用，`write_skill_pins` 整张替换楼层 skill pin；迁移专用的 `migrate_mcp_reference` 与 `migrate_skill_pin` 只填补仍为 `None` 的旧 pin，不覆盖人已经保存的新值。`mcp_ref` 的字段名由 `config_layers::mcp` 一处声明，写行、迁移与拒词都从那里取。普通写和楼级 `migrate_mcp` 都在原文件的文档锁内由目标 `LayerFile::parse` 校验整份候选，成功才替换。拒绝的写保持原文字节与既有写错误的码和 action。

D112 楼的连接器配置只保存引用、位置与 pin，定义默认只在城层。理由：一栋楼想多用或少用一台服务器不该重述传输与凭据引用；城层修改命令后，所有引用它的楼应在下一次 run 使用新定义，同时工具自己的 digest 仍决定哪些内容已获批准。被否：整表上梯复制 `[[mcp]]`，改一处必须逐楼重复，且近层静默遮蔽远层。重开参数：出现独立于楼的第二个定义拥有者时，先扩展 scope 类型与重复判定，不在引用行里塞第二份定义。

**`[sandbox]` 一节**：`CONFIG.toml` 第二节 `[sandbox]`，字段 `shell`（bool，默认 false）、`interpreter`、`arm`、`container`、`env_passthrough`、`trusted`。解析仍是「本版本不读的键即拒」——被写下却什么都不发生是唯一没人能诊断的状态。整节整值上梯，语义住 `Sprawling/kernel/Spec.lean` §8-22，此处不复述。

**`[sandbox.container]`**：可选子表由 `kernel::ContainerLimits` 的 serde 输入权威直接解析，
不另写镜像或额度文法；字段缺席不选择 container。写面通过 `write_sandbox` 原样写回整份
值，`load_config` 冻结同一份值，运行中的配置不重读。限额未知字段、零值、标签镜像均拒。

**`[sandbox]` 的第四个字段**：`env_passthrough`（字符串表，缺省空表），逐项解成 `kernel::EnvVarName`。同一节、同一次整值上梯、同一个解析点拒凭据形状的名字，而“什么叫凭据形状”是 `kernel::secret` 的答案，本模块不重建它。拒绝文字里带着是哪一份文件、哪一个名字，因为一份配置被拒时人手里只有那句话。可读挂载字段已退役。

**`[sandbox]` 的第五个字段**：`trusted`（字符串表，缺省空表），逐项解成 `kernel::ServerLabel`。它答的是「这层楼允许哪一台 connector 服务器去做城里谁都收不回的事」（今天只有运行这座城的机器的桌面），语义与读者住 `kernel::SandboxLimits::trusts`，本节只管它在 TOML 里怎么写、在哪一层写、写错了在解析点怎么拒。与 `env_passthrough` 同形：一名一行、缺省为空、整节整值上梯——收不回的效果按服务器逐台放行，而不是一次放宽给所有人。

**`[context]` 一节**：`CONFIG.toml` 第四节 `[context]`，一个字段 `second_threshold`（整数百分比）——上下文提醒第二道阈值响在哪一格。值的形状与合法域住 `kernel::config::SecondThreshold`（`Sprawling/kernel/Spec.lean` §8-22），提醒怎么响住 `runtime::reminder`，本节只管它在 TOML 里怎么写、在哪一层写、写错时在哪拒。与 `env_passthrough`／`trusted` 逐条同形：整值上梯、Run 起点冻结、解析点拒——31–90 域外的值在解析点由 `SecondThreshold::parse` 拒（`E_INVALID_ARGS`，恢复语带合法域），不钳位、不读后丢。缺省是「没有一层说话」，而「缺席取 `CTX_REMINDER_SECOND_DEFAULT`」只在 `runtime::reminder` 一处判定。

**`[cache]` 一节**：一个字段 `keep_warm`，取 `off` 或 `five_minute`——这一层要不要在提示缓存到期前续期。值的形状与续期判定住 `kernel::keep_warm`（`Sprawling/kernel/spec/KeepWarm.lean` §8-74），本节只管它在 TOML 里怎么写、在哪一层写。拼写由 serde 按闭集读，拼错的词与未知键同样在解析点拒。`city::keep_warm(city_root, addr) -> Result<KeepWarm, AxError>` 爬同一张梯，下层覆盖上层；一层也没说时答 `KeepWarm::Off`——续期是人付钱的请求，默认必须是不发。与 `[context]` 不同，它不进 `FrozenConfig`：续期发生在两次 run 之间。

**`[resident]` 一节**：一个字段 `harness`（字符串），点名这一层以下的房间由哪个 ACP agent 当居民：城 `CONFIG.toml` 里一行 `[[agent]]` 的 `id`（§8-4f），或一个内置条目的词。值照写下的读进来：一个词点名哪个条目，权威是 `agent_protocols::Roster::seat`，本 crate 只见 `kernel`，认不认得由派活路径判（`Sprawling/app/Spec.lean` §8-4e 第 10 条）。空串在解析点拒，与 `[model] name` 走同一条判定：空值什么也没说，写它是笔误。

- **一层只点名一种居民**：同一层既写 `[model] name` 又写 `[resident] harness`，解析即拒（`E_CONFIG_INVALID`），拒词带两个键和各自的值。居民是模型还是 harness，要读者去猜，就是配置写错了。`ConfigLayer` 的字段私有、`parse` 是唯一构造点，所以两键并存的值构造不出来。地址就是楼时，楼层与房间层是同一个文件；人要在这样一个带着会话记录的文件里写 harness，先 `/new` 清掉会话写下的 `[model] name`。
- **harness 爬梯子，`[model] name` 不爬**：`settled_harness` 与 `settled_effort` 爬同一条梯子，下层胜上层，连同说出它的那一级一起答。`[model] name` 仍只是地址自己那一层的会话记录（`own_layer`，§8-14），不参与求值。
- **会话记录压过梯子**：地址自己那一层有 `[model] name` 时，`settled_harness` 答 `None`。这段会话以模型开场，就以模型走完，理由与 `Sprawling/app/Spec.lean` §8-79「会话的形状只选一次」相同。人在楼层或城层写下的 harness，从 `/new` 开的下一段会话起生效。答案针对「一次 run 在这个地址上接着跑」；派活开新房间时，新房间自己那一层是空的，梯子的答案就是它的答案。
- **城自己的写路径写不出两键并存的文件**：见 §8-4b。
-/

/-!
### 8-4b 两个没人写的配置层长出写面

```rust
pub fn write_sandbox(city_root: &Path, addr: &Address, layer: Layer, limits: &SandboxLimits) -> Result<(), AxError>;
pub fn write_mcp(city_root: &Path, addr: &Address, layer: Layer, servers: &[McpServer]) -> Result<(), AxError>;
```

- **与 `write_session` 同一道门**：梯子（城→楼→房间）本就是「一个 Run 被什么治理」的权威，第二个存储就是第二个答案。其余键原样保留，因为可能是人手写的。
- **候选字节必须能从目标文件读回**：普通写面和楼级 MCP 迁移在原文件的文档锁内把改好的整份文本交给目标 `LayerFile::parse`，通过才替换。内容或层级拒绝保留 `E_CONFIG_INVALID`、写 action、目标路径和解析拒词指明的修复，原文件一字不动。已有的合法 TOML 可以通过普通写来移除有误的配置；只有最终候选通过整份校验才允许写入。`McpServer` 的 serde 形状是嵌套的，文件语法则是平的（`label` ＋ `command`/`args`/`env` 或 `url`/`headers`/`transport`），写面照文件语法拼，一条往返测试逐支覆盖三种 transport。`Sse` 一行必写出 `transport = "sse"`，因为缺省是 `http`。
- **空的 `mcp` 表要写出来而不是省略**：省略即继承上一级，而一个人删掉最后一台服务器不是想继承一台。
- **`env` 与 `headers` 逐值判定凭据，落盘之前就拒**：一个值只要不是 `SecretRef::parse` 认得的 `secret:realm/name`，名字命中 `kernel::secret::scan::names_a_credential` 或值命中 `kernel::secret::scan::scan` 即以 `AxCode::ConfigInvalid` 拒，恢复语指向金库。判定在 `write_mcp` 进 `change` 之前逐对做，因此一次被拒的写入一个字节都没落；拒绝文字报出是哪一台服务器、哪一张表、哪一个名字，因为人手里只有那句话。**理由是这份文件进版本库**：楼的 `CONFIG.toml` 由 `city::gitignore` 放行进历史（§8-21），写进去的 key 就在这个项目的每一次克隆里。**判定不重建**：「什么叫凭据」是 `kernel::secret` 的答案，与 `[sandbox] env_passthrough` 走 `EnvVarName::parse` 是同一个权威的两次调用。
- **读面用同一个判定**：`config_layers::mcp` 把一张 `[[mcp]]` 表解成 `McpServer` 之后、交出之前，对每一台调同一个 `validate`（`pub(crate)`，实现只有一处；`write_mcp` 进 `change` 之前调的也是它）。所以手写进 `CONFIG.toml` 的明文 key 在读这份文件时以 `E_CONFIG_INVALID` 拒，读拒词的 subject 带文件路径（D8 (a)）；`secret:realm/name` 引用与不像凭据的字面值读得回来。配置文件会进版本库，因此拒词的恢复语指向金库：把值存进 vault，在原处写它的引用。
- **url 的判定**：`Http` 与 `Sse` 的 `url` 在同一个 `validate` 里判，读写两面一起。用 `url::Url` 解析，scheme 只收 `http`／`https`；带 userinfo（`user:pass@`）、host 为空、query 里有一个参数的名字命中 `names_a_credential` 或值命中 `scan`（都按 percent 解码之后判）、或 url 原文任何一处命中 `scan`（path 里的 key 也算）即拒。拒绝文字只写服务器、原因和参数名，不写 url 本身，因为被拒的 url 正带着一个 key。这一段判定是 `config_layers::mcp` 的 `check_url`，`validate` 与 `[search]` 的解析都调它。不像凭据的 query 与 fragment 照原字节保留，已有配置里的这类 url 照旧读得回来；凭据要走的路是带引用的 header。用 `url::Url` 而不是自己切字符串的理由见 D26。
- **普通写面用 `Change` 表达改动**：`change` 持有 `city::document` 给这份文件的锁，从现有字节做改动、校验和原子替换。两个会话改同一份 `CONFIG.toml` 时，后写的会话从先写已落下的版本开始。`migrate_mcp` 也在这把锁内读楼层、规划迁移并校验候选；没有迁移时原文字节不动。

`write_building_config(city_root: &Path, building: &Building, patch: BuildingConfig<'_>) -> Result<(), AxError>` 提交 `ConfigureBuilding` 带来的楼层设置。`BuildingConfig` 载可缺省的 `catalog`、`sandbox`、`mcp`、`mcp_references`、`skill_pins`、已判过域的 `second_threshold` 和 `reading_room`。缺省保留原值，空补丁无需读写文件。要改阅览室时持有 RULES 锁并在写入前先求出这份候选。CONFIG 的字段在 CONFIG 锁内依现有 `Change` 构造一份候选并经 `LayerFile::parse` 校验。`mcp` 或 `mcp_references` 在场时，配置读取使用的同一解析器按候选的楼层行及城层行求值。引用可由同名的城层定义满足，也可在同一帧明确移除。没有改 MCP 定义或引用的请求仍可独立编辑其他字段。两份候选全部通过才各自原子替换。语义拒绝保留原文；跨文件的存储失败可以发生在另一份文件已替换之后。
-/

/-! D117 楼配置的一帧从同一版本构造一个候选

逐字段写入允许先改目录表，再因无效 MCP 设置拒绝同一帧，且没留下相应的 `building_configured`。每个字段复用自己的 TOML 写法，整份候选交给目标读取规则判定。
只校验请求里显式携带的引用会允许删除其余仍被引用的定义。对 MCP 的任一改动按完整候选求值，让定义和引用可以在同一帧协调更新。
-/

/-!
### 8-4f `[[agent]]`：人加进这座城的 ACP agent（`config_layers::agents`，形状 1 判定）

```rust
pub struct AgentRow {
    pub id: String, pub name: Option<String>, pub command: String, pub args: Vec<String>,
    pub env: Vec<(String, String)>, pub source: AgentRowSource, pub version: Option<String>,
    pub launch_digest: Option<B3Hash>,
}
pub enum AgentRowSource { Registry, Detected, Pasted }      // 文件里写 "registry" | "detected" | "pasted"
pub fn agent_rows(city_root: &Path) -> Result<Vec<AgentRow>, AxError>;   // 城那一级的行；没有就是空表
pub fn write_agent(city_root: &Path, row: &AgentRow) -> Result<(), AxError>;   // 同 id 的行换掉，没有就加在最后
pub fn seat_agent(city_root: &Path, room: &Address, id: &str) -> Result<(), AxError>;   // 房间那一层的 `[resident] harness`
```

- **文法照 `[[mcp]]` 的 stdio 一支**：每行 `id`、`command` 必填，`name`、`args`、`env`、`version`、`launch_digest` 可缺，`source` 必填且是三种拼写之一；不认的键拒（`deny_unknown_fields`）。`env` 是一张表，一名一次；值可以是 `secret:realm/name` 引用，明文凭据在解析时拒，判定与 `[[mcp]]` 的 `env` 是同一个 `vaulted`（§8-4b），拒词点名那一行的 `id` 与那个名字，恒不带值。
- **只写在城那一级**（`Confined::Agents`，`spec/ConfigLayers/Ladder.lean`）：一行 agent 点名这台电脑以人的身份运行的程序，楼或房间加一行，就替它下面的每个房间起了它。楼或房间写它即拒，拒词让人把它挪进城根的 `CONFIG.toml`，与 `[remote]`、`[skills]` 同一条理由。
- **解析时拒**（`E_CONFIG_INVALID`）：`id` 或 `command` 为空；两行同 `id`；`env` 的值是明文凭据；`source` 拼错；`launch_digest` 读不成一个 BLAKE3 摘要。`id` 合不合 agent id 的文法、`launch_digest` 与重算的摘要等不等，归 `agent_protocols`（`AgentId::parse`、`Consented::given`），派活时判：本 crate 只见 `kernel`。
- **`launch_digest` 缺席是人亲手写的行**：那份文件就是人的同意，与 `[[mcp]]`、`[remote]` 相同；写了它的行是同意卡片写下的，之后被改过就在派活时拒（`Sprawling/agent_protocols/Spec.lean` D16）。命令与参数是这台电脑的事实，恒不进账本（`Sprawling/kernel/src/config.rs` 的 `McpServer` 同理）。
- **写面**：同意卡片经 `AddAgent` 写这一行（`Sprawling/app/spec/Serving.lean` 的同意一条）。`write_agent` 只写城那一级，同 `id` 的行整行换掉、别的行原样留下，所以再加一次同一个 agent 是更新它的同意而不是第二行（第二行在解析时就拒）。`seat_agent` 在房间那一层写 `[resident] harness = <id>`，同时去掉这一层的会话记录（`[model] name`、`effort` 与 `[identity]`，与 `Forget` 去掉的相同）：一层不能同时点名模型与 harness，而「添加并在此使用」说的正是这个房间从下一段会话起换成这个 agent。两条都走 `change`，落盘前读回一遍。

### 8-4c `[search]`：网络搜索接哪一家（`config_layers::search`，形状 1 判定／求值）

```rust
pub fn search_supplier(configuration: &SearchConfiguration) -> Result<Option<SearchSupplier>, AxError>;
pub fn default_search_supplier() -> Result<SearchSupplier, AxError>;   // 缺省那一家的唯一声明
pub fn settled_search(city_root: &Path, addr: &Address)
    -> Result<Option<(SearchConfiguration, Layer)>, AxError>;         // 值连同说出它的那一级
pub fn city_search(city_root: &Path) -> Result<Option<SearchConfiguration>, AxError>;   // 只读城那一级
pub fn write_search(city_root: &Path, configuration: &SearchConfiguration) -> Result<(), AxError>;
```

文件里这样写（`choice` 三选一；`selected` 与 `suppliers` 只跟 `"custom"` 出现）：

```toml
[search]
choice = "custom"                # "default" | "custom" | "off"
selected = "brave"
[[search.suppliers]]
id = "brave"
url = "https://search.example/mcp"
remote = "brave_web_search"
query = "query"
count = "count"                  # 可缺；objective 同样可缺
[[search.suppliers.accounts]]
id = "main"
reference = "secret:search/brave.main"
header = "x-api-key"
```

- **求值**：`search_supplier` 是「一个 run 的 `web_search` 接哪一家」的唯一答案。`Default` 答 `default_search_supplier()`，`Custom` 答 `id` 等于 `selected` 的那一家，`Off` 答 `None`（这里不提供 `web_search`）。`Custom` 的答案恒不是缺省那一家，除非人把它列进了 `suppliers` 并选了它；`selected` 在列表里找不到时以 `E_CONFIG_INVALID` 拒，不回落（D25）。冻结的值是 `FrozenConfig.search`（`Sprawling/kernel/spec/Config.lean` §8-22），accounting 在 Run 起点对它调一次本函数（`Sprawling/accounting/spec/Connectors.lean` §8-35）。
- **缺省那一家只在这里声明**：`id = "exa"`，`url = "https://mcp.exa.ai/mcp"`，`remote = "web_search_exa"`，`query = "query"`，`objective = "objective"`，`count = "numResults"`，一个匿名账号 `anonymous`。设置页显示的缺省地址由 `Query::Config` 从这个函数读回，页面与 kernel 都不写第二份。这组参数名的出处见 D25。
- **内容解析时拒**（`E_CONFIG_INVALID`）：`choice` 不是三种拼写之一；`"default"`／`"off"` 带着 `selected` 或 `suppliers`；`"custom"` 缺 `selected`、`suppliers` 为空或 `selected` 不在其中；两家同 `id`；`url` 过不了 `[[mcp]]` 的 url 判定（§8-4b，D26）；`remote` 或 `query` 为空；写了的 `objective`／`count` 为空，或三个参数名里有两个相同；`accounts` 过不了 `ProviderAccount` 的校验（空表、重复 id 或引用、匿名账号带 header）；带引用的账号没写 `header`；任何不认的键。
- **带引用的账号必须写 `header`**：MCP 的 header 值按整个值兑付（一个 `secret:realm/name` 换成整份密文），所以 Key 只能原样放进一个具名 header；`Authorization: Bearer` 要一个兑付者不加的前缀。缺省那一家收 `x-api-key`。重开参数：出现一家只收 Bearer 的供应方。
- **只写在城与楼两级**：`LayerFile::parse` 拒绝房间文件里的 `[search]`（`Sprawling/city/spec/ConfigLayers/Ladder.lean` 的 `Confined.Search`），恢复语指向楼或城的 `CONFIG.toml`。理由：设置页编辑城那一级、只读列出各楼的覆盖，房间那一级的值会治理一个 run 却不出现在页面上；房间的文件又是会话写记录的地方（§8-14）。楼一级整值覆盖城一级，同 `[[mcp]]`。
- **写面**：`write_search` 只写城那一级（设置页只编辑那一级），把值包成 `Change::Search`，先调读面同一个校验，过了才进 `change`，`change` 再复读整份文本（§8-4b）。`Default` 也写出 `choice = "default"`，读回的就是写下的。
- **读回来源**：`settled_search` 与 `settled_effort` 爬同一条梯子，连同说出值的那一级答：在某栋楼（或它的房间）的地址上问，答的是这里被什么治理。没有地址指城根，所以设置页要编辑的城那一级由 `city_search` 单独读：它只读城自己那份 `CONFIG.toml`，与梯子读那一级共用 `LayerFile::read`，一栋楼自己写了 `[search]` 也不会把楼的值当成城的值答出来（`Sprawling/wire/spec/Answer/Config.lean` §8-86）。没有 `[search]` 的旧 `CONFIG.toml` 照旧读得回来，两者都答 `None`，求值为 `Default`。
- **不在本模块的事**：机密楼不提供 `web_search`、账号怎么选、失败怎么恢复、连接怎么复用，都在 `Sprawling/accounting/spec/Connectors.lean` §8-35。本模块只回答文件说了什么、它指哪一家。
-/

/-!
### 8-4g `[catalog]`：一件工具怎样到达这里的 run（`config_layers::catalog`，形状 1 判定）

```rust
pub fn write_catalog(city_root: &Path, building: &Address, table: &ExposureTable) -> Result<(), AxError>; // 楼那一级的整张表
pub fn check_catalog(table: &ExposureTable) -> Result<(), AxError>;   // 读面与写面共用的那一个判定，一帧要写几项时先判它
pub enum CitySetting<'a> { KeepWarm(KeepWarm), Effort(Effort), Catalog(&'a ExposureTable),
                           SkillShelves(&'a [String]) }        // 城那一级经 write_city_setting
```

文件里这样写（值三选一：`"core"` 常驻、`"dormant"` 按需、`"off"` 关）：

```toml
[catalog.tools]
plan = "core"
exec = "dormant"

[catalog.namespaces]
github = "off"

[catalog.skills]
how = "core"
```

- **值的形状与读法不在本模块**：`Exposure`、`ExposureTable` 与两张表的读法（楼的工具键、楼的命名空间键、城的工具键、城的命名空间键依次）住 `kernel::config`（`Sprawling/kernel/Spec.lean` §8-22）；哪两件工具挪不动、表不说时取什么住 `runtime::catalog::exposure`（`Sprawling/runtime/spec/Catalog.lean` §8-60，runtime D111）。本模块只回答文件说了什么、写在哪几级、怎么写回去。
- **两张表各自冻结，不整值上梯**：楼的表没提到的工具仍落到城的表，所以 `load` 把城与楼两级各自那张交给 `freeze`，`FrozenConfig.catalog` 持两张（`CatalogExposure { city, building }`），不是 `LayeredValue::resolve` 取最近的一张。`skills` 同理按 skill 名读楼再读城，缺省 `Dormant`；skill 的 `Core` 注入 pin 版本的完整 `SKILL.md`，`Dormant` 只占一行，`Off` 不进 run（city D113）。
- **内容解析时拒**（`E_CONFIG_INVALID`）：不认的键（`tools`、`namespaces`、`skills` 之外）；值不是三种拼写之一；`tools` 的键不合工具名的文法（`kernel::ToolName::parse`）；`namespaces` 的键不合命名空间的文法（ASCII 小写与数字，`kernel::ServerLabel::parse`，预留命名空间也合这条文法）；`skills` 的键用与书架索引相同的单段名。今天没有哪件工具或 skill 叫这个名字不拒：服务器与候选版本来去，写下的表不该因为它今天没连上就失效。
- **只写在城与楼两级**：`LayerFile::parse` 拒绝房间文件里的 `[catalog]`（`Sprawling/city/spec/ConfigLayers/Ladder.lean` 的 `Confined.Catalog`），恢复语指向楼或城的 `CONFIG.toml`。理由见 D34。
- **写面整张替换**：楼页的能力节一次保存整张表（`Sprawling/wire/Spec.lean` §8-99）。`write_catalog` 写楼那一级，城那一级经 `CitySetting::Catalog`；两者都先过读面同一个 `check`（对外名 `check_catalog`，一帧同时写别的会被拒的项时，调用方在落任何一项之前先用它判），再进 `change`，`change` 落盘前复读整份文本（§8-4b）。空表把 `catalog` 键整个拿掉，这一级回到继承：写一份与上一级相同的值，上一级以后改了这一级也不跟。
- **属于 format 1**：`[catalog]` 与认得 `format` 的第一版同一版发布，不另登记一级 `Rung`（`Sprawling/city/spec/Format.lean` §8-42 的加键规则从下一版起适用）。
-/

/-!
### 8-14 一次会话选一次：模型、思考强度与有效生成配置

```rust
pub struct SessionShape { pub model: String, pub endpoint: Option<String>, pub effort: Option<Effort>,
                          pub generation: Option<FrozenGeneration> }
pub fn write_session(city_root: &Path, addr: &Address, shape: &SessionShape) -> Result<(), AxError>;
impl ConfigLayer { pub fn generation(&self) -> Option<&FrozenGeneration>; }
```

思考强度放在派活按钮旁边，因为一次会话反正只选一次；而会话选定的模型也写进同一份文件，因为供应的 prompt 缓存对着的正是这两个值。

- **一次写下一个会话冻下的整份形状**：`write_session` 落 `[model] name` 与可选 `endpoint`（共同标识完整模型引用；旧记录缺 endpoint 时保留 ID 兼容路径），Forget 同时清除两者，分支从 `run_started.routing.model.endpoint` 恢复端点。人选了强度时落 `[model] effort`。`generation` 在场时再写 `temperature`、`top_p`、`top_k` 的文本、`max_tokens` 的实发整数与 `overrides` 的字符串对；空值省略，空串不读成零。模型总写下（一个模型总在指某个东西），强度只在人说了时写下：缺席不是一个值，而是「让供应方决定」，写出来就是把一个没人做的选择记成记录。
settings-control ModelSection.temperature RefRain/src/views/setup/providers/generation.solid.tsx
settings-control ModelSection.top_p RefRain/src/views/setup/providers/generation.solid.tsx
settings-control ModelSection.top_k RefRain/src/views/setup/providers/generation.solid.tsx
settings-control ModelSection.max_tokens RefRain/src/views/setup/providers/generation.solid.tsx
settings-control ModelSection.overrides RefRain/src/views/setup/providers/generation.solid.tsx

- **旧会话没有这些键**：`generation()` 答 `None` 时保持旧比较路径，不凭当前设置补写历史；一旦当前类型化生成配置与旧的空设置不同，dispatch 拒绝并指向 `/new`。新会话总是写下有效值，`/new` 与 `Forget` 同时移除这些键，分支则从母亲 `run_started.generation` 恢复。
- **写进那一层，而不是另存一份**：选择落到会话自己房间的 `CONFIG.toml`，由已有的 city → building → room 阶梯解析。第二个存处就是第二个答案。
- **这份记录是会话的，不是运行时的设定**：一个 Run 用哪个模型仍由 endpoint book 选，强度仍爬同一条梯子——两者决定会话从哪里开始。房间写下来的只是它当初从哪里开始，所以登记面之后搬了家，是下次派活拒掉的分歧，而不是它默默执行的变更（`Sprawling/app/Spec.lean` §8-79`）。
- **只改 `[model]` 表里的键**：文件里其它键是人写的，读出来、改一个值、写回去，与其余写面同走 §8-4b 的那一条写路径。文件读不动或解析不了就**拒绝**，不覆盖——一份本构建看不懂的配置不是可以随手盖掉的配置。
- **只写 Resident 层**，层级不由调用方给：派活按钮旁边选的强度属于这一次会话的房间。需要按层写强度时，签名要多一个 `Layer` 参数，那是一次公开面变更。
- **落点就是地址自己的 `CONFIG.toml`**，所以这个房间跑的 Run 读得到、改不了自己的档位；地址就是楼时它就是楼自己那份文件，也就是楼根上的会话（§8-4 的 `own_layer`）。
-/

/-!
### 8-31 `[clock]`：一层说结果多久带一次时钟行（`config_layers::clock`，形状 1 判定）

**接口**：`CONFIG.toml` 的 `[clock]` 表，一个键：

```toml
[clock]
stamp = "minute"   # "off" | "minute" | "five_minute" | "hour"
```

值的拼法是 `kernel::ClockStampGranularity` 的 serde 拼法，本模块不另写一份；`ConfigLayer::clock_stamp() -> Option<ClockStampGranularity>` 报这一层说了什么，`load` 用 `ladder.resolve(ConfigLayer::clock_stamp)` 把三级求成 `FrozenConfig.clock_stamp`，谁也没说时落到 `kernel::consts_policy::CLOCK_STAMP_DEFAULT`（`Minute`）。时区梯仍传空的 `LayeredValue`。

**拒什么**：`[clock]` 表 `deny_unknown_fields`。`zones` 与任何别的键、拼不出的值（`"minutes"`）都在解析时拒，走本模块既有的那一种拒法（`refuse::unreadable`）：主体是 serde 点名的键或值与它接受的集合，恢复语是「under `[clock]`, change the value the message names, or take that key out」。

**读者**：粒度只在 `runtime::clock::StampGate` 里起作用（`Sprawling/runtime/Spec.lean` §8-10）；生产的每一跑由装配层按冻结下来的值造一个 `StampGate`（`Sprawling/app/Spec.lean` §8-125）。
-/

/-! D115 `[model]` 同时冻结有效生成配置，仍走同一个读改写门

决定：Session 的实发采样、输出上限与原始 overrides 住在地址自己的 `[model]` 记录里，不另开文件；`write_session` 一次写下，`Forget` 一次移除。浮点继续以文本保存，顶层 `max_tokens` 是实际发送值而不是模型硬上限。

理由：模型编辑器后来改动只能影响新 Session；另一个文件或只存内存都会让重启与分支失去这条边界。被否：每次 dispatch 重读端点当前默认值——那正是会静默移动旧 Session 的做法。 -/

/-! D36 每份配置的实际路径和层级共用一个值

城、楼与房间的配置文件同名，表的合法范围却依位置而定。把路径与实际层级一并构造成 `LayerFile`，检查、运行读取与写候选都经它的 `parse`；楼根上的会话请求归到楼层。仅传路径或仅解析内容会让检查放行房间的 `[search]`；各调用者另外传入层级则要分别处理楼根的双重身份，仍会得到两种结果。
-/

/-! D6 定规：`[resident] harness` 上梯子，会话记录压过它

**决定**：`[resident] harness` 按城／楼／房间的梯子取最近一级（`settled_harness`），`[model] name` 仍只是地址自己那一层的会话记录。同一层两键并存在解析时拒。地址自己那一层有会话记录时，`settled_harness` 答 `None`，梯子上的 harness 从 `/new` 开的下一段会话起生效。`change` 落盘前用目标 `LayerFile::parse` 校验整份候选。

**理由**：房间在派活时才开，人事先只能把 harness 写在楼层或城层，所以它必须上梯子；`[model] name` 是城在会话第一次 run 时写下的记录，别的房间继承它就把一段会话的选择变成了别人的默认。会话记录压过梯子，一段会话就只有一个居民，provider 对这段会话缓存的前缀也不会在中途失效（`Sprawling/app/Spec.lean` §8-79）。写路径复读一次，是因为地址就是楼时楼层与房间层是同一个文件：派活路径若在别处漏了分流，把 `[model] name` 写进点名了 harness 的楼，每个读者都会拒这份文件，整栋楼派不出活；复读让这件事停在写之前，而判定仍只有 `parse` 一处。

**被否**：①梯子上的 harness 压过会话记录：改了楼层下一次派活就换居民，一段会话前后两截的记录说的是两种居民；②把两个键收成一个枚举字段：一个是城写下的记录、只读本层，一个是人写下的设定、爬梯子，合成一个值会暗示两者按同一条规则求值，而私有字段加唯一构造点已经让两键并存的值构造不出来；③写路径只靠派活路径先分流、自己不复读：分流住在另一个 crate，一处疏漏的代价是一整栋楼。

**重开参数**：harness 的会话也要冻下一条房间层的记录时（例如一段 harness 会话要跨 run 续上），房间层的记录要能说 harness，同层互斥与记录优先要一起重议。
-/

/-! D25 `[search]` 是三臂的值，`Custom` 不回落到缺省那一家，缺省那一家只在 `config_layers::search` 声明

**决定**：`SearchConfiguration` 是 `Default`／`Custom { selected, suppliers }`／`Off` 三臂；`Custom` 只接 `selected` 点名的那一家，这一家连不上、`tools/list` 里没有它的远端工具或调用失败时，`web_search` 交回失败的工具结果，不换到缺省那一家，也不换到列表里的另一家。缺省那一家（Exa）的地址、远端工具名与参数映射只在 `default_search_supplier` 写一次，设置页经 `Query::Config` 读它。

**理由**：一次搜索把 run 写下的查询文字交给一个城外的服务。人选了一家，换到另一家就是悄悄换掉了数据的接收方，而且没有一行记录告诉人这件事。`selected` 加 `Off` 让三种意图各有一个拼写：要缺省、要这一家、不要。缺省那一家的参数名照实测写：对 `https://mcp.exa.ai/mcp` 做只读的 `initialize` 与 `tools/list`，服务自报 `exa-search-server` 3.2.1、协议版本 `2025-06-18`；`web_search_exa` 的 `inputSchema` 必填 `query`（string，至少 1 字符）与 `objective`（string，1–4096 字符），可选 `numResults`（number），`additionalProperties` 为 false。所以缺省映射带 `objective`，`web_search` 对这一家把 `objective` 列为必填参数（§8-35）。服务现在也收下不带 `objective` 的 `tools/call` 并给出结果，但这只是它眼下的宽容，不是它写下的契约；映射照 `inputSchema` 写，因为 `judge_mapping` 每次调用前对照的正是它。`accounting` 里按名字运行的 `web_search_reaches_the_default_supplier_live` 走生产的 `web_search` 把这三个参数发给真实的服务，并断言答复是非空且不带 `isError` 的结果；它要外网，所以不在必跑的套件里。

**被否**：①每家一个 `enabled` 开关、取第一个启用的：两家都启用时谁说了算要读者去猜，全都关掉与 `Off` 又是同一件事的两种拼法；②`Custom` 失败时回落到 Exa：见理由，数据接收方被换掉；③把缺省地址写进 kernel 常量或页面：同一个事实两个家，页面那份会在服务地址变化时与实际调用分叉。

**重开参数**：缺省那一家的 `tools/list` 不再列出 `web_search_exa` 或改了这几个参数，`web_search` 的映射校验会在调用前拒（§8-35），上面那条按名字运行的测试也会变红，那时改 `default_search_supplier` 一处；人要求在多家之间按顺序回落时，重开的是本决定的第一条。
-/

/-! D34 `[catalog]` 的人设为城与楼两级，会话另有独立的冻结记录

**决定**：人在城与楼两级编辑 `[catalog]`；`load` 把两级各自的表都冻进 `FrozenConfig.catalog`，一件工具先看楼的表、再看城的表。每个会话第一次 run 另在 `<addr>/.sprawling/CATALOG.toml` 写下当时的两张表、Reading Room 名字、connector 引用与 skill pin；后续 run 读取这份会话记录，`/new` 删除后重新冻结。它不是楼配置梯子上的第三个编辑层，楼根会话也与楼设置分文件。

**理由**：两级各自冻结而不是取最近的一整张，是因为人在楼里只改一两件，其余仍该跟着城走；会话还要保住它开始时的工具列表，所以楼页保存不能改变已经打开的会话。独立的会话文件同时回答冻结与清理，避免把会话记录写进楼根 `CONFIG.toml` 后，`/new` 连楼设置一起删掉。

**被否**：①房间也作为人手编辑层：楼页看不到哪个房间改了什么；②每次 dispatch 都读楼的新表：旧会话会在保存后悄悄换工具；③把会话冻结写进房间 `CONFIG.toml`：楼根同文件会混淆设置与记录。

**重开参数**：provider 能按楼共享不同会话的工具缓存且不需要会话冻结时，可重新评估独立文件的成本。
-/

/-! D114 会话目录由 `CATALOG.toml` 固定，楼保存只影响新会话

**决定**：`catalog_for_session(city_root, addr, rules, config)` 在会话第一次 run 将当前 `CatalogExposure`、Reading Room 名字、`mcp_references` 与 `skill_pins` 写成 `<addr>/.sprawling/CATALOG.toml`，之后覆盖 `FrozenConfig` 的对应字段并回答会话的 Reading Room；文件已存在则不重写，只有首次 legacy 迁移例外：lane 初次看到列表或候选时，把当时采用的 connector/skill pin 同时补进楼配置和这个会话的冻结记录，两个迁移门都只填 `None`，不覆盖已接受的版本，也不添加会话原未选择的项目。`clear_session` 删除它。`Query::Catalog` 对每个当前会话比较这份冻结值与楼当前值的 digest，得到仍用旧选择的 open session 数。

**理由**：这是“保存后旧会话不变、`/new` 得到新选择”的唯一持久边界；进程重启也不能让旧会话悄悄升级。比较整个冻结值而不是最后活动时间，避免旧会话在保存后继续活动时从旧选择计数中消失。

**被否**：按 session 最后一条 Ledger 记录的时间判断——旧会话保存后活动就会被误算成新选择；在内存保留——重启失效；楼保存时改写所有会话——违反冻结。重开参数：需要提供“逐个会话接受新选择”时，在会话文件上增加明确的升级门，而不是由楼保存隐式移动。
-/

/-! D113 skill 复用 `[catalog]` 的三档而不另建 Reading Room 面板或位置字段

**决定**：`[catalog.skills]` 以 skill 名为键，`Core` 把 pin 版本的完整 `SKILL.md` 注入 Resident 段，`Dormant` 在休眠索引占一行并经 `read` 取正文，`Off` 不准入。Reading Room 的名字仍由 `RULES.toml` 列出，pin 在 `[skills.pins]`，三处分别回答“选哪件、哪个版本、以什么位置提供”，目录保存经同一次用户动作更新它们。

**理由**：工具已有三档与 provider cache 边界，skill 另建一套位置和面板会产生两个计量权威；`Off` 仍保留名字与 pin，是为了以后重新打开时不把旧批准变成新工具式的未知项。

**被否**：把完整 skill 做成一件可直接调用的工具——skill 是指导文本与包文件，不是带 input schema 的远程调用；把 Always 只写成工具数组中的一行——无法交付 skill 正文。重开参数：skill 获得独立可执行接口时，另议其工具形状，不改变阅读文本的三档。
-/

/-! D26 MCP url 用 `url::Url` 解析，凭据的名字与值仍由 `kernel::secret` 判

**决定**：§8-4b 的 url 判定用 workspace 钉版的 `url` crate 解析 scheme、userinfo、host 与 query，并按 percent 解码之后把每个 query 参数的名字交给 `names_a_credential`、值交给 `scan`。

**理由**：url 的语法有 percent 编码、`+`、重复的 `?` 与 IPv6 字面量，自己切字符串会漏掉 `%61pi_key=` 这样编码过的参数名，也会把一个正常的 query 当作凭据而拒掉已有的 MCP 设置。「什么叫凭据」已经有 `kernel::secret` 一处答案，这里只缺一个按标准读 url 的解析器。

**被否**：①手写 url 切分：见理由；②一律拒带 query 的 url：许多服务把非凭据的选项放在 query 里，已有配置会无故被拒。

**重开参数**：`url` crate 的解析与 WHATWG URL 标准在本判定用到的部分出现分歧时。
-/

/-!
## 模型：每一次写都先让读者读一遍

`change` 在文档锁里读出整份文件，读不成一份 TOML 文档就拒；改它要改的键；把改好的整份文本交给目标 `LayerFile::parse`，通过才整份换上（§8-4b、D36）。模型中的 `edit` 给出候选，覆盖普通配置改动及已生成候选的楼 MCP 迁移。旧文件作为迁移输入的内容解析与无需迁移的分支由 §8-4 的迁移契约规定。锁与整份换上由 `Sprawling/city/spec/Document.lean` 建模。

* `change` 交出的文本由同一目标的 `LayerFile.read` 读取时一定通过（`a_change_lands_only_what_the_reader_accepts`）。
* 被拒的一次写不动文件（`a_refused_change_leaves_the_file`）。
* 候选仍含该层够不到的表时，整个写动作被拒，原文完整保留（`a_change_that_writes_too_near_leaves_the_file`）。
* 所以一份读者收得下的配置，经过任意多次写之后仍然收得下（`the_layer_on_disk_stays_readable`）：写面不需要另记一份「哪些键不能并存」，读面是文件语法唯一的权威。
-/

namespace City.ConfigLayers

open Ladder

/-- `change` 的拒绝：原文读不成文档，或改完之后读者不收。 -/
inductive Refused where
  | Unreadable
  | ParserRefused
  deriving DecidableEq, Repr

/-- `change_at`：读出原文，改，交给读者，收下才交出要换上的文本。 -/
def change {Text C : Type} (file : LayerFile) (readable : Text → Bool)
    (contents : Text → Except Refusal C) (confined : C → List Confined)
    (tooNear : Confined → Refusal) (edit : Text → Text) (onDisk : Text) : Except Refused Text :=
  if readable onDisk then
    match file.parse contents confined tooNear (edit onDisk) with
    | .ok _ => .ok (edit onDisk)
    | .error _ => .error .ParserRefused
  else .error .Unreadable

/-- 一次写之后盘上的文本：收下的换上，拒了的不动。 -/
def land {Text C : Type} (file : LayerFile) (readable : Text → Bool)
    (contents : Text → Except Refusal C) (confined : C → List Confined)
    (tooNear : Confined → Refusal) (edit : Text → Text) (onDisk : Text) : Text :=
  match change file readable contents confined tooNear edit onDisk with
  | .ok written => written
  | .error _ => onDisk

theorem a_change_lands_only_what_the_reader_accepts {Text C : Type} (file : LayerFile)
    (readable : Text → Bool) (contents : Text → Except Refusal C) (confined : C → List Confined)
    (tooNear : Confined → Refusal) (edit : Text → Text) (onDisk written : Text)
    (landed : change file readable contents confined tooNear edit onDisk = .ok written) :
    ∃ layer, file.read contents confined tooNear written = .ok layer := by
  unfold change at landed
  split at landed
  · split at landed
    next layer accepted =>
      cases landed
      exact ⟨layer, by simp [LayerFile.read, accepted, Except.mapError]⟩
    next _ _ => cases landed
  · cases landed

theorem a_refused_change_leaves_the_file {Text C : Type} (file : LayerFile) (readable : Text → Bool)
    (contents : Text → Except Refusal C) (confined : C → List Confined)
    (tooNear : Confined → Refusal) (edit : Text → Text) (onDisk : Text) (refused : Refused)
    (refusal : change file readable contents confined tooNear edit onDisk = .error refused) :
    land file readable contents confined tooNear edit onDisk = onDisk := by
  simp [land, refusal]

theorem a_change_that_writes_too_near_leaves_the_file {Text C : Type} (file : LayerFile)
    (readable : Text → Bool) (contents : Text → Except Refusal C) (confined : C → List Confined)
    (tooNear : Confined → Refusal) (edit : Text → Text) (onDisk : Text) (layer : C)
    (original : readable onDisk = true) (parsed : contents (edit onDisk) = .ok layer)
    (table : Confined) (writes : table ∈ confined layer) (near : reaches file.rung table = false) :
    change file readable contents confined tooNear edit onDisk = .error .ParserRefused ∧
      land file readable contents confined tooNear edit onDisk = onDisk := by
  obtain ⟨named, _, rejected⟩ :=
    a_table_written_too_near_is_refused file contents confined tooNear (edit onDisk) layer parsed
      table writes near
  have refused : change file readable contents confined tooNear edit onDisk = .error .ParserRefused :=
    by simp [change, original, rejected]
  exact ⟨refused, a_refused_change_leaves_the_file file readable contents confined tooNear edit
    onDisk .ParserRefused refused⟩

theorem the_layer_on_disk_stays_readable {Text C : Type} (file : LayerFile) (readable : Text → Bool)
    (contents : Text → Except Refusal C) (confined : C → List Confined)
    (tooNear : Confined → Refusal) (edits : List (Text → Text)) (onDisk : Text)
    (reads : ∃ layer, file.read contents confined tooNear onDisk = .ok layer) :
    ∃ layer, file.read contents confined tooNear
      (edits.foldl (fun held edit => land file readable contents confined tooNear edit held) onDisk) =
        .ok layer := by
  induction edits generalizing onDisk with
  | nil => exact reads
  | cons edit rest later =>
    apply later
    show ∃ layer, file.read contents confined tooNear
      (land file readable contents confined tooNear edit onDisk) = .ok layer
    cases landed : change file readable contents confined tooNear edit onDisk with
    | ok written =>
      simp only [land, landed]
      exact a_change_lands_only_what_the_reader_accepts file readable contents confined tooNear edit
        onDisk written landed
    | error refused =>
      simp only [land, landed]
      exact reads

end City.ConfigLayers

/-!
## 模型：`Custom` 只接它选的那一家

`search_supplier` 的 Lean 读法（§8-4c，D25）。`S` 是一家供应方，`id` 读出它的名字，`exa` 是 `default_search_supplier` 的那一份声明。

* `Custom` 接到的那一家一定在它自己的列表里、名字就是 `selected`（`a_custom_choice_reaches_only_its_selection`）。
* `selected` 不在列表里时答 `none`，不回落到缺省那一家（`a_custom_choice_never_falls_back`）；解析把这种值拒在文件那一格。
* `selected` 在列表里时一定接得到（`a_listed_selection_is_reached`）。

由它派生的 Rust 检查在 `config_layers::search` 的测试里：缺席读作缺省那一家，`Custom` 只取 `selected` 并在它缺席时拒，`Off` 没有供应方，楼一级覆盖城一级。
-/

namespace City.ConfigLayers.Search

/-- `SearchConfiguration`：要缺省、要这一家、不要。 -/
inductive Configuration (S : Type) where
  | Default
  | Custom (selected : String) (suppliers : List S)
  | Off

/-- `search_supplier`：一个 run 的 `web_search` 接哪一家。 -/
def supplier {S : Type} (id : S → String) (exa : S) : Configuration S → Option S
  | .Default => some exa
  | .Custom selected suppliers => suppliers.find? (fun one => id one == selected)
  | .Off => none

theorem a_custom_choice_reaches_only_its_selection {S : Type} (id : S → String) (exa : S)
    (selected : String) (suppliers : List S) (reached : S)
    (answer : supplier id exa (.Custom selected suppliers) = some reached) :
    reached ∈ suppliers ∧ id reached = selected := by
  simp only [supplier] at answer
  exact ⟨List.mem_of_find?_eq_some answer, by simpa using List.find?_some answer⟩

theorem a_custom_choice_never_falls_back {S : Type} (id : S → String) (exa : S)
    (selected : String) (suppliers : List S) (missing : ∀ one ∈ suppliers, id one ≠ selected) :
    supplier id exa (.Custom selected suppliers) = none := by
  simp only [supplier]
  exact List.find?_eq_none.mpr fun one listed => by simpa using missing one listed

theorem a_listed_selection_is_reached {S : Type} (id : S → String) (exa : S)
    (selected : String) (suppliers : List S) (listed : ∃ one ∈ suppliers, id one = selected) :
    (supplier id exa (.Custom selected suppliers)).isSome := by
  obtain ⟨one, member, named⟩ := listed
  simp only [supplier, List.find?_isSome]
  exact ⟨one, member, by simpa using named⟩

end City.ConfigLayers.Search

/-! 设置覆盖：CONFIG.toml 的字段声明是文法 authority，`xtask wiring` 逐字段要求下面一行。
`settings-control` 指向写这个字段的控件；`settings-reason` 说为什么设置里没有控件。
一个字段在多层出现时，控件写的是它注明的那一层，其余层由同一文件手写。
settings-control ConfigFile.cache RefRain/src/views/settings/city_layer_view.tsx
settings-control ConfigFile.catalog RefRain/src/views/building/catalog.solid.tsx
settings-control CatalogSection.tools RefRain/src/views/building/catalog.solid.tsx
settings-control CatalogSection.namespaces RefRain/src/views/building/catalog.solid.tsx
settings-control CatalogSection.skills RefRain/src/views/building/catalog.solid.tsx
settings-control ConfigFile.mcp_ref RefRain/src/views/building/catalog.solid.tsx
settings-control McpReferenceSection.label RefRain/src/views/building/catalog.solid.tsx
settings-control McpReferenceSection.definition RefRain/src/views/building/catalog.solid.tsx
settings-control McpReferenceSection.tools RefRain/src/views/building/catalog.solid.tsx
settings-control SkillsSection.pins RefRain/src/views/building/catalog.solid.tsx
settings-reason McpSection.conflict 楼本地定义与城层同名而不同，需要人在两份 CONFIG.toml 之间手工确认保留哪一个；目录面板只保存引用，不提供第二个定义编辑面。
settings-reason SessionCatalog.catalog 会话第一次 run 冻结的目录记录，不是 User 另开的一层设置；楼页保存只影响 `/new` 后的会话。
settings-reason SessionCatalog.mcp_references 会话第一次 run 冻结的 connector 引用与 pin，不是 User 另开的一层设置；楼页保存只影响 `/new` 后的会话。
settings-reason SessionCatalog.reading_room 会话第一次 run 冻结的 Reading Room 名字，不是 User 另开的一层设置；楼页保存只影响 `/new` 后的会话。
settings-reason SessionCatalog.skill_pins 会话第一次 run 冻结的 skill pin，不是 User 另开的一层设置；楼页保存只影响 `/new` 后的会话。
settings-control CacheSection.keep_warm RefRain/src/views/settings/city_layer_view.tsx
settings-reason ConfigFile.clock 时钟行多久出一次只改结果里那一行的疏密，不改任何保证；缺省 minute 是 kernel 常量，需要改的人在城或楼的 CONFIG.toml 里写，拼错在解析点拒。
settings-reason ClockSection.stamp 时钟行多久出一次只改结果里那一行的疏密，不改任何保证；缺省 minute 是 kernel 常量，需要改的人在城或楼的 CONFIG.toml 里写，拼错在解析点拒。
settings-control ConfigFile.context RefRain/src/views/settings/context_rung_view.tsx
settings-control ContextSection.second_threshold RefRain/src/views/settings/context_rung_view.tsx
settings-reason ConfigFile.format `format` 说这份文件按哪一版的文法读，由格式阶梯在开城时写（`Sprawling/city/Spec.lean` §8-42），不是人的设定；人改它只会让文件被拒，或被当成另一版的文件读。
settings-reason ConfigFile.identity 城在会话第一次 run 时写下命名版本，`/new` 拿掉它；这是会话的记录，不是 User 的设定，改它会让会话读到另一套名字。
settings-reason IdentitySection.version 城在会话第一次 run 时写下命名版本，`/new` 拿掉它；这是会话的记录，不是 User 的设定，改它会让会话读到另一套名字。
settings-control ConfigFile.mcp RefRain/src/views/mcp.solid.tsx
settings-control McpSection.label RefRain/src/views/mcp/by_command.solid.tsx
settings-control McpSection.command RefRain/src/views/mcp/by_command.solid.tsx
settings-control McpSection.args RefRain/src/views/mcp/by_command.solid.tsx
settings-control McpSection.env RefRain/src/views/mcp/by_command.solid.tsx
settings-control McpSection.url RefRain/src/views/mcp/by_url.solid.tsx
settings-control McpSection.headers RefRain/src/views/mcp/by_url.solid.tsx
settings-control McpSection.transport RefRain/src/views/mcp/by_url.solid.tsx
settings-reason ConfigFile.model `[model] name` 是城在会话第一次 run 时写下的会话记录（`write_session`），模型由会话里的模型选择决定，`/new` 拿掉它；改它会让一段会话中途换居民，所以设置里没有控件。
settings-reason ModelSection.name `[model] name` 是城在会话第一次 run 时写下的会话记录（`write_session`），模型由会话里的模型选择决定，`/new` 拿掉它；改它会让一段会话中途换居民，所以设置里没有控件。
settings-reason ModelSection.endpoint `[model] endpoint` 与 `name` 一起标识会话冻结的模型引用，由 `write_session` 写入、`Forget` 清除；它是会话记录，设置里没有控件。
settings-control ModelSection.effort RefRain/src/views/settings/city_layer_view.tsx
settings-reason ConfigFile.remote 通路点名城所在机器上要执行的程序与参数；一个经远程门连进来的设备若能写它，就能让城在它所在的机器上执行任意程序，所以只在城的 CONFIG.toml 里手写，楼与房间写它即拒。
settings-reason RemoteRoute.H3.certificate 指定公网 TLS 证书的文件路径，证书与私钥由城的操作者配好，在城的 CONFIG.toml 里手写。
settings-reason RemoteRoute.H3.listen 指定对外监听的地址和端口，改变它会改变城的网络暴露面，在城的 CONFIG.toml 里手写。
settings-reason RemoteRoute.H3.private_key 指定公网 TLS 私钥的文件路径，只让城的操作者在 CONFIG.toml 中选择该路径。
settings-reason RemoteRoute.H3.url 固定浏览器持有配对身份的公网源，改变它需要重新配对，在城的 CONFIG.toml 里手写。
settings-reason ConfigFile.agent 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件，只在城的 CONFIG.toml 里写。
settings-reason AgentSection.id 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.name 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.command 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.args 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.env 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.source 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.version 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason AgentSection.launch_digest 一行 agent 点名这台电脑以人的身份运行的程序；它由 ACP 页的同意卡片经 `AddAgent` 写下，同意绑定启动命令的摘要，所以设置里没有逐字段编辑的控件。
settings-reason ConfigFile.resident 选 agent 就是把房间的内容交给它的外部进程（confidential 楼因此拒 harness 派活）；这一步由 User 在 CONFIG.toml 里有意写下，设置页的 harness 组只说明安装与登录。
settings-reason ResidentSection.harness 选 agent 就是把房间的内容交给它的外部进程（confidential 楼因此拒 harness 派活）；这一步由 User 在 CONFIG.toml 里有意写下，设置页的 harness 组只说明安装与登录。
settings-control ConfigFile.sandbox RefRain/src/views/building/sandbox.solid.tsx
settings-control SandboxSection.arm RefRain/src/views/building/sandbox.solid.tsx
settings-control SandboxSection.container RefRain/src/views/building/sandbox.solid.tsx
settings-control SandboxSection.env_passthrough RefRain/src/views/building/sandbox.solid.tsx
settings-control SandboxSection.interpreter RefRain/src/views/building/sandbox.solid.tsx
settings-control SandboxSection.shell RefRain/src/views/building/sandbox.solid.tsx
settings-control SandboxSection.trusted RefRain/src/views/building/sandbox.solid.tsx
settings-control ConfigFile.search RefRain/src/views/setup/search/search_view.tsx
settings-control SearchSection.choice RefRain/src/views/setup/search/search_view.tsx
settings-control SearchSection.selected RefRain/src/views/setup/search/search_view.tsx
settings-control SearchSection.suppliers RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.id RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.url RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.remote RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.query RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.count RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.objective RefRain/src/views/setup/search/search_view.tsx
settings-control SupplierSection.accounts RefRain/src/views/setup/providers/accounts.solid.tsx
settings-control AccountSection.id RefRain/src/views/setup/providers/accounts.solid.tsx
settings-control AccountSection.reference RefRain/src/views/setup/providers/accounts.solid.tsx
settings-control AccountSection.header RefRain/src/views/setup/providers/accounts.solid.tsx
settings-reason ConfigFile.skills `[skills]` 不是单独一个控件写的整节：`shelves` 由技能页写入城层，`pins` 由目录页写入楼层。楼与房间写下 `shelves` 即拒。
settings-control SkillsSection.shelves RefRain/src/views/setup/shelves_view.tsx
-/
