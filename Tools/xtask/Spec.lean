-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Tools.xtask.spec.Ci
import Tools.xtask.spec.Comments
import Tools.xtask.spec.Guard.Wall
import Tools.xtask.spec.Packaged
import Tools.xtask.spec.Report

/-! # xtask 的规格：构建门（gates）

`Tools/xtask/` —— 包 `xtask`（工作区成员，`role = "tool"`，不占产品拓扑）。本规格先于代码存在；
实现不多不少地遵守本文。

本文件是规格的入口，分部在 `spec/` 下，布局见 ARCHITECTURE.md §11「Specifications in Lean」。
能写成定理的性质在分部里证明：一次 `gates` 运行的结论（`spec/Report.lean`）、`guard::wall` 的逐键比对（`spec/Guard/Wall.lean`）、`packaged` 判哪些项进不了
生产（`spec/Packaged.lean`）。本文件的十七节记录其余的要求、理由与决定。

决定写作 `D<n>`，别处引作 `xtask D<n>`；它站在它规定的声明之上，或站在它主题所在的那一节里。
号来自这份规格在 Markdown 时 §12 的编号条目，号不变；D12 空着，不复用。§8 的编号条目保留它们在
Markdown 时的标签 `8-n`，别处引作 `Tools/xtask/Spec.lean §8-n`。
-/

/-! ## 1 需求分解

把 ARCHITECTURE.md、AGENTS.md 与 docs/gates.md 里能由机器判定的规则变成检查。门的名册与次序只住 `gates::GATES`（§7），下表只说每道门判什么，另列几条不是门的命令：

| 单元 | 一句话 |
|---|---|
| header | 每个 `.rs` 与 `.zig` 开头恰是 MPL-2.0 通告三行加版权一行，四行逐字节相等，且整份文件只出现这一次（§14、§8-48） |
| lexicon | Markdown、Rust 源码、Lean 与 `RefRain/src/lang.json` 里的退役词命中即红；退役词表是 `Tools/xtask/lexicon.toml` |
| modmap | 每个包（§8-39，工具包 citysim 在内）目录下的 `src/**/*.rs` 与每个 `.zig`（§8-48）↔ `architecture.toml` 里文件落在这些目录下的条目一一对应，测试模块无条目也可（D40）；状态一致；`owns` 非空；索引文件零逻辑。本门所在的包 xtask 除外，它的模块由本规格 §7 描述（D9） |
| depmap | crate 依赖边 ⊆ `[topology.crates]`；模块方向服从 `[topology.directions]`（§8-33）；`pub trait` 只现于 `[topology].seams` 列出的文件 |
| guard | 唯一一张自己的 lint 表（`Sprawling/desktop/ffi` 的）与根 `[workspace.lints]` 逐键相等，例外只在 `RECORDED`；其余每个成员都继承根表（§8-46）；工作区自己的包在 `[workspace.dependencies]` 里各钉 `=` 加工作区版本（§8-49） |
| residue | 产品根只从 `architecture.toml` 的 `[[product_root]]` 读；`[[legacy_path]]` 在 `status = "retired"` 后不得以根目录或活动配置（toml／yaml／nix／json／sh／ps1／just／justfile／`.github/`）里的路径记号（`crates/` 形，含 `./`）残留；隔离区 `local/` 在遍历时跳过，历史内容按 `CHANGELOG.md` 文件名范围排除（无逐行豁免）；引号标签（如 CI 的 `'client'`）不算路径；`layout = "current"` 的根须在盘且拒绝错误大小写的同级目录（D45）；永久拒绝 `Calyx/src/console/{ui,ui.rs,editor.rs,screen.rs}` 壳实现残留（`Calyx/Spec.lean` D7） |
| wording | 读者拿到的词出自短语表 `RefRain/src/lang.json`：`.tsx` JSX里文本节点与朗读型属性的字面量（`wording::markup`），`.ts` 里拒绝各段的实参（`wording::refusal`，§8-24），去掉插值后不得剩下相邻两个字母；`wording-ok:` 豁免它所在的块里的专名；生成的文件由它的生成器作证 |
| render | `#/gallery` 在真引擎里画出来，量盒子落在哪；性质见 §8-13、§8-14、§8-17、§8-38 与 §8-51 |
| wiring | 城能执行的动词必须从客户端够得到；三个来源零副本（wire crate 在 `command/kind.rs` 里声明的 `enum Command`、`run_command` 的臂、`RefRain/src`），wire 的规格（`Sprawling/wire/Spec.lean` §19-2 的 `def Command.reach`）只提供三者都说不出的那一件事——这个动词该由哪一侧够到 |
| secret | 全仓加夹具扫 secret shape（判定复用 `kernel::secret::scan`，无内联豁免）；只扫人写的文件，生成的锁文件与记录的快照由它们被扫的输入作证（§8-9）；兼查 `Sealed::expose` 调用点白名单 |
| specalign | kernel 枚举 ↔ kernel 的规格逐 variant（读 `Sprawling/kernel/Spec.lean` 与分部里的受限形状，§8-43）：§8-1／§8-4 两张表消费真 enum（`AxCode::ALL`／`EventKind::ALL`）作证，归属、carrier／窗类逐臂同；规格里每一个与 kernel 枚举同名的 `inductive` 与 syn 解出的枚举双向对账（§8-10、§8-43）；模块图每一行的 `spec` 锚点落在盘上，已迁移的包写 Lean 模块名（§8-43） |
| spec | 一个包恰有一份生效规格；散文里点名的 `<名>-SPEC` 在树上；Lean 的 import 纪律；`.lean` 里没有 `sorry`、`admit`、`axiom`；规格引用的仓内路径在盘上；状态机分部里没有定理的数与解析不到的 Rust 路径数只降不升；一个决定号在一份规格里只开一个决定；威胁模型的引用可解析（§8-42） |
| budget | `Tools/xtask/budgets.toml` 里每一行可称重且被 gated 的预算，当场称一次；没有构建产物可称时沉默（`just check` 不构建 release 二进制），壁钟读数只入册不入门 |
| color | 颜色在每个客户端里恰好被命名一次（产地表见 §8-8），且以色域上限的比值表达；扫仓库根，文件自豁免；玻璃按 `--glass-opacity` 盖在最亮的表面上时字仍够层级（§8-51） |
| motion | 过渡的曲线与时长只住客户端的主题（入口 `RefRain/src/theme.css` 与它 import 的部分）：别处的 `cubic-bezier(`、`linear(`、`steps(`、Tailwind 的 `duration-<数字>`、`duration-[`、`ease-[` 与只听系统的 `motion-reduce:`／`motion-safe:` 即红；组件样式表里的时长字面量、`@keyframes` 与动效令牌的声明即红（§8-51） |
| release | 公开树由过滤生成；六条断言：公开树上零脚手架路径、产品文档不得链向或在正文里点名脚手架、任何发布文件不得携家目录路径、不得引用树里没有的文件、不得把一台机器的工作记录写进产品文档、链接的拼法与树上的名字逐字节相等（§8-15） |
| length | 一个 Rust／TypeScript／TSX 源文件至多 500 行（D39）；一个生产函数不得长过 `function_length`、不得多于 `argument_count` 个参数（不含接收者）；两个函数面预算都住 `Tools/xtask/budgets.toml`；函数尺寸与签名以 `syn` 量得；`.zig` 只受函数面、不受文件面与参数面，按 Zig 的词法量（§8-48、D15） |
| comments | 一个新增或变更的 Rust／TypeScript／TSX／Zig／Python／JavaScript／CSS 源文件里，精确的 MPL 文件头之外不得有任何注释；各语言的数据字符串、raw string、template、regex 与 Zig 多行字符串的内容不算注释，Python 的模块／类／函数 docstring 算注释；块注释、JSX 注释表达式、Python `#` 与行尾注释均拒绝（D43）。上一版城市夹具是字节断言，不是源码。全量运行列出未触及旧债，日常与分支检查判变更文件（D44） |
| unsafe | 一个新增或变更的 Rust 源文件不得含真实的 `unsafe` token；注释、字符串与 `unsafe_code` lint 名不算，宏 token 树内的 `unsafe` 照算。全量运行列出未触及旧债，日常与分支检查判变更文件；迁移期间现有 lint 与 guard 仍禁止它向既有 FFI 叶外扩散 |
| npm | `RefRain/` 的依赖面：锁文件在盘且与 `package.json` 逐条同、运行时依赖恰为 `npm::RUNTIME` 那张表、树上每个包的许可证满足分发规则（§8-12） |
| boundary | Rust 检查不得跨进程边界够到本产品；黑箱那一半住 `Tools/adversary/` |
| artifact | 发布出去的那件东西的形状：测试脚手架不得进产品二进制、客户端落点只有一个家（§8-18）、平台与归档命名只有一张表（§8-19）、挂到 tag 上的归档先有构件证明（§8-34） |
| packaged | 可发布的包的生产编译单元里，`include!`、`include_str!`、`include_bytes!` 只指向包目录之内或构建脚本的 `OUT_DIR`（§8-49） |
| unused | 清单里声明、源码里从不点名的依赖（§8-37） |
| proof | 发现的 `#[kani::proof]` 与 `Tools/xtask/proofs.toml` 按包名和 harness 全名相等（D71）；CI 不得点名 harness |
| docnum | 文档里的数字由 `docnum::FACTS` 生成并由 `--write` 回写；区段陈旧、事实未知、标记不闭合各自即红（§8-16） |
| wire-ts | `RefRain/src/wire/` 由 `wire::wire_schema()` 生成：`index.ts` 持常量与再导出，`cNN.ts` 按依赖拓扑分块写出每个具名类型的 Effect `Schema` 与 TS `type`（每块至多 450 行，守 length 的 500 行门），外加 `WIRE_V`、`WIRE_HASH`、`CITY_RUN`（§8-21）与 `BODY_PX`（§8-36）；不带 `--write` 时与盘上每个生成文件逐字节比对，第一处不同的行即红；残留的 `RefRain/src/wire.ts` 亦红 |
| gates（命令） | 不带名字时跑全部门，带名字时只跑点名的那几道（按门表次序）；名字不在门表里即以 `unknown-gate` 退出码 2 拒绝并列出全部门名，不退回「全跑」；`length comments unsafe --files <path>...` 只判点名的文件，空清单判空且不退回全树，其他门配 `--files` 以使用错误拒绝（D44）；聚合报告，任一违规即退出码 1（D2，`spec/Report.lean`） |
| spec（命令） | 在那个包的目录下新建 `Spec.lean` 骨架；名字是包的 lib 名，没有 lib 的包用包名（`just spec`，§8-39、§8-41）。同名的门判树、不写盘（§8-42） |
| members（命令） | 包在哪：`--owning` 答一组路径属于哪些工作区包，`--dir` 答一个包住在哪个目录；`justfile` 用它，不再从路径里推包名（§8-39） |

### 门禁针对的 LLM 失效模式（本包存在的理由）

| 失效模式 | 拦截门 | 机制 |
|---|---|---|
| 顺手新建文件，堆出一个杂物模块 | modmap | 模块表是封闭清单，表外文件即红 |
| 声称完成但状态未翻转 | modmap | 文件存在而状态仍是 `planned` → 红 |
| 逻辑漏进 lib.rs／索引文件 | modmap | 纯索引文件只许注释、属性、mod、use |
| 偷加依赖边、绕过分层 | depmap | 实际边 ⊆ 拓扑表中的边；kernel 恒零内部依赖 |
| 娱乐性抽象（无第二实现的 trait） | depmap | `pub trait` 只许出现在缝清单文件 |
| 悄悄放宽一张 lint 表 | guard | `Sprawling/desktop/ffi/Cargo.toml` 的 `[lints]` 与根 `[workspace.lints]` 逐键相等，例外只在 `RECORDED` 里且各带理由；其余每个成员的 `[lints]` 恰是 `workspace = true`（`spec/Guard/Wall.lean`） |
| 词汇漂移、自造同义词 | lexicon | `Tools/xtask/lexicon.toml` 里的退役词，命中即红 |
| 忘记许可头或版权行 | header | 四行逐字节比对 |
| 定稿屏上有的 `role`／可及名，客户端里丢了 | render | 在真引擎里画出来，从 DOM 上读可及名与地标（§8-13） |
| 中文页面上直接写一句英文（模型的母语泄漏） | wording | 按位置判定：落在文本节点或朗读型属性里的字面量，去掉插值后仍带词即红 |
| stub／todo!／unwrap 蒙混 | （不在本包）workspace lints | clippy deny 已覆盖，本包不重复 |
| 一个函数里塞进整条流程（模型最常见的结构失效） | length | 超过行数预算即红，报出函数名、行数与预算 |
-/

/-! ## 2 验收标准

- 每门在违规夹具上报告非零、在干净仓库上报告零（单测覆盖解析与判定核心）。
- 违规输出恒为三段式：rule｜violation｜alternative，附 `gate` 名与 `file:line`。
- 门自身的夹具测试全绿；本仓既有的 `length`／`comments`／`unsafe` 违规在全量盘点中逐文件列出，不设 baseline 或豁免。日常与分支检查只判变更文件；旧文件可以暂留违规，后续变更一旦触及它，必须把它在这三门下的违规全部清除；其他门不接受这种渐进迁移。`comments` 与 `unsafe` 的变更面预算是零，任何非 MPL 注释或真实 `unsafe` token 都不能作为新债进入。
- 一次运行的退出码取最重的一态，判不动的门不吞掉别的门的结论：`spec/Report.lean` 的
  `a_broken_gate_outranks_a_violation`、`a_broken_gate_drops_no_later_finding`、
  `green_means_every_gate_judged_and_found_nothing`、`the_outcome_ignores_gate_order`；Rust 侧由
  `report::tests::a_broken_gate_outranks_a_violation` 对 `RunOutcome::of` 判同一张表。
- 全部代码过 workspace lints（无 unwrap/expect/panic/索引/切片/裸算术/as）。
-/

/-! ## 3 假设与歧义

- 「注释与标识符扫描」简化为整行子串扫描：中文退役词只会出现在注释与文档，英文退役词不构成合法标识符片段。误伤由 `lexicon-ok:` 行内豁免兜住。
- **guard 判遗留 FFI 自己的 lint 表**（`guard::wall`，D14）。迁移期间这些表只描述未触及旧实现；`xtask unsafe` 对新增与变更文件独立判零，guard 的 `RECORDED` 不再授权新代码。每个工作区成员都继承根 `[workspace.lints]`，只有 FFI 叶子 `Sprawling/desktop/ffi` 写一张自己的：每一次叶子调用要在那一处 `#[expect(unsafe_code)]`，而 `forbid` 在源码里放不开，所以它的 `unsafe_code` 是 `deny`（`Sprawling/desktop/Spec.lean` D14）。除这一行之外那张表是一份**抄件**，而抄件是一个事实的第二个家。**任何判提交的规则都看不见这种漂移**：改一侧不改另一侧不需要任何一枚提交同时碰两边，也不会有任何东西变红。故本门每次运行都逐键比对，不相等即红，除非它在 `RECORDED` 那张表里带着理由；另判其余每个成员的 `[lints]` 恰是 `workspace = true`，因为一个写了自己那张表的成员就站在比对之外。**记下的例外会自清理**：两侧重新相等时，那一行必须划掉，与 `length` 划掉回到预算之内的参数豁免是同一条纪律（`spec/Guard/Wall.lean`）；叶子不再是成员时，`LEAF` 与它的例外一起划掉。**本门只判工作树、不读提交历史**：门变红只有修代码、精确收窄适用域或删门三条出路；任何尾注都不能把例外变成适用域。
- 语境依赖的退役词（如 session 指本城运行时、建筑指项目时）不入 `lexicon.toml`，由评审执行；`lexicon.toml` 内以注释记录此边界。
- **发行件的签名动作未接**（§8-29）：私钥由谁托管、谁签、泄露时怎么处置三项未定；验签侧已落地，无签名件恒拒收。定下托管方式，`just dist` 才能签。
- `spec/Packaged.lean` 把 `cfg` 谓词里 `test` 之外的名字当作彼此独立、可以任取真假的变量；
  `not(…)` 与读不出的写法一律算「可能成立」。这是门的读法本身，不是对 cargo 的假设：门往
  「可能成立」一侧错时只多报一条违规（§8-49、D16）。
-/

/-! ## 4 现状分析

全仓扫描只读文本、不起进程的门在毫秒到百毫秒量级；耗时的是要起外部进程的那几道：`render` 起浏览器，`budget` 称构建产物，`npm` 读锁文件与许可证。`gates` 让每道门各占一条线程（§8-31），故一次全量运行的墙钟时间由最慢的那一道决定。

分部里的三个参照定义各对着一处 Rust：`spec/Report.lean` 的 `RunOutcome.of` 与 `finish_all` 对着
`Tools/xtask/src/report.rs` 的同名项；`spec/Guard/Wall.lean` 的 `judge` 对着
`Tools/xtask/src/guard/wall.rs` 的同名函数；`spec/Packaged.lean` 的 `excludes_production` 对着
`Tools/xtask/src/packaged.rs` 的同名函数。两侧的分支一一对应，模型的证明不是 Rust 实现的证明，
对应由各模块自己的单测守着（§16）。
-/

/-! ## 5 权威信源

AGENTS.md 的「Rust」一节（工程判断与平台调用）、ARCHITECTURE.md §10（硬化规则）、docs/gates.md（门表与门机械的提交纪律）；MPL 头全文（`LICENSE`）；退役词全集（`Tools/xtask/lexicon.toml`）；ARCHITECTURE.md §11（「Specifications in Lean」：Lean 规格的布局与门读它的受限形状）；`architecture.toml`（模块图及拓扑字段契约）；`Tools/xtask/budgets.toml`（每一项预算）；`skills/sdd/SKILL.md`（`spec` 骨架的十七节）。
-/

/-! ## 6 命名统一

gate／Violation／rule／violation／alternative（三段式拒绝的施工侧同构）。模块名与子命令名一致；门名以 `gates::GATES` 里的 `name` 为准，`cargo xtask gates --list` 逐行打印。

分部里的 Lean 名与它对着的 Rust 名拼法相同：`RunOutcome` 的 `Green`、`Refused`、`Broken`，
`finish_all`，`judge`，`excludes_production`。Rust 里没有对应的项时才另起名字
（`Judged`、`KeyVerdict`、`Cfg`、`Build`），它们是模型自己的词。
-/

/-! ## 7 模块边界

判定面一门一文件。门表与门序只住 `gates::GATES` 那张数组，`COUNT` 是它的长度类型参数——数目与清单相隔一个 token，故不可能各说各话。本文只说每道门判什么，不抄一份名册，也不手写门数，因为手写的名册与数组相隔一次代码改动而不是一个 token：要知道跑哪几道，读那张数组或跑 `cargo xtask gates --list`；门数只写在 D2 的受管标记里。

三个不判只做的模块：`main`（分发）｜`report`（Violation 与渲染）｜`walk`（确定性文件遍历）。`source` 也不自成一门：它分别给出 length 的 Rust／TypeScript／TSX 文件面、comments 的扩展语言文件面与 unsafe 的全仓 Rust 文件面，并共用 `--files` 作用域，保证文件门不各写一套路径过滤。其余各文件各自被某一道门调用而不自成一门：`architecture`（拓扑表的唯一读取入口，§8-22）｜`vocabulary`（`lexicon` 用它让退役词指向被定义的词）｜`members`（包在哪、叫什么、是产品还是工具，`cargo metadata` 的唯一读者，被每一道按包取目录的门调用，§8-39）｜`product_roots`（`architecture.toml` 的 `[[product_root]]`／`[[legacy_path]]` 的唯一读者，被 `residue` 与 `release` 调用，并为搬迁提供 `path_of`，D45）｜`spec`（一个 crate 的 Lean 规格：命令新建骨架，同名的门判树，§8-41、§8-42）｜`lean`（把一份 `.lean` 当文本读出门要的几种受限形状，被 `spec`、`specalign`、`wiring` 调用，§8-43）｜`mem`／`sbom`／`repro`／`package`（`just` 的量具与交付物，恒不入 `gates`）｜`acp_catalog`（`cargo xtask acp-catalog`：从 ACP registry 的 CDN 读一次索引，只留城读的字段，连同 `Date` 与 `ETag` 写成 `Sprawling/agent_protocols/catalog/registry.json`；人在发版刷新目录时跑它，恒不入 `gates`，因为碰网络的门会因 CDN 的缘故变红，`Sprawling/agent_protocols/Spec.lean` D13）｜`survey`（一页画出来之后才有的那些事实的判定，被 `render` 调用，§8-26）｜`bundle`（客户端落点这一个事实的读法，被 `render`、`budget` 与 `artifact` 调用，§8-18）｜`platform`（平台与归档命名这一张表，被 `channel` 与 `artifact` 调用，§8-19）｜`attestation`（挂到 tag 上的归档先有构件证明，被 `artifact` 调用，§8-34）。

`secret::nix`（`src/secret/nix.rs`，形状 value）拥有 `NarHashes::classify(rel, bytes) -> NarHashes` 与 `NarHashes::admits(&SecretSpan) -> bool`；私有 span 集只经 canonical JSON 属性分类构造，provider 与整段匹配规则也由它决定，`secret::check` 只询问分类结果（§8-9）。关联缺陷回归在 `src/secret/nix_tests.rs`，经真实 `secret::check` 验证。

**length 门的形状属于 modmap 而不属于自己**：形状列的解析只住 `modmap::shapes`，因为模块表只应有一个读者——字段一变，只有一处要改。同理，`[family.<键>]` 的 `duty` 也只由 `modmap::duties` 读，`docnum` 的 `crate_table` 经它取每个 crate 拥有什么（§8-40）。

**本模块不做什么（否定式两条）**：单独运行门不改任何文件或缓存扫描结果。CI 编排 `ci`（§8-55）另行拥有捕获、排序执行、内容键和编排结果存储，`view` 持有输入副本，`baseline` 比较 Git 对象，`content` 计算键，`suite` 构造动作，`graph` 选择节点，`execute` 执行动作，`store` 保存结果，`diagnostic` 渲染 TOML 修复诊断：临时副本与构建输出不写入源码扫描面。源码生成写盘只发生在带 `--write` 的命令上，且每条只重写它自己生成的那一面——`spec` 只新建不覆盖，`wire-ts` 只写 `RefRain/src/wire/`（并删掉陈旧的单文件 `RefRain/src/wire.ts` 与多余的 `cNN.ts`），`docnum` 只写受管区段两个标记之间的字节。

**secret 门细则**：扫描面是仓内全部文件（含 fixtures 与语料），排除隔离区 `local/` 与 `walk` 跳过的目录（§10 第 1 条）；判定器是 `kernel::secret::scan`（xtask 依赖 kernel，工作区成员不占产品拓扑，合法）；命中只报文件、偏移与长度，恒不回显字节；无内联豁免（豁免口会被注入内容利用）。兼查：产品包（§8-39）`src/**` 内 `.expose(` 的调用点只许出现在 `EXPOSE_WHITELIST` 列出的文件里——定义处与每一个出线前的最后一格，理由逐条写在表旁；命中即红。自测纪律：扫描器自身测试的高熵样本在源码中必须拆段拼接，不留可扫描的完整字面量。

**已复核字面量表**：判定器恒不改——它的活是在入口捕获一切像钥匙的东西，那里误报不要钱；**本门问的是另一个问题**「这里是不是提交了一份凭证」，那里误报要一次构建。故门内持一张 `NOT_CREDENTIALS` 精确字面量表，逐条写明它是谁、为什么不可能是凭证。三条纪律：①**整串精确匹配**——带前缀或后缀的更长 token 仍是命中，故没人能靠戴一个已复核的名字混过去（一条断言钉这件事）；②**表住门里而不是站点上**——注释式豁免是注入内容能写的洞，这张表不是；③表在门机械的路径下，增一条与被判源码分开提交。表里的条目是 Cargo 的分目标 C 编译器变量名（`release.yml` 的 musl job 设它），以及 `desktop/Cargo.toml` 用来选出 Windows 臂 API 面的 `windows` crate feature 名：feature 名由 resolver 读取、自身恒不持值，`Win32` 里的数字与下划线并置才是触发混合字母表规则的原因；只列长度 ≥20 字节的名字，更短的够不着熵侦测器。


D9 **modmap 判每一个包，门自己所在的包除外。**范围是 `members` 列出的全部包（§8-39），减去本门编进去的那个包（`CARGO_PKG_NAME`，与 `boundary` 读同一个事实）。xtask 的模块由本规格 §7 按模块描述，给它的文件另开一张表就是同一份描述的第二个家；其余工具包与产品一样受封闭清单约束，因为它们的文件同样会被顺手新建、同样会忘记翻状态。锚点随之扩大：`specalign` 判 citysim 的 `spec` 列，与判产品的一样（§8-43）。失败的方向是故意的：一个新加的工具包默认受判，第一次提交就看得见一片红，而不是静静少判一个包。被击败的备选：在 citysim 的清单里再写一个 `mapped = true`——同一个包的一个性质分写在 `role` 与 `mapped` 两处；在 `modmap` 里写一张 `MAPPED_TOOLS` 常量表——包的一个性质住进了门里，改包名的那次提交不碰 xtask 也能过编译。

D40 **测试模块不必登记。** 文件名是 `tests.rs` 或 `<名>_tests.rs`、或在 `src/` 下某个 `tests/` 目录里的 `.rs`，盘有表无时不报；这三种拼法就是本仓给 `#[cfg(test)] mod` 起名的方式（`modmap::is_test_module`）。理由：测试模块只在 `cfg(test)` 下编译，不持生产策略，读者从它所测的模块找到它；要它有一行，每个回归测试就先是一次登记，历史上几十个提交只做了这件事，而一个漏登的测试文件从没有让哪个缺陷溜过。已经有一行的测试模块照旧受判（文件不在而状态不是 `planned` 即红），所以表不会点名一个已经没了的文件。被否：①整张表都改为可选——`length` 的 `data` 豁免、`specalign` 的锚点、`spec` 第七条的路径解析与 `docnum` 的 `crate_table` 都读生产模块的行，它们缺了行就判错；②按 `shape = "test"` 认——一个没有行的文件没有形状可读。重开参数：某道门开始读测试模块的行。
-/

/-! ## 8 接口先行

```rust
// 每门同一形状：
pub(crate) fn check(root: &Path) -> Result<Vec<Violation>, XtaskError>;

pub(crate) struct Violation {
    gate: &'static str,      // 哪道门
    location: String,        // path 或 path:line
    rule: String,            // 规则（引 ARCHITECTURE 节号或规格的节号）
    violation: String,       // 违反点
    alternative: String,     // 合规替代
}
```

退出码：0 全绿；1 有违规；2 用法错误或门自身判不动（D1，§12）。一次 `gates` 运行怎样从各门的结论取这一个码，见 `spec/Report.lean`。

本节先是四段不编号的接口（`render`、扫描面、`wording`、命令 `wire-ts`），然后是编号条目，从 8-8 起按号排；8-1 至 8-7 与 8-27 空着，不复用。
-/

/-! ### `render`

**它补的是在引擎外判不出的那一类缺陷：层叠里的冲突在两份源码里都不存在。** 两条各自读起来都对的样式规则可以把一页排出第二条左边，而每一份源码、每一条文本测试都看不出来。`render` 开 `#/gallery` 在真引擎里画出来，量盒子落在哪。

**它断的是性质，不是图片。** 截图对比会被一次字体 hinting 弄红，却放过一个没人拍过的错版面。性质逐条写在 §8-13、§8-14、§8-17 与 §8-38。

**缺客户端产物、缺浏览器、画廊什么都没画，各是一条违规，不是跳过。** `render` 读 `Sprawling/app/web-dist` 里的客户端（§8-18），那份产物由 `just build-web` 生成；浏览器取 Chromium 一族，`SPRAWLING_BROWSER` 可以点名一个。前两条违规各自给出补上所缺之物的办法，第三条把画廊本身点成缺陷，三者从不并成一句。理由：一道找不到对象就沉默的门，给一页没人看过的页面报绿，坏掉的仪器读起来就像通过的产品。
-/

/-! ### 扫描面：构建目录不在里面

`walk::SKIP_DIRS` 持五个名字：`target`、`node_modules`、`.lake`、`.zig-cache`、`web-dist`。
`web-dist` 是 `just build-web` 写进 `Sprawling/app/` 的客户端包（§8-18），bun 的产物，同样被 `.gitignore` 点名。
**一道门为已提交的对象作证**，而构建目录里一个都没有；`.gitignore` 逐个点过它们的名。
对抗性检查器就地编译，一次构建就在源码旁边留下几十个生成文件；
扫进去读出的每一条都是关于生成文件的真命题，而那些文件没有任何读者会收到。
**一道报出满屏生成文件的门等于什么都没报**，因为没有人会读完第一屏。

这张表是「树里有什么」的第二个权威，git 是第一个；它继续做一张表而不去读 `.gitignore`，是因为五个名字值五个 token 而一个解析器值一个解析器。
**这就是它的重新定价参数：哪天这张表需要一行不是构建目录的名字，就去读忽略文件，不要再添一行。**

源码验证图另按 D65 排除仓库根下的 `Calyx/zig-out/`；直接调用的扫描门仍使用本节的规则。

**另一份检出不是这棵树。** `git worktree add` 放在树里的检出根上有一个 `.git`，遍历器遇到根以下任何一个自带 `.git` 条目的目录就整个不进去；名为 `.git` 的条目不论是目录还是文件都不收——worktree 与子模块的 `.git` 是一个写着绝对路径的指针文件，它不是入库对象，`release` 读它就会报一台机器的路径。这条规则按结构判，不按名字判，所以它不是那张表里的一行：检出放在哪个目录下都一样被跳过，而一个非检出的隐藏目录照常被扫。被击败的替代是把某个工具的检出目录名加进表里——它只认一个工具，下一个把检出放在别处的工具又会让 `release` 把别人的检出当成仓库本体。
-/

/-! ### `wording`

**它读的方向与短语表自己那两条断言相反。** 那两条读的都是「视图向表要了什么」：一条要求每一条短语都有视图叫得出名字，另一条禁止视图把表里已有的句子再拼一遍。**一句从不调用 `say` 的字面量不在它们任何一条的视野里**：表不知道它存在，也就没有东西可比。

**依据是位置，不是词表。** 扫全部字符串字面量会去判类名、线上取值、事件名与格式键，全是误报。所以它只留读者被递了一个词的那几个位置：`.tsx` JSX里的**文本节点**与**朗读型属性的值**（`placeholder`、`title`、`alt` 与值为作者文本的那几个 `aria-*`），由 `wording::markup` 读；`.ts` 里一条拒绝的各段实参，由 `wording::refusal` 读（§8-24）。其余全部由**坐在哪里**排除，而不由一张例外名单排除。读法的限与它为什么不读 DOM，见 §8-13。

**去掉城自己的值之后剩下的那部分才是问题。** `{percent}%`、`+{added}` 没有递给读者任何视图写的东西；`{count} waiting` 递了一个英文词。故插值槽与转义先取出，再问剩下的部分里有没有相邻的两个字母。

**专名进不了短语表，所以它必须有一扇门。** 短语表拒绝一条两种语言相同的短语，而 `openai` 在两种语言里就是 `openai`。这些位置用 `wording-ok: <理由>` 豁免**标记所在的那一块**：它自己那一行，以及它下面缩进不浅于它的行，直到某一行缩进变浅为止。规则按缩进而不是按行数写，因为换行位置由格式化器决定：`bun fmt` 会把一个 `placeholder` 属性或一个条目折到深八列的下行，而注释放着不动，所以「本行或上一行」式的豁免会指向一行不再持有它辩护的那个词的地方。写在文件最外层的那一个因此豁免整个模块，这是同一条规则在最外层块上的读法；一个先关掉的块里的标记豁免不了块外的词。一个可见的、带理由的现场标记，比一张没人会去读的 toml 名单诚实。
-/

/-! ### 命令 `wire-ts`：线的 TS 面由 Rust 面生成

**它关掉的门是「手写第二份线」。** `RefRain/` 用 TypeScript 说 `Sprawling/wire` 的语言，而一份手写的线面就是同一形状的第二个权威，它漂了也要到握手之后才被发现。故 TS 面由 Rust 面生成，且生成物入库、门盯着它：`cargo xtask wire-ts --write` 写 `RefRain/src/wire/`（`index.ts` 与分块 `cNN.ts`），`cargo xtask wire-ts` 只比对——盘上每个生成文件与当场生成的文本逐字节不同即红，拒词点名文件与第一处不同的行号并给出 `--write`。生成物由门自己写、由门自己校验。分块是为 length 门（D39）服务：一个巨石文件不能靠豁免过关。

| 文件 | 它回答什么 |
|---|---|
| `Tools/xtask/src/wire_ts.rs` | 命令本身：文本从哪来（`render`：`wire::wire_schema()`＋`WIRE_V`＋`schema_hash()`）、写到哪（`TARGET`）、怎么比（`check`、`first_difference`）、怎么写（`write`） |
| `Tools/xtask/src/wire_ts/emit.rs` | 一份 JSON Schema 文档怎么变成 `RefRain/src/wire/`（`emit`）：`index.ts` 的抬头与常量、`$defs` 按名排序后按依赖拓扑分块输出（`ordered`、`refs_within`、每块 ≤450 行）、一条定义怎么命名与打 brand（`definition`）、以及拒绝长什么样（`Refused`、`refuse`） |
| `Tools/xtask/src/wire_ts/emit/types.rs` | 一个 schema 在 TypeScript 里是什么类型（`denoted`），解码后与编码前两侧（`Side`）：只给递归定义写显式注解用，非递归定义的类型仍由 `typeof X.Type` 推出 |
| `Tools/xtask/src/wire_ts/emit/values.rs` | 一个 schema 怎么变成一个 Effect `Schema` 表达式（`expression`、`typed`、`fields`、`union`、`literals`）与它认得的关键字子集（`KNOWN`）：读 schema 的那一半，与读文档的那一半在 `expression` 处相接 |
| `Tools/xtask/src/wire_ts/tests.rs` | 具名裸 `string` 打上 brand；带 `pattern` 的 `string` 收成 `Schema.isPattern` 检查；外标签枚举成 `Union`；依赖先于引用；子集外关键字被点名拒绝；递归类型经 `Schema.suspend` 接上并带两侧的显式类型；真实文档能发出；第一处不同的行被点名 |

**只认 serde 会产出的那个子集，其余点名拒绝。** 对象（`properties`／`required`／`additionalProperties`）、`string`／`integer`／`number`／`boolean`／`null`、`array`（`items`）与元组（`prefixItems`）、`enum` 字符串表、`const`、`oneOf`／`anyOf`（外标签、内标签、邻标签三种 serde 变体形状都落在这一条上，无需分别特判）、`$ref` 指向 `#/$defs/<名>`、`type: [T, "null"]`、`true`／`false`。`pattern` 译出：`string` 上带 `pattern` 时发 `Schema.String.check(Schema.isPattern(new RegExp(<模式>, "u")))`，`u` 不是可选的——模式里写着 Unicode 属性（`\p{Cc}`、`\p{White_Space}`），不开 `u` 的引擎把 `\p` 读成字母 `p`。**一条语法由 Rust 那一侧的类型拥有，只有生成器把它带过来，客户端才不必自备第二份**：`RefRain/src/core/address.ts` 曾手抄 `kernel::Address::parse` 的语法，那就是这一条存在的理由。`pattern` 不是字符串则点名拒绝，不静默丢弃。`integer` 与 `number` 的 `minimum`／`maximum` 分别译为 Effect 4 的 `Schema.isGreaterThanOrEqualTo`／`Schema.isLessThanOrEqualTo`，非数字约束点名拒绝；可空值先约束其数值分支再包 `Schema.NullOr`，因此 Rust 的 NonZero 输入不会在客户端变成可接收零的整数。独立实测的容器配置零值被客户端接受而被 Rust 拒绝，说明忽略这些约束无法保持同一输入集合，故生成器必须保留它们。`description`／`format`／`minItems`／`maxItems`／`default` 读而不译（`description` 只在顶层定义处作为 JSDoc 发出）。`default` 是 `#[serde(default)]` 字段的注解：字段可缺省这件事由 `required` 一处表达，`Schema.optional` 已据它发出，所以再读 `default` 会造出第二个权威。其它任何关键字（`allOf`、`not`、`patternProperties`……）一律 `Refused`，报出所在类型的路径与关键字——**一个会猜的生成器就是一个会静默产出错类型的生成器**。具名的裸 `string`／`integer`／`number`／`boolean` 即 newtype，打上 `Schema.brand("<名>")`。

**为什么依赖拓扑而不是字母序**：Effect 的 `Schema` 是运行期值，`const B = Schema.Struct({ a: A })` 要求 `A` 已定义；字母序会撞 TDZ。拓扑序内按名字母序断平，故输出确定。

**环（递归类型）由 `Schema.suspend` 接上，两侧的 TS 类型由生成器写出。** 预览的块树（`documents::Block` 里列表项与引用各带自己的块，行内标记套行内标记）是线上第一批递归类型。一个定义能沿 `$ref` 走回自己，它就是递归的（`emit::ordered` 判，环上每一个都算）；拓扑序走到环上已在路上的名字时不再下行，环由运行期的惰性引用闭合。递归定义的值写成 `export const X: Schema.Schema<X, XEncoded> = …`，它引用的递归定义一律写成 `Schema.suspend((): Schema.Schema<T, TEncoded> => T)`；`X` 与 `XEncoded` 两个类型由 `emit::types` 按同一份 schema 逐关键字写出（解码后与编码前两侧，newtype 的 brand 只在解码后一侧），因为 TypeScript 不能从一个引用自己的初值推出类型，Effect 要的正是这条显式注解。拼法照客户端的 lint：对象类型写 `interface`，数组写 `readonly T[]`，键值表写 `Readonly<Record<string, T>>`。非递归定义的输出一字不变。被否决的：①把块树在 Rust 侧摊平成带下标的数组——线上的形状为生成器让路，页面拿到的是一张要自己重建的表；②给递归处写 `Schema.Unknown`——页面读到的是没有类型的值，正是这个生成器要关掉的门。

**依赖**：`wire = { workspace = true, features = ["schema"] }`，工作区那一行关掉缺省 feature——不开 `server`，xtask 不为此拖进 tokio 与 axum；`schemars` 经 wire 的 `schema` feature 到达。xtask 是工作区成员而不占产品拓扑（§7 对 kernel 已用过同一条理由）。
-/

/-! ### 8-8 color：一个客户端，一处颜色产地（形状 6 数据面）

**权威是一句话**：颜色在每个客户端里恰好被命名一次。浏览器客户端的那一处是它的主题：入口 `RefRain/src/theme.css`，加上入口按顺序 `@import "./theme/<部分>.css";` 的各个部分文件（`RefRain/src/theme/`）。主题在哪、按什么顺序读，只由 `Tools/xtask/src/theme.rs` 回答（`ENTRY`、`Theme::read`、`is_theme`）；七条令牌断言读的是 `Theme::inlined()`——入口里每一行 import 换成它点名的那个部分——所以拆成几个文件不改变断言读到的文本。违例报在声明它所判之物的那个部分文件上（`Theme::declaring`）。产地有两处：浏览器客户端的主题（`theme::is_theme`），以及 playback 技能的样式源文件 `skills/playback/src/style.css`——离线页面载不进客户端的样式表，所以它的颜色在自己的 `:root` 块里各命名一次。`skills/playback/template.html` 是该样式的组装输出，只在带有生成横幅时跳过字面量扫描；共享 Bun 检查逐字节比对它与源片段，未标记的页面仍受扫描。「断言读哪份表」与「扫描放过谁」从此是两个答案。

**七条令牌断言读 CSS 自定义属性，不读 Rust 表**。解析面因此是 `--color-*`／`--text-*`／`--font-weight-*` 这一类声明，值取 `oklch(L C H)` 的三个分量。灰阶的 `L` 以千分之一为单位比较（`0.145` 读作 145），与断言里的 `L_FLOOR`／`L_CEILING` 同刻度。

**证明需要的四件事住在被判的那份文件里**。`oklch()` 只留得下解算后的值，而三条断言问的是解算之前的意图：

| 断言问什么 | CSS 里留不下的原因 | 落点 |
|---|---|---|
| 彩色令牌取的是色域上限的**比值**，且全库恰好两种 | `calc(0.151 * var(--chroma))` 是算完的积，90% 这个乘数不在式子里 | `--ratio-<token>` |
| 每个文本令牌够到它**自称**的 APCA 层级 | 层级是对比度结论，不是颜色分量 | `--tier-<token>` |
| 对比按文本可落的**最亮表面**判 | 表面是一条排版约定，不是令牌 | `--surface-ceiling` |
| 读数低于层级多少仍算够到（APCA 公布值的取整） | 余量是判定的容差，不是颜色；门与配色页（`RefRain/src/views/setup/colours.ts`）读同一个数 | `--tier-slack` |

这四组属性不参与层叠——没有任何规则引用它们，浏览器读到即忽略。它们在这里，是因为主题是颜色唯一的家：这三件事若不写在它旁边，门就剩下三条无从判起的断言，而一道找不到输入就变绿的门，正是 §8-13 点名要避的失效。写进 CSS 而非另起一份 TOML，是为了让一个改颜色的人在同一屏里看见他改的值和那个值必须守的比值。

- **一份样式表被读成两块调色板**（`Mode::Dark`／`Mode::Light`）。`reading()` 把 `:root[data-theme="light"]` 那一块切出来，深色读数是剩下的部分，浅色读数是那一块加上剔除了 `--color-` 声明的共用部分；七条断言各对两份读数各跑一遍，违例报告先报是哪一面。**切成文本而不是先解成表**：下游每一个读者本来就读文本，多一层表就是这道门本来要防的那个第二权威。
- RefRain 的文字与玻璃测量读取实际声明的 OKLCH 色，转换到 sRGB 后计算带符号的 APCA Lc（apca-w3 0.1.9 / SA98G）。玻璃先在背景上合成，再以文字、表面为顺序测量。只有层级判定读绝对值。共享样本在 `RefRain/src/theme/apca-vectors.json`，浏览器与 Rust 测试都核对参考结果。阅读画布以主题页面角色派生，Markdown 标记继承 quiet 字色。静态门判这两个角色的来源，浏览器检验亮度端点与中段的实际颜色。
- **色阶按页面命名，不按墨色**：`g0` 永远是页面，`g10` 永远是离页面最远的那一面。断言一因此是「每一档都比前一档更远离页面」，断言二是每个 mode 自己的一对端点。**两对端点不对称是 APCA 的结论而不是口味**：浅底深字被收的费远高于深底浅字，一个在 878 的表面上没有任何墨色能够到 Lc 90，于是浅色页把它的量程花在三个要承载文字的面上，剩下的才给下方的填色。
- **浅色在哪里被选中不归这份样式表管**：`system` 由客户端读 `prefers-color-scheme` 后写成 `data-theme`，而不是在 CSS 里再写一遍同一套令牌。**败给的方案**：`@media (prefers-color-scheme: light)` 里再声明一遍十一档——那是同一块调色板的第二份定义，两份在他们开始不一致之前都是对的。
- **改价条件**：参考页改为读城发出的某份样式表时，它的那一行从产地表删去；出现第三个客户端时，它照参考页的样子加一行。

- **上一版写出的城不在源码扫描面里**：`Sprawling/app/tests/cities/` 下是上一版发行二进制写出的城，逐字节保留，用来测本版能不能打开它（`Sprawling/app/tests/previous_release.rs`）。城里上架的技能带着那一版 playback 的调色板，那是那一版的产物，不是本树的一个客户端。`source::EARLIER_RELEASES` 是这一段路径的唯一权威，color 与 comments 各自在自己的源码选择中跳过它；secret 等全仓内容扫描仍读这些字节。被否：从样例城里删掉技能——样例就不再是那一版写出的样子，测的也就不是人手里的城。

D34 **主题是一个入口加它按顺序 import 的部分，顺序只住在入口里。** 主题按将来谁拥有它切成连续的几段，每段一个部分文件，入口按原来的顺序 import 它们，层叠因此不变。两种错误各有稳定的码：入口 import 的部分不在盘上（`theme-part-missing`），`RefRain/src/theme/` 里有一个入口没有 import 的 `.css`（`theme-part-unimported`）——后者若放过，就是一份每道门都豁免、却没有页面画它的文件。被击败的备选：①按文件名排序读部分——要给每个文件加编号前缀，顺序就有了入口之外的第二个家；②各部分各判各的——浅色块覆写的令牌与它所覆写的那些声明分在两份文本里，`reading()` 拼不出一种打光的整张表。**重开参数**：Tailwind 不再自己内联 `@import`，或主题回到一个文件之内。

**组件的原生 CSS 在扫描面里。** `sheet::lines` 把 CSS 和 HTML 输入按样式读，把 TSX 按代码读。视图引入的样式表与视图都须使用语义令牌，片段路由不解释为颜色。

D35 **源文件的颜色语义由类型决定。** `sheet::lines` 把 JSX 属性和样式表分开读，保留 CSS 字面色检测、TSX 任意值检测与角色验证。
-/

/-! #### 8-8a 禁用墨色只写在禁用状态之后（`color/disabled.rs`，形状 6 数据面）

`--color-text-disabled` 的目标是 APCA Lc 30（`--tier-text-disabled`），浅色页上约 2:1，只够告诉手「这里按不动」，不够让眼读出一个字。所以门的规则是：客户端源码（`RefRain/src` 下的 `.tsx`／`.ts`／`.css`，不含主题的入口与部分）里每一处 `text-text-disabled` 类名，都必须挂在一个名字里带 `disabled` 的变体之后，例如 `aria-disabled:text-text-disabled`、`disabled:text-text-disabled`、`group-aria-disabled:text-text-disabled`。花费、时刻、模型名、run id、占位字、按键字样这些人要读的信息，改用 `text-text-faint`（Lc 60）或更高一级。

- **判的是类名的写法，不是运行时的条件**：`{off ? 'text-text-disabled' : …}` 这种三元式里，门看不出条件是不是「禁用」，所以不收；元素本来就带 `aria-disabled`，写成变体，状态与墨色由同一个属性决定，没有第二个权威。
- **类名的边界**：从出现处往前取到空白、引号、反引号或花括号为止，这一段按 `:` 切开，最后一段之前的任何一段含 `disabled` 即算禁用上下文；最后一段是紧贴在类名前面的文字，不是变体，不算。否定的任意变体（`[&:not(:disabled)]:`）也含 `disabled`，同样算禁用上下文，这是按文字判的代价，客户端里没有这种写法。
- **败给的方案**：在 `lang.json` 或组件里另立一个「次要信息」灰级。那是 `--color-text-faint` 的第二份定义。
- **改价条件**：若 `--tier-text-disabled` 升到 Lc 60 以上，这个灰级就足以承载信息，本条可以撤。
-/

/-! #### 8-8b 上下文环的两个检查点是仅有的另外两个色相（`color.rs` 的 `CHECKPOINTS`，形状 6 数据面）

D19（人的定规）：彩色令牌照旧只落在主轴与它的补色上，例外恰好两个，而且按名字给：`--color-reminder-first` 只许取色相 150（绿），`--color-reminder-second` 只许取色相 25（红）。它们是 docs/frontend-method.md §7J 上下文环上的两个检查点——第一级提醒与交接提醒——要在一圈白线上一眼分出先后，而 accent 说「在动或被选中」、alert 说「要人或少了」，两个意思都已占用。

- **按名字给，不按个数给**：放宽成「至多四个色相」会让第三个令牌借走其中一个色相而门不出声；一张两行的名字表让借用与挪位都成违例（`a_checkpoint_keeps_its_own_hue_and_lends_it_to_nobody`）。
- **比值照旧两种**：两个检查点各取已有的一种比值（第一级 70，交接 90），断言六不动。
- **败给的方案**：两个检查点都用主轴，一深一浅。环上两个点只差明度，在 5 px 的尺寸上分不出谁先谁后。
- **改价条件**：上下文环撤掉检查点，或两个提醒合成一级，这两行随之删除。
-/

/-! ### 8-9 secret：门只看人写的文件，派生文件由它的输入作证

**门的主题是「明文凭证进入工作树」**，不是「任何高熵字节串出现在某个文件里」。`RefRain/bun.lock` 与两份 insta 快照进树后，门报出 268 条，其中真凭证零条——一个依据碰上它从未见过的文件类，报的全是假阳性。

**依据补一条文件类，而不是补 268 个字节偏移**。逐条列偏移会把一个可判定的类别问题写成一张会腐烂的坐标表，而且下一次 `bun install` 就让它全错。新的依据分两类：

| 文件类 | 成员 | 它为什么不可能是凭证第一次进树的地方 |
|---|---|---|
| 生成的锁文件 | `Cargo.lock`、`RefRain/bun.lock` | 每一字节都由包管理器从清单与仓库解算而来，其中的 `sha512-`／`sha256-` 是**已发布产物的完整性摘要**，本就该被任何人读到；人不往锁文件里写东西，写了下一次解算就冲掉 |
| 记录的快照 | `crates/**/snapshots/*.snap` | insta 快照是测试**输出**的留影，它的输入住在被扫的源文件里；一个凭证要出现在快照里，得先出现在那个源文件里，而那一份仍被扫 |

- **一句话的权威**：门扫**人写的**文件；一份**派生**文件的字节来自门已经扫过的输入，所以它不是凭证第一次进树的地方。两类各是这一句的实例，不是两条独立的例外。
- **Nix NAR 字段分类**（`secret::nix`，形状 value）：只对根 `flake.lock` 的 version 7 对象分类，root 必须命名 nodes 的一个对象；原文须逐字节等于现有 `serde_json::to_vec_pretty(Value)` 的输出加一个 LF。重序、重复键、转义、compact、额外空白、损坏 JSON 与陌生 version 均不分类，继续完整扫描。只认 `nodes.<input>.locked` 中 type 为 github、owner/repo 为非空 ASCII 字母数字或连字符/下划线/点、rev 为 40 位小写 hex 的对象，其 narHash 须为 canonical SHA256 SRI（32 字节标准 Base64、单个 padding、零末位填充 bit）。临时把这一实际属性换为空字符串并重新序列化，首个不同字节即该属性值的起点；只豁免与该原文摘要 token（末尾 padding 除外）的偏移和长度完全相同、provider 为 None 的 scanner finding。同值在任何其他属性仍照扫，provider、URL、源码、Ledger 与 expose 规则不变。
- **D29 分类边界与取舍（人的裁定）**：kernel::secret::scan 仍是检测权威，本模块只拥有提交树的 NAR 分类；不增加锁文件类别、摘要白名单、凭据扫描器或 JSON parser。序列化相等约束以保守误报换取无歧义原文位置；每个候选属性一次 JSON clone/序列化，代价 O(候选数 × 文件字节数)，限于根锁。格式不证明远端内容，revision 与 NAR 内容的对应仍由 Nix fetch/check 验证；伪装成摘要的凭据不能从格式获得来源证明。拒绝的备选是整份 flake.lock 豁免及同值行匹配，因为它们能隐藏其他字段。
- **`.expose(` 白名单那一半不动**：它只看产品包（§8-39）的 `src/**.rs`，锁文件与 `.snap` 本就不在其面上。
- **已知的限**（写在明处，不静默）：一个从环境变量读真凭证、再把它录进快照的测试，能从这条豁免下走过去。今天树上没有这样的测试，且写出这样的测试本身就是缺陷；真要堵它，堵的地方是「测试不得读真凭证」，那是另一道门的题目。
- **整词 PascalCase 名不是密钥**（`is_pascal_case_identifier`）：命中字节若整段是「大写开头的小写词」相接、末尾可带一串数字（如 Win32 字段名 `PeakPagedMemorySize64`），门不报。判的是命中字节自身的形状而非所在文件或上下文：每个大写字母后必跟小写、数字只在末尾，随机的 base64／hex 串几个字节内就破坏这一形状，所以 base64 长串与已知 provider 前缀照报。备选是往 `NOT_CREDENTIALS` 逐个补名——每个新 API 字段都要一次评审，而这类名字的共同点是可判定的形状。
- **为什么不是内联豁免注释**：门没有内联豁免，理由未变——注释是内容能自己写出来的东西，而一张编译进门里的文件类表不是。
-/

/-! ### 8-10 模块表的第七列 `Spec`、数出来的每 crate 计数，与 kernel 每个枚举的 variant 名单（形状 1 判定）

模块表回答「这个文件是什么」，却从不回答「它的接口写在哪」。读者要从 `accounting::views::rounds` 走到定义它的那一节，得先猜 crate、再翻 SPEC 的 §8。第七列把这一步写成数据。

**列约定**：`Module | File | What it owns | Shape | Since | Status | Spec`，一个还没迁到 Lean 的包，第七列的值形如 `<crate>-SPEC.md#8-N`（已迁移的包写 Lean 模块名，§8-43），这个文件名在全部包目录（§8-39）里找，恰好一个包目录持有它；一个也没有、或不止一个，各是一条违规。列在末尾，于是形状列与状态列的下标不动，只有单元格数从八变九。

**一节可以答多个模块，一个模块只能答一节。** 子模块跟随它的父模块所在的节，除非某节的标题点名了子模块的全路径（`runtime::tools::read` 有自己的 8-29，故它不跟 `runtime::tools`）。理由是 SPEC 的 §8 按接口分节而模块表按文件分行，两者本就不是一一对应；把子文件各钉到一个不存在的节上，只会造出一列指向虚无的链接。

**specalign 增第三条断言：锚点在盘上存在。** 第七列的每个值都被解析成「SPEC 路径 ＋ 节号」，路径必须可读，节号必须在那份 SPEC 里作为一个节的标号出现。SPEC 的 §8 有两种写法，两种都算：`### 8-N …` 标题（多数 crate），以及 §8 的接口围栏里那一行 `// 8-N …` 注释（`browser`／`agent_protocols`／`desktop`／部分 `web`／`runtime` 的写法）。**认两种不是放宽，而是照着树上真有的形状判**——只认标题会对六个 crate 报错，而它们的 §8 本来就是一整块围栏。

**已知的限，写在明处**：节号在同一份 SPEC 里并不唯一（`sprawling` 的 `8-40`／`8-41`／`8-42` 各出现过三次，`web` 的 `8-12`～`8-16` 各两次），因为各节各自续号而无人对账。故本条只判存在，不判唯一：加一条唯一性断言会对七份未经重编号的 SPEC 一次报错，而重编号是另一件工作。**翻案条件**：任一 SPEC 的 §8 完成一次重编号后，唯一性断言随即上线。

**specalign 的第四条断言：kernel 规格里与 kernel 枚举同名的每一个 `inductive`，就是 kernel 编译出来的那份 variant 名单。** 判据分两侧取数：规格侧读 `Sprawling/kernel/Spec.lean` 与它的分部里一行一个构造子的 `inductive`（§8-43）；代码侧用 `syn` 解析 `Sprawling/kernel/src/**`，`#[cfg(test)]` 模块里的夹具枚举不算。同名两侧都在，才逐 variant **双向**报——规格有代码无、代码有规格无各是一条，因为照着规格抄 match 臂的人会写出编译不过的代码，而只报一侧的门会让另一侧长期失真。**规格有而代码没有的名字不报**：模型里另起的类型（例如 `Draft`、`Names`）不是 kernel 的枚举，本条只答「两份名单同不同」，需要两份都在场。Lean 的 `inductive` 没有省略的写法，所以没有「指路牌」这一类跳过。

**模块图不带手写的小节计数。** `architecture.toml` 是结构化文件，没有小节也没有位置，数目由条目本身给出，于是「能被机器数出来的数不由文档手写」（§10 第 5 条）在这里以更彻底的方式成立：那个数不被写出来。
-/

/-! ### 8-11 `package` 认目标三元组：一份产物住哪里，叫什么名字（形状 2 值）

发布矩阵有一行 `x86_64-unknown-linux-musl` 一行，而 `budget::binary_path` 只认 `target/release`，`--target` 构建落在 `target/<triple>/release`。当时的落法是把静态产物拷到打包器看的位置，再把 `just package` 的步骤在 `release.yml` 里重抄一遍——**一条规则两个权威，明知而为并记在案**。本节还这笔债。

**一个具名值答两个问题**：这次构建是为谁构建的。`ReleaseTarget` 住 `Tools/xtask/src/package.rs`，两个变体穷举：

| 变体 | 产物目录 | 归档名 | 归档里的可执行文件 |
|---|---|---|---|
| `Host` | `<target>/release/` | `sprawling-<version>-<os>-<arch>`（不动） | 向平台表按归档名取（§8-23） |
| `Triple(t)` | `<target>/<t>/release/` | `sprawling-<version>-<t>` | 向平台表按归档名取（§8-23） |

`<target>` 是 cargo 的产物目录：`CARGO_TARGET_DIR` 设了就是它（相对值相对工作区根解析），未设或为空时是 `<root>/target`。由 `package::cargo_target_dir(root, named)` 一处解析，环境变量只在 `release_dir` 里读一次，所以解析规则可以不改进程环境而被测到。写死 `<root>/target` 的读法在产物目录被改到别处时找不到刚建出来的二进制，`just mem`、`just package` 与 `budget` 一起失明。

- **`binary_path` 住 `package`**。「产物住哪里」与「产物叫什么」是同一个事实的两半，分住两个模块就是两个权威；`budget` 反过来向 `package` 要路径，因为它的活是称重而不是定位。
- **三元组进名字**。不进名字的话，musl 归档会叫 `sprawling-<version>-linux-x86_64.zip`，既不说静态也不说 musl，且**在出现第二份 Linux 产物（gnu）的那一天静默相撞**。主机构建的名字不带三元组。
- **`--target <triple>` 由 `main` 解析**，与 `release` 的 `--tag`／`--assets`／`--out` 共用一个取值函数：两个旗标两份解析就是两种取值语义。
- **`release.yml` 不重抄打包步骤**。`just package` 是 `just dist` 与 `just archive` 两半的组合，两半收下同一个可选参数；三行矩阵各走 `just dist ${{ matrix.target }}` 与 `just archive ${{ matrix.target }}`，Windows 一行在两者之间签名。三元组变成 `--target` 的写法只在 `archive` 配方里有一处：`cargo xtask package` 不认裸三元组，会静默按 `Host` 读 `target/release`，所以 v0.0.11 接入签名时绕过 justfile 直调它，musl 一行就找不到二进制。
- **本节属门禁机具，与产品代码分开提交。**

**`skills/` 随归档走，整树收录（形状 2 行）。** 发布物是人解压即用的那一份：一座城对着解压出来的目录找 skill，zip 里没有 `skills/`，拿到发布物的人就测不了 skill 相关的一切。故归档内容表加一个变体 `Packaged::Skills`，**按相对路径排序整树收录**——skill 的名单归那个目录管，逐文件抄一张清单就是给它安第二个家；目录缺失即拒，恢复语与 `Document` 同形。随树同行的是 `skills/LICENSES.md`：MIT 要求版权与许可全文随副本走，CC BY-NC 要求署名，两者都由它承载，于是义务跟着文件走到树外的任何一份副本。

**两条属人裁决在此记录。** ①**`skills/` 下的文档不披 MPL 头，MPL 文件头扫描以 `.rs` 为界**（该门本来就只扫 `.rs`，此裁决把「跳过 Markdown」从现状升为成文规则）：文档的许可证是它自己的 frontmatter 与 `docs/third-party.md` §5，给 MIT 的文档披 MPL 头就是错述它的条款；被击败的替代方案是逐文件豁免名单，它把一条能写成边界规则的事实变成一张会过期的名单。②**pstack 改编件（`why`／`how`／`blast-radius`）保持 MIT，且每件注明改编者是 2youg1**：改编声明与上游版权行、许可全文一起落在各件的来源注与 `skills/LICENSES.md`——一份不说谁改过的改本，藏的正是它现在是什么。
-/

/-! ### 8-12 `npm`：`RefRain/` 的依赖面（形状 1 判定）

`RefRain/` 进树时，看守它的那道门没有跟着进来。工作区那一侧的依赖面由 `cargo-deny` 与 `depmap` 两道门看着，JavaScript 那一侧当时什么都没有：一次 `bun add` 就能把第三个运行时依赖、一个 GPL 的包、或者一份与 `package.json` 已经对不上的锁文件带进来，而全绿的一次 `just check` 一句都不会说。

**三条断言，各修一种真实的漂移**：

1. **锁文件在盘上，且与清单逐条同。** `RefRain/bun.lock` 的 `workspaces` 块记着 bun 上次解算时看见的 `dependencies` 与 `devDependencies`；`package.json` 记着今天要的那份。一处不同就说明有人改了清单而没有重解，于是一台开发机装出来的东西与 CI 装出来的东西不是同一棵树。依据是**两张表逐键逐值相等**，缺、多、值不同各报一条。
2. **运行时依赖恰为 `RUNTIME` 所列。** 这是 RefRain/Spec.lean §1 已经写下的那条界线的机器面：devDependencies 随工具链自由变动，而进到用户浏览器里的东西是一张封闭的表，名单只写在 `Tools/xtask/src/npm.rs` 的 `RUNTIME`，本节不抄它的条目与数目。**恰为**而不是**至少**——一个只查白名单不查缺失的门，会放过「运行库被误删」这一半。
3. **树上每个包都有可分发的许可证。** 通用名单由 `deny.toml` 的 `[licenses] allow` 给出。门从实际安装的 `package.json` 读许可表达式，`EPL-2.0` 另按 D52 判定。

**`node_modules` 不在树上时，第三条 skip 并说出理由，前两条照判。** `node_modules` 是 `.gitignore` 里的名字，一台没有跑过 `bun install` 的机器上它不存在，而**这不是缺陷**；门在自己打印的那一行里说它没看，与 `render` 缺浏览器时同一口径。前两条只读入库文件，故在任何机器上都判得动——**一道会因为环境而整体沉默的门，就是一道在 CI 之外不再存在的门**。

**`RefRain/` 整个不在树上时本门什么也不说**，与 `ax` 见不到定稿屏时同一口径：一道会因为目录不存在而变红的门必须先被关掉才能开工。

| 文件 | 它回答什么 |
|---|---|
| `Tools/xtask/src/npm.rs` | 门本身：扫哪里（`MANIFEST`、`LOCKFILE`、`MODULES`、`PERMITTED`）、运行时白名单（`RUNTIME`）、三条断言（`check`、`judge_lockfile`、`judge_runtime`、`judge_licences`）与它们的拒词 |
| `Tools/xtask/src/docnum/installers.rs` | 从根 repository 生成并核验 standalone installer 的默认赋值；既有 docnum check/write 共用同一读数与文件描述 |
| `Tools/xtask/src/npm/lockfile.rs` | 两份清单怎么读成同一种形状：`bun.lock` 是带尾逗号与注释的 JSONC，故先归一再交给 `serde_json`（`read_jsonc`、`Manifest`、`manifest_of`、`lock_of`）；`deny.toml` 的准许表怎么读（`permitted`） |
| `Tools/xtask/src/npm/source_offer.rs` | 实际客户端产物中的 EPL-2.0 许可和对应源码声明（D52） |
| `Tools/xtask/src/npm/tests.rs` | 尾逗号与注释被归一掉；清单与锁文件不同即报；运行时依赖多一个或少一个各报一条；不在准许表上的许可证被点名；`node_modules` 缺席时第三条不产出违规 |

**`license` 字段按 SPDX 表达式读**：一个标识符（`"MIT"`），或带 `AND`、`OR`、`WITH` 与括号的表达式。优先级与 SPDX 规范一致：括号先算，`WITH` 最紧（`Apache-2.0 WITH LLVM-exception` 作为一个整体在准许表里查），`AND` 次之，`OR` 最松。`OR` 任一分支准许即准许，`AND` 每一支都准许才准许，与 `cargo-deny` 对同一表达式的判法一致，所以两侧不会对同一个包各执一词。**写坏的表达式**——括号不配对、操作符悬空、空串——按「没有说」处理并被点名。旧包偶尔写 `licenses: [{type: ...}]`，本门**不认**，同样按「没有说」处理：报出来让人去看，比猜一个字段的历史写法安全。**被否的读法**：先抹掉括号再按 ` OR ` 切——`(MIT OR GPL-3.0) AND X` 会读成以 `MIT` 开头的一串 `OR`，第一支就放行，`X` 没有被判。

**D52 客户端 EPL-2.0 以实际分发声明为准。** 只有许可表达式允许选用 `EPL-2.0`，且产物 `THIRD-PARTY-NOTICES.txt` 在同包、同版本、同许可表达式下附有 EPL-2.0 许可和至少一个固定到完整提交的 GitHub 源码链接时，`npm` 门才准许这一分发路径。源码链接的内容由发布资料核对，形状与版本由门离线检查。此规则只及 RefRain，Rust 的准许名单由 `cargo-deny` 读。向通用名单加入 EPL-2.0 无法证明二进制随附源码声明，因此按产物判定。验收由 `cargo test --locked -p xtask epl_source_offer` 和构建后 `cargo xtask gates npm` 判定。





**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-13 `render` 读画出来的 DOM，`wording` 读写下来的位置

**可及面与几何从同一份画出来的 DOM 上读。** `render` 开 `#/gallery`，前五条性质是：每个可操作控件有可及名、每个地标有名、一页恰一个首标题、主栏里每个区域同一条左边线、没有盒子画到容器外（其余见 §8-14、§8-17 与 §8-38）。容纳性那一条要阻的缺陷是一个盒子漂到了不属于它的位置，它不依赖任何 class 文法。`placeholder` 不是可及名——一打字就没了，故一个只带 `placeholder` 的编辑框判为无名。

**会滚动的容器装得下比它显示的更多**，故容纳性那一条按轴放行：探针连同每个元素的 `overflow-x`／`overflow-y` 一起量，父元素在某一轴上是 `auto` 或 `scroll` 时，那一轴不判。理由是这条规则要阻的缺陷是「一个盒子画在了别的东西上面」，而折线以下的内容什么都没画在上面——它靠滚动够到。不放行的话，一页内容多过一屏即报错，而这个产品的每一页都多过一屏。

**`wording` 判源码的交付位置。** 它读 TSX 的文本节点与朗读型属性，以及 TypeScript 模块的拒绝结构。类型感知的 Oxlint 规则读取 JSX 语法节点，覆盖词表、表面文字和属性。生产 Gallery 的读屏名称另由 `render` 读取。

下面这些是 `render` 的读法。

**构建产物与正式入口共用 Chromium DevTools。** 缺省由 `render::engine::bundle.mjs` 在 `127.0.0.1` 的系统所选端口提供 HTTP，只交付所选构建目录内的普通文件，不跟随符号链接；请求从启动时枚举的 URL 表取文件。工具结束或失败时关闭监听。`--served-entry` 另以私有文件取得一次性本机入口，给临时城市配对。两种入口交回同样的命名、几何和色彩记录并由同一组规则判读。`render::engine::chromium.mjs` 负责 Chromium 的 DevTools 连接及进程，产品的 BiDi 不参与。

D67 **工具以回环 HTTP 读取构建产物。** 发布客户端通过 HTTP 加载模块、样式和字体；文件协议的准入与这组 DOM 规则无关。检查不需要启动城市或接入外部网络，正式入口仍可用来验证配对。截图也使用这份静态服务与同一 DevTools 传输；浏览器命令行的自动导出可能在导航后既不吐 DOM 也不退出，DevTools 可以直接等虚拟预算到期再读取，保留两次读取的同一时点（§8-44）。被否：调整浏览器策略以打开文件，或扩大等待时间来补偿未返回的命令行导出。

**引擎按三级取，每一级都是一条已有的权威，不新立第二份名单**：

1. `SPRAWLING_BROWSER` 点名的那一个；
2. **doctor 装到 `~/.sprawling/components/firefox/` 的那一个**——读的是 `components_dir()` 这条**文件系统约定**（`Sprawling/kernel/Spec.lean` §8-22 已记），与 `xtask budget` 读 `target/` 同性质，不是对「运行中的机器上 Firefox 在哪」再写一份探测；
3. **doctor 的 Chromium 一族**：`Sprawling/app/src/doctor/family/chromium.tsv` 每行一个牌子——程序名与三平台的安装位置——由 doctor 自己的测试 `the_chromium_file_is_the_family_rendered` 从 `family::chromium` 渲染，本门 `include_str!` 它，按表序逐个牌子先看安装位置、再看 `PATH`。安装位置是绝对路径或从 `%LOCALAPPDATA%` 读到的 Windows 用户安装位置。门与 doctor 因此在同样的地方找同样的牌子；本门不留自己的路径表，新加一个牌子只改 doctor 的那张表。

**为什么可及面不单独成一道门。** 比两侧**写下的**角色与可及名，是没有浏览器时的替代品；门能进浏览器之后，角色、可及名与地标从画出来的 DOM 上读更准，也少一份要维护的读法。

**判不了的理由各自点名**：没有构建产物（`Sprawling/app/web-dist/`）、没有引擎、画廊什么都没画——三种各报一条违规，各说各的。一道找不到东西就悄悄变绿的门，是这里要避的失效。

**D66 探针等视图真正画成才量。** 两个入口都等惰性视图的 `data-pending` 离开与目标视图出现，维持现有的 DOM 就绪窗口。加载中的标本故意画出 `aria-busy`，只把 `data-pending` 当等待信号。引擎在打开页面前提供这一遍的系统打光，客户端经自己的外观入口应用。浏览器等绘制帧与字体就绪，等仍在运行且有结束时间的动画兑现或取消，再等绘制帧并复查。连续动效与暂停的标本可以留在画面；在等待预算内无法稳定就明确拒绝。动效结束只决定何时量，几何、可及名与色彩由同一份探针原样判读。被否：增加固定延时，因为加载大画廊时墙钟走了、浏览器仍未绘制，检查会把检视面进场的 32 像素位移当成越界；等所有动效也会被持续的脉动标本卡住。真实 Chromium 夹具同时含延后绘制、有限进场、无限动效和稳定后仍然越界的按钮。夹具从 HTTP 读到构建目录内的模块和标记文件，并验证旁边的普通文件及指向它的符号链接不进入 URL 表。

**部件花名册**（`render/parts.rs` 的 `ROSTER`，`RefRain/spec/Views/Parts.lean` §7-10 指定的那个机器读者）。画廊的每个夹具是 `<section aria-label={label}>`（`gallery/case.tsx`），名字以部件名加中点开头（`segmented · two cells`）。名字以花名册里某个部件名加 ` ·` 开头的区域里，画出来的页必须有该部件契约要求的角色，各自至少几次、是否必须有名字，每行注明读的是 Parts.lean 哪一节：`segmented` 一个有名的 `radiogroup` 加至少两个有名的 `radio`（§7-4）；`tabs` 一个有名的 `tablist`、至少两个有名的 `tab`、一个 `tabpanel`（§7-4）；`popover` 有名的 `dialog`、`listbox` 与 `option`（§7-5）；`progress` 一个有名的 `progressbar`、`skeleton` 一个有名的 `status`、`notice` 一个有名的 `status` 或 `alert`（§7-1）；`table` 至少一个有名的 `<th>`（§7-6）。角色读的是探针记下的 `role` 属性，原生元素按标签认。状态以 `empty` 这个词开头的夹具（`table · empty`）画的是空状态部件、不画该部件本身，不判。花名册不收四个部件，各因画出来的页上读不到它的契约：`row`（`Row` 没有自己的角色，`RowList` 欠的是键不是角色，画出来的页分不出丢了接线包的行）；`dialog`（只画触发键的夹具里，关着的 `<dialog>` 不在画出来的页上）；`tip`（提示在悬停或聚焦之前是 `display: none`，探针只记引擎画出来的元素）；`combobox`（`combobox` 角色在打开的弹层的过滤框上，载入时画开的弹层在别的夹具取走焦点时就关上，只剩一个普通按钮的触发键）。没有夹具的部件不报：花名册写的是契约，第一个 `tabs ·` 夹具落地时不改这张表就被判。**它挡的缺陷是外观忘了展开接线包**：外观自己画一个 `<button>` 而不展开座位给的那一包，页面照样画得出、对得齐、过得了其余每一条性质，读屏遇到的却是一排无名按钮。替换测试靠这一条咬人。

**每个外观都从生产画廊入口可达，并从令牌取尺寸。** `render/looks.rs` 从 `gallery.solid.tsx` 的注册夹具和相对导入跟进每个 `*.look.solid.tsx`。源与替代外观都检查 JSX 的任意像素尺寸和导入的 CSS。0 与 1 px 可用于线和边界，其余尺寸读取令牌。

**`--bundle <dir>` 量另一个目录里的客户端包**，`<dir>` 相对仓库根。只有替换测试用它；不带时读 `crate::bundle::dist(root)`，§8-18「门与二进制打开同一个目录」不变。

**替换测试 `just swap`**：①`bun check`，`RefRain/swap/` 在 tsconfig 里，替代外观必须满足它所替换的外观的 props 类型；②`RefRain/swap/` 里每个替代外观对应的 `RefRain/src/<同路径>.test.ts` 接线测试原样通过，缺这个文件即红；③`bun run build --config vite.swap.config.ts`，构建在 Vite 的 `resolveId` 钩子里、按解析之后的绝对路径把 `RefRain/src/<路径>.look.solid.tsx` 换成 `RefRain/swap/<同路径>.look.solid.tsx`，产物写进仓库根的 `target/swap-web`；`RefRain/swap/` 里没有外观、或某个替代外观一次也没被换进去（没有对应的外观，或没有座位 import 它）时构建失败；④`cargo xtask render --bundle target/swap-web`，全部性质加部件花名册；⑤`color` 与 `motion` 本来就走 `RefRain/swap/`（§8-8、§8-51）。`ci.yml` 的 `gates` 作业在 `gates-artifacts` 之后跑它。替代外观不进出货的 bundle，`artifact` 与 `packaged` 不受影响。

D37 **替换测试使用解析后的绝对路径。** `vite.swap.config.ts` 把与 `RefRain/swap/` 同路径的 Solid 外观换入，启用的每一个替代外观须实际进入产物。`just swap` 检查 props、原接线测试和该构建的渲染。替代产物写入 `target/swap-web`，二进制嵌入目录专供生产构建。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-14 `render` 的第六、第七条性质：一行的第一个标记，与键面上的下划线

**两条都是量出来的，不是读源码读出来的。** 第六条：一列导航里每个可点行的第一个被画出来的盒子，中心 x 相同。它挡的缺陷是状态点 8 px、图标 18 px，各自在同一段 12 px 内边距里居中，于是点的中心比它下面每个图标左 5 px。第七条：任何 `<kbd>` 不带下划线；键面是一张脸，不是一个链接，而样式表给指针下的链接画的那条线会一并画进它里面的标记。

**「列」与「条」分开判。** 第六条只判行与行上下堆叠的那种 nav：一排共用同一个 top 的标签页是一条横条，要求它们同一个 x 等于要求它们叠在一起，故 nav 内所有可点行的 top 相同时本条不判。

**探针因此多量两件事**，随每个元素一起写下：它内部第一个有面积的元素的中心 x（没有则 `-1`），以及它的文字上是否有下划线。下划线按 CSS 的传播规则上溯——装饰会落到每一个在流内的后代身上，后代自己写 `text-decoration: none` 并不能把它取消——上溯在第一个不接收传播的盒子处停止：原子行内盒（`inline-block`／`inline-*`）、浮动、脱离文档流者。`Kbd` 的外层是 `inline-flex`，这正是今天键面不被链接的下划线波及的原因。

**已知的限，写在明处：只有 hover 才画的那条线，量不到。** DevTools 读的是没有人碰的那一页，`a:hover` 的规则在那页上不生效。这是漏报而非误报：本条判的是页面静止时的键面。

**可及名多认一处：包住控件的 `<label>`。** 模型表的勾选框把词写在 `<label>` 里而不写 `aria-label`，而屏幕阅读器正是从那里取名字；探针原先只读元素自身的文本，会把这种控件报成无名。改后先读 `aria-label`／`aria-labelledby`／`title`／`alt`／自身文本，再读包住它的 `<label>` 与 `label[for]`。

**两条性质住在 `Tools/xtask/src/render/marks.rs`**（`rows_share_a_first_mark`、`no_key_is_underlined`、`descends`）：它们要的是探针关于「一行内部」的读数，别的性质都不问这件事；`render.rs` 仍是唯一的次序与 `violation` 产地，`SLACK` 的 1 像素两处共用。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-15 release：链接的拼法与树上的名字逐字节相等

**一条在大小写不敏感的文件系统上永远为绿的坏链接。** 八份文档链向 `docs/glossary.md`，盘上的文件曾用错误大小写的文件名（仅大小写不同）——Windows 与 macOS 的默认文件系统两种拼法都开得出，Linux 与托管站点只开得出一种，于是每一位从网页上点它的读者拿到 404，而在 Windows 与 macOS 上五条断言全绿。**门不能用 `open` 判这件事**：判据必须是树自己写下的名字，而不是当下这套文件系统愿不愿意开。

**第六条断言**：一条落在树内的相对链接，其拼法必须与已发布路径逐字节相等；只在大小写上不同即红，拒词点名盘上的那个名字。判据住 `Tools/xtask/src/release/link.rs` 的 `Spellings`（已发布集合加一张小写索引），`release.rs` 仍是唯一的 `Violation` 产地。**`None` 覆盖两种情形且是故意的**：链接是对的，或者它指的根本不是一份已发布文件（目录、或已由脚手架断言报过的路径）——本条只答大小写这一个问题，抢答别的会把更弱的句子排在读者前面。

**这一次的迁移方向是改盘上的名字，不是改链接。** 全仓 30 余处提及一律写 `docs/glossary.md`，其中 `Tools/xtask/src/vocabulary.rs:76` 是运行时真的去打开它的那一处；唯一写大写的是文件名自己。故把那份错误大小写的文件改名为 `docs/glossary.md`，一处改动，零个读者需要跟着动。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-16 docnum：文档里的数字由一张数组生成并回写

**一份写错的权威文档比没有文档更贵**：下一个读者（人或模型）按它写代码。已经发生的：`ARCHITECTURE.md` 说 `WIRE_V` 是 15 而线上是 31，说 Command 24 条而枚举是 28 条，说 `Cargo.lock` 有 497 个包而锁里是 389 个，说十个 kani harness 而树上有七个。**每一条单独改都是五分钟的事，而三个月后它们会以同样的方式再错一遍**——手敲进文档的数字就是那个事实的第二个家。

**机制＝受管区段。** 文档用一对 HTML 注释圈住一段文字，开标记里写它由哪个事实生成：

<!-- xtask:begin gate_count -->
28
<!-- xtask:end -->

上面这一段本身就是一个受管区段，圈的是 `gate_count`：它由 `cargo xtask docnum --write` 写出，读者据此知道这道门长什么样，而它同时受这道门看守，故这份 SPEC 里的示例不可能与机制分叉。

**两种形状，由作者选。** 两个标记各占一行时，值写在自己那一行；两个标记与值同处一行时，值留在行内——于是一个表格单元格与一句散文都能持一段受管区段，而 `--write` 保持作者选的形状不变。

**判据三条**：① 区段的文字等于它的事实当场的读数，不等即红，恢复语是 `cargo xtask docnum --write`；② 区段命名的事实必须在 `FACTS` 数组里，否则红，拒词列出全部已知键；③ 标记不闭合、区段套区段、或多出一个收尾标记，即红——一段读不出来的标记不得被当作没有标记。**`--write` 撞上未知事实时整份文件不写**：跳过它会让文档看起来刚重生过，而其中一个数字仍是旧的。

**权威＝那张数组。** `docnum::FACTS` 的每一行是「键、事实的家、参数、重算函数」。不带参数的：`wire_v`（`wire::WIRE_V`）、`command_frames`／`query_frames`（两张名表的长度）、`command_names`／`query_names`（**线上的 snake_case 标签，取自 `wire::wire_schema()` 而不是由变体名小写而来**——`rename_all` 是 `wire` 的决定，在这里再实现一次就是第二个权威）、`gate_count`（`gates::COUNT`）、`kani_harnesses`（`proof::harnesses` 数出的条数）、`compile_fail_cases`、`fuzz_targets`、`citysim_scenarios`、`workspace_version`（根 `Cargo.toml` 的 `[workspace.package] version`，`CHANGELOG.md` 最新一节的标题引它，于是升了版本号却没写新一节的树会红）、`crate_table`（产品 crate 的整张表，§8-40）。**文档想引一个新数字，就往这张数组里加一行**，没有第二张清单需要同步。

**一张图也是一个事实。** `crate_graph` 把 `architecture.toml` 的 `[topology.crates]` 表画成一段 mermaid `flowchart TD`：表里每个 crate 一项，每条允许的边一个箭头（依赖方指向被依赖方），不做传递约简，因为约简掉的边正是 `depmap` 允许、读者要查的那一条。生成函数 `depmap::graph` 与门共用 `architecture::topology`，故图与门不会读出两张依赖表；手画一张依赖图，就是依赖表的第二个权威。值自带 ```` ```mermaid ```` 围栏，标记放在围栏之外，因为 mermaid 不认 HTML 注释。

**带参数的事实，键写成 `<事实>:<参数>`**：`dep_version:<crate>`（读工作区与各成员清单钉的版本；同一个 crate 在两处钉成两个版本时，这个读数本身就是拒绝）、`budget_bytes:<行>` 与 `budget_reading:<行>`（`Tools/xtask/budgets.toml` 那一行的预算与读数，按文档的写法分三位一组）、`budget_headroom:<行>`（两者之比，四舍五入到一位小数）、`budget_figure:<行>.<字段>`（那一行任一整数字段，分三位一组、不带单位，单位由字段名给出；缺 `.字段` 即拒绝）。同一个读数只住在 `budgets.toml` 的一行里，文档里每处引用它的地方都是这一族的标记，不是第二份手写的数。一个生成器服务一族事实，于是加一个被引用的版本号或预算行不需要加一行代码。

D17 **docnum 只搬版本号，不生成阶段文字。** 版本第一位已表达成熟度，README、CHANGELOG、`.github/release-notes.md` 与状态行不再引用另一份阶段名称（kernel D18）。需要当前版本时使用既有的 `workspace_version`；删除 `maturity` 事实及其拼写参数。被否：保留一组不携带语义的阶段事实——它会留住已经没有读者的接口，并诱导文档重新复制版本号所表达的事实。重开参数：版本号之外确有一项需要生成的事实。

**称重只属 `budget`，引用属 `docnum`**：`budget` 称重并守住预算，`docnum` 把读数搬进散文与表格；二者读同一行 `budgets.toml`，故读数只有一个家。同理 `dep_version` 并不与 `depmap` 争权——`depmap` 判依赖边，版本号住清单，本门只负责把清单里的那个字符串搬进文档。

D30 **standalone installer 的仓库默认由根清单生成并核验。** `docnum::installers` 读取 package::workspace_package 的 repository，要求可直接映射 GitHub owner/repo 的安全身份，生成 install.sh 与 install.ps1 的默认赋值；SPRAWLING_REPO 仍是每次运行的显式覆盖。check 在源默认与清单不同、缺失或重复赋值时拒绝，write 只改该赋值并保留其余源码。两个脚本在待检树均不存在时没有此类消费者；只缺其中一份是读盘失败。错误继续走 XtaskError 的 Doc/Io，恢复是修正根 repository 或运行 cargo xtask docnum --write。接口为 check(root)->Result<Vec<Violation>,XtaskError> 和 write(root)->Result<usize,XtaskError>，只由既有 docnum 命令/门消费。被否是给两个脚本各手写相同字符串，因为后续改名不能机械保持一致；生成与判定属于同一个模块，未新增独立门或另一份仓库身份。

**扫描面＝仓内全部 `.md` 与 `.lean`，排除隔离区 `local/`**：受管区段是给读者的承诺，而隔离区从不入库；Lean 规格也是给读者的文档，一对标记放进它的块注释里照样成立（§8-43）。

**区段持有的数**：`WIRE_V` 与帧表条数、版本表单元格、ARCHITECTURE §11 的尺寸读数、验证读数里可数的那几项、`docs/wire.md` 的命令与查询清单。架构文档通过 `cargo xtask proof --list` 指向当前 harness；`proof` 按其身份核验覆盖集合（D71）。**叙事本身也不归它**：一段建立在错误基数上的论证要改写成指路，机器判不了它。

D38 **测试函数的总数不是一个事实，文档不引它。** 每加一个测试，这个数就动一次；它进文档时，几乎每个修缺陷的变更都多出一处只改这个数的编辑，并行开发的分支在同一个单元格上互相冲突，而这个数从没有让哪个读者写错代码——它不是任何接口的一部分。读者按 `WIRE_V` 与帧表写代码，所以本门核对它们。被否：保留这个事实而只在发版时 `--write`——门照样在每个分支上判红，代价不变。重开参数：某份文档要用测试数做一个读者据以行动的承诺（例如某层验证的覆盖下限）。

**它在 `gates::run` 的数组里**，判定 `ARCHITECTURE.md` 与 `docs/wire.md` 等文档的受管区段。关门判据照旧：**故意把 `WIRE_V` 改成 32 而不动文档，`just check` 必须红。**

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-17 `render` 的五次开页：三个宽度，一次亮色，一次强制色

**一个宽度下成立的性质不是性质。** 三栏按容器查询收起，一条规则在哪一档收起取决于那一栏分到多少宽度，而「rail 展开占 232px，三栏在 1440px 刚好挤坏」这类缺陷只在特定宽度出现。被击败的备选是只在一个宽度（`1440`）量一次，理由是「断言的性质在每个宽度都为真」——容器查询让这个前提不成立。**宽度因此是判据的一部分**：`768`（没有余地再放一栏侧栏）、`1280`（本产品最常被读到的宽度）、`2560`（宽到足以暴露一栏无上限地摊开）。高度三档共用 `1200`，因为本门断言的性质没有一条是关于折线的。

**一次运行开五次页**：三个宽度各一次（按客户端发出去的样子），外加亮色一次、强制色一次，两者都在 `1280` 下开。每次使用同一个私有浏览器会话，第一例打开目标页，其余各重载一份新文档。正式入口先完成一次配对，重载保留这次配对。

**五次按 `PASSES` 顺序运行。** 当前页交回判读结果后再设置下一例的 CSS 视口与媒体条件。浏览器进程与模块缓存可复用，文档及其错误记录每例重新建立。

D46 **以真实浏览器就绪为准，上限为 300 秒。** 连接 Chromium 后，探针等待当前文档的目标路由、CSS 视口、已挂载的视图及其加载标记消失，再在签收的文档中读取。页面异常和真实墙钟超时使门禁失败。每次运行创建独立 profile 并回收。被否：`--dump-dom --virtual-time-budget`，虚拟预算能在浏览器交付懒加载或动画帧前走完，Windows 上的发货版和 swap 都曾因此拒绝正常候选。提高虚拟预算仍不保证浏览器得到帧。验收：`a_late_view_is_measured_at_rest_and_still_refuses_real_overflow` 经过同一 Chromium 回环 HTTP 入口等待延后的标题与按系统偏好落下的打光，有限入场结束后读到正确标题位置，并拒绝仍在容器外的按钮。

**`--width <px>` 把一次运行收窄到一个宽度**，供改样式表时的短循环用；给出的不是那三个宽度之一即红，拒词列出那三个。**这个开关由 `pass.rs` 自己读进程参数，不由 `main.rs` 的分发器解析**：开关的名字、它接受的宽度、第四个宽度换来的拒绝，三件都是本门的事实，分发器解析它就是给这三件事第二个家。

**强制色用引擎自己的媒体条件。** 两种入口都通过 `Emulation.setEmulatedMedia` 设置，每次从 DOM 读取 `matchMedia('(forced-colors: active)')` 核对。

**亮色沿用客户端的系统偏好入口。** 引擎在打开或重载文档前设置 `prefers-color-scheme`。独立 profile 和临时验收城市使用默认的系统打光。RefRain 从媒体条件读出打光，自己的外观入口将它应用到根元素上的 `data-theme`。探针读回页面实际算出的 `color-scheme`。直接写根属性会和晚到的外观更新竞争，内部夹具也选不中 `:root[data-theme="light"]`。

**这一次量的是不是这一次要的，由页面自己回答。** 探针返回引擎是否报告 `forced-colors: active`，以及根元素算出的 `color-scheme`。在读取布局与颜色性质之前核对条件，条件不符即失败。强制色只核对强制状态，亮度由系统控制。

**任何计算出的 `overflow-x`／`overflow-y` 为 `auto` 或 `scroll` 的元素一律入测。** 探针量的是地标、标题、控件与带 `role` 的元素；只量这些时，一个裸 `div` 滚动盒对本门不存在，盒里的元素拿外面一个不滚动的容器当容器，表多一行就被判红。滚动盒入测之后，「最近的受测祖先」在有滚动盒时就是那个滚动盒，容纳性按它判，且只豁免它滚动的那一轴。被击败的备选是给滚动盒加 `role="region" tabindex=0` 让它入测：那要改产品代码，而且一个盒子只要挂上 `role` 就既被看见又被豁免，「表比盒宽」这类缺陷会一并从本门眼前拿走。键盘够不够得到一个滚动盒（WCAG 2.1.1）不归本门判。

**引擎没画的东西不量。** 收起的 `<details>` 里的内容仍报得出一个矩形，而那个矩形画在它展开后会去的地方之外（本仓的两处 TOML 预览各差一整个 section 的高度）；引擎跳过它们的布局并让 `checkVisibility()` 答 `false`，探针据此跳过。**这不是把一条缺陷藏起来**：一个人看不见的盒子压不到任何东西上面，而它展开后的位置要由一次展开着的夹具去量。

**`render` 的文件**（其余文件的归属见 `architecture.toml`）：

| 文件 | 它回答什么 |
|---|---|
| `Tools/xtask/src/render/pass.rs` | 一次开页是什么：三个宽度与高度（`NARROW`、`READING`、`WIDE`、`WIDTHS`、`PAINTED_AT`、`HEIGHT`）、亮度与强制色两个枚举（`Lighting`、`Colours`）、五次开页的名单与它们的自称（`Pass`、`PASSES`、`called`、`slug`）、页面回报的条件与对账（`Reported`、`disagrees`）、`--width` 的读法（`wanted`、`asked_for`） |
| `Tools/xtask/src/render/pass/tests.rs` | 五次开页的名单、自称，以及两条对账各自的正反例 |
| `Tools/xtask/src/render/probe.rs` | 那段量页面的脚本与它写读数的两个元素（`SINK`、`CONDITIONS`、`SETTLE_MS`、`PENDING`、`script`）；`engine.rs` 因此只管找引擎、开进程、把读数读回来 |
| `Tools/xtask/src/render/announced.rs` | 屏幕阅读器遇到的那三条：`every_control_is_announceable`、`every_landmark_is_named`、`one_first_heading` |
| `Tools/xtask/src/render/room.rs` | 字有没有地方站、弹层有没有地方开（§8-38）：`no_text_is_crushed`、`every_popover_shows_an_option` |
| `Tools/xtask/src/render/room/tests.rs` | 两条各自的正反例 |

**关门判据**：`cargo run -q -p xtask -- render` 五次开页全绿；只把引擎提供的亮度与当前遍请求相反，或让测量对象实际画出相反亮度，必须红在「页面画的不是这一次要的条件」上。强制色的引擎设置失效时，强制色那一次同样必须红（拒词：`the pass asked for forced colours and the engine drew the colours it authored`）。修改 `PASSES` 里期望的 `Lighting` 会一并修改请求和核对条件，不能作为反例。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-18 客户端包的一个家：产品的 build script 说它叫什么

**一个目录，写者一个读者三个。** `RefRain/vite.config.ts` 写出那个目录，`Sprawling/app/build.rs` 嵌入它，`xtask::render` 打开它，`xtask::budget` 称它。四处各写一份时，改 `outDir` 之后没有一处会红：build script 走 placeholder 只打一条 warning，两道门各自找不到对象，直到有人下载到一个只有空白页的二进制——这正是「找不到输入就变绿」那一类失效（§8-13）。

**权威落在 `Sprawling/app/build.rs` 的 `BUNDLE_DIR`，它的值是相对 `sprawling` 包目录、以 `/` 分段的路径 `web-dist`，判据两条。** 谁先需要它：任何一次 `cargo build` 都要先由 build script 找到那个目录，而门跑在其后。谁能被另一个引用：build script 是**唯一一个在已发布树里仍要工作的读者**——`release::is_scaffolding` 把 `Tools/xtask/` 留在机器上，crates.io 上的 `.crate` 里也只有这个包自己的文件，所以一个住在 `xtask` 的常量在那两棵树上根本不存在，而反方向可行——`xtask::bundle` 用 `syn` 从 build script 里读出这个常量。故 `xtask` 侧零副本：`bundle::stated_path` 把它接在 build script 所在的目录后面，交出仓库相对的整条路径 `Sprawling/app/web-dist`；`render`、`budget` 与 `shots` 都调 `bundle::dist(root)`，它把这条路径逐段接在工作区根上。

**包体在包里，因为 crates.io 上只有包。** `cargo package` 只把包目录里的文件打进 `.crate`，验证构建与 `cargo install` 都在那份解开的包里跑 `build.rs`；包体落在工作区的 `target/` 下时，从 crates.io 装出来的二进制只带占位页。`sprawling` 的清单用 `include` 把被 `.gitignore` 挡掉的 `web-dist/` 收进包（`Sprawling/app/Spec.lean` §8-157）。

**另外两处用另一门语言写，由闸断言相等而不代写**：`RefRain/vite.config.ts` 与 `justfile` 必须拼出 `stated_path` 交出的那条仓库相对路径，不然 `artifact` 门红。一道门不改别人的打包器配置。**判的是整条路径而不只是目录名**：父目录若在各处各写一份，名字对得上而位置对不上，门仍是绿的。

**包的位置与 cargo 的输出目录无关。** 客户端包是 bun 的产物，`build.rs` 不读 `CARGO_TARGET_DIR`，只在自己的包目录下找 `BUNDLE_DIR`（`Sprawling/app/Spec.lean` §8-83）。若让三个读者都跟随 cargo 的目标目录，每个读者都要复刻 cargo 解析它的规则（环境变量、`build.target-dir`、相对路径按当前目录解析），而这三份复刻用两门语言写，没有门能判它们相等。

**扫描面不进它**：`web-dist` 是 `walk::SKIP_DIRS` 的第五个名字，与 `target` 同为构建目录（§8「扫描面」一节）；不跳过时，`release`、`secret`、`header` 会把 Vite 压过的 JavaScript 当成入库对象来判。

**`render` 的 `location` 因此少了一段前缀**：一处版面违规现在报 `#/gallery <这一次开页>`，不再抄一份构建目录——那条读数对着的是画出来的页面，不是盘上的某个文件。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-19 `xtask::platform`：一张平台表，四份用别的语言写的抄件

**五个家，只有两个之间有过任何约束。** `channel.rs` 的 `ROWS`、`Tools/xtask/src/channel/shim.js` 的 `PLATFORMS`、`install.sh` 的后缀表、`install.ps1` 的后缀、`.github/workflows/release.yml` 的 `archive` 矩阵，说的都是同一件事：这个项目为哪些平台构建，每份归档叫什么名字。**已经分叉过**：`install.sh` 提供的 `-linux-x86_64.zip` 对应一个矩阵从不产出的归档，于是一台 Linux 机器被指去下载一个不存在的资产。

**权威是 `Tools/xtask/src/platform.rs` 的 `PLATFORMS`**，每行携七个拼法：归档后缀、runner 镜像、`--target`（主机构建为空串）、npm 包名、npm 的 `os`／`cpu`、归档里可执行文件的名字。`channel` 改用它，`Row` 这个第二个类型随之删除。Mei 的根名 `MEI_ROOT_PACKAGE`、归档前缀 `MEI_ARCHIVE_PREFIX`、二进制名 `MEI_BINARY`／`CALYX_BINARY` 与 `mei_package(row)`、`mei_binary(row)`、`calyx_binary(row)` 也住在这里：前者从同一行的 `os`／`cpu`
给出 Windows／macOS／Linux 平台包，后两者给出归档内无头核与交互面文件名（Windows 为
`mei.exe`／`calyx.exe`），不另建平台表。

**三条断言挂在 `artifact` 门下，不新建门。** 挂 `artifact` 而不挂 `release` 的理由是 §1 的门表早已把「发布档的形状：平台三元组、归档命名」写在 `artifact` 那一行——写进 `release` 会让同一个责任有两个家，并让那一行继续说一件不真的话。三条：

1. **矩阵**：`release.yml` 的 `- os:`／`target:` 成对读出，与 `(runner, cargo_target)` 集合双向相等。
2. **shim**：`Tools/xtask/src/channel/shim.js` 的 `PLATFORMS` 每个条目读成「键、包、可执行文件」，与 `("<os> <cpu>", package, binary)` 双向相等；`MEI_PLATFORMS` 每个条目读成「键、包、core、face」，与 `("<os> <cpu>", mei_package, mei_binary, calyx_binary)` 双向相等；产品选择器还必须认出 `MEI_ROOT_PACKAGE`。读的是对象本身（按深度切条目、按引号忽略字符串里的括号），不是它的行：`bun fmt` 会把一行放不下的条目折成多行，按行读会在那一刻报整张表都缺。
3. **写全的后缀**：`release.yml`、`install.sh`、`install.ps1`、`Sprawling/app/Cargo.toml`（`[package.metadata.binstall]` 的各行）里每一个**写全**的归档后缀，必须是某一行的后缀。

**只判写全的那些，插值拼出来的不判。** `"-${os}-${arch}.zip"` 不是一个可比对的拼法，猜它就会判错一份正确的脚本。这是漏报而非误报，也是赔得起的那一半：拼错的归档名是已经发生过的缺陷，而插值拼出来的那个由下载本身拒绝，并告诉读者这次发布实际带了什么。

**登记表 `[archive_naming.predating]` 与另三张同形，且自清理。** 表上现有一行：`install.sh` 那个「留给将来某个 gnu 构建」的后缀。它记在册上而不是当场变红，因为划掉它是对一份不在本次改动范围内的文件动一行；**两个方向都会让它过期**——某一行平台表认领了那个后缀，或者再没有人拼它。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! D31 `channel` 的主入口与运行时入口

本节描述 `Tools/xtask/src/package.rs`、`Tools/xtask/src/channel.rs`、
`Tools/xtask/src/channel/shim.js` 与 `Tools/xtask/src/channel/launcher.cmd` 的包接口，
不是形式证明。`channel::run(root, tag, assets, out) -> Result<String, XtaskError>` 读取平台表
以及 `sprawling-*`、`mei-*` 两族归档，将实际二进制字节交给平台包；Unix 的执行权限来自
ZIP 成员，缺少执行位拒绝打包。任一产品缺归档、或 Mei／sprawling 平台不受支持
都拒绝，不静默发布缺一块的根包。AUR 仍只从 `sprawling-*` 归档生成。

`cargo xtask package --mei [--target <triple>]` 组装 `mei-<version>-<label>.zip`，内含
`mei`（Windows 为 `mei.exe`）、`calyx`（Windows 为 `calyx.exe`）、`Mei/README.md` 与
`LICENSE`；不带 `--mei` 的既有入口与 sprawling 归档不变。`just dist-mei` 构建
`sprawling-mei` 与 `sprawling-calyx`。Mei 归档在 source／curated 构建的平台表三行生成
（Windows x64、macOS arm64、Linux x64 musl）；nightly 仍只有一份 sprawling 归档。
npm 根包是 `sprawling` 与 `@sprawling/mei`，Mei 平台包是
`@sprawling/mei-windows-x64`、`@sprawling/mei-darwin-arm64` 与
`@sprawling/mei-linux-x64-musl`；裸名 `mei` 在 npm 和 crates.io 均已被占用，crate 名保持
`sprawling-mei`。

根包描述读取工作区或 `Mei/Cargo.toml` 的 description，不在打包器另写产品文案。
sprawling 根包主 bin 指向 `bin/sprawling.js`，Mei 根包两个产品 bin：`mei`→`bin/mei.js`、
`calyx`→`bin/calyx.js`；二者 shebang 均为 `#!/usr/bin/env bun`，内容同一份 `SHIM`，
不生成 `mei-runtime` 或 `.cmd`。`SHIM` 从自身 `package.json` 辨认产品与平台表，只定位
已装平台包并启动子进程，传递参数、退出状态和 Unix 终止信号。对 `@sprawling/mei`：入口名
为 `calyx` 时恒 exec 同包 `calyx` 并把 `MEI_BIN` 设为无头核；入口名为 `mei` 时，argv 含
`-p`／`--resume`／`--acp` 或 stdin 非 TTY 则 exec 无头核，否则 exec `calyx` 并设 `MEI_BIN`。
Mei 的 npm 入口要求 Bun，与文档的 `bunx` 前提一致；npm exec 可调用同一入口，但不因此支持
无 Bun 的机器。安装来源只由已有明确元数据与缓存目录辨认，运行时不是安装器。

主安装面是根包 `bin` 字段：Bun／npm 把 `mei`／`calyx` 链进 global bin，**不依赖**生命周期
脚本。`bin/postinstall.js`（`scripts.postinstall`）是附加辅助：在 Bun 实际执行该脚本时，
① 仅当 `~/.local` 下 bin 目录中目标不存在或已是本包指向同 shim 的链／包装器时才刷新，否则
保留并提示冲突（不得删 `cargo install` 等外来命令）；② 写入 `#!/bin/sh`／cmd 包装器，以绝对
路径 `exec` 当前 `bun` 与 shim，使冷壳在 PATH 无 `bun` 时仍可启动（禁止复制 shim 字节，以免
`require` 基准漂到用户 bin）；③ 若 Bun global bin 与已成功写入的用户 bin 均不在 `PATH`，打印
Claude 级「Fix your PATH」（可复制 session `export`／`$env:Path`，并注明持久化需人写入启动
文件；含 `bun pm bin --global`）。脚本跳过时，人仍靠 global bin + 该 Fix-PATH 文案（README）
完成冷启动。不改 shell profile、不改系统 PATH 注册表。

发布顺序保持平台 npm 包、两个 npm 根包、crates.io：根包的可选依赖先存在，crates.io
仍在其它渠道之后，因为其版本不可替换。首次出现的 npm 包与 crate 先由有权限的人完成
首次发布并登记这一 workflow 的 trusted publisher；以后同一 Tag 的发布才由 OIDC 接管。

参数与理由：Bun 官方 `bunx` 合同支持以 `bun` shebang 固定运行时。产品双 bin（`mei`+`calyx`）
对齐「装完即可打两个名字」的验收，与已复现失败的「`mei`+自定义 `mei-runtime` 解释器」不同。
用户 bin 包装器与 Fix-PATH 文案解决杀进程／新壳后 Bun global bin 不在登录 PATH 的冷启动
缺口，且不碰 profile。被否：双 bin + 自定义运行时（已复现不能启动）；`node` shebang（只装
Bun 的用户仍失败）；只在 JavaScript 中检测 Bun；推断执行 JavaScript 的运行时就是安装器；
为 Mei 复制第二份路由逻辑（入口名分支留在同一 `SHIM`）；把 Mei 塞进 sprawling 归档或 npm
根包；只发无头核而把交互推给人手写 `MEI_BIN`；安装时静默改 shell profile。
-/

/-! ### 8-20 `argument_count` 的豁免表自清理，与一个地址上的两个函数

**参数登记表与 `boundary` 的登记表一样自清理。** `boundary.predating` 会把修好的行报出来；参数表若只用于跳过，一条签名修到预算以内、或者那个函数被删掉之后，豁免行会永远留着，并在任何人重造同名函数时静默重新授权。故 `length::check` 有一条回收路径 `spent_signatures`，拒词三段与 `boundary` 的逐字相同。

**一个地址可以住着两个函数。** 登记表的键是 `文件路径::函数名`，而同一个文件里可以有两个同名的 `new`（各属一个 `impl`）。若按解析顺序让后一个覆盖前一个，一条仍然有效的豁免会被报成已花掉，划掉它就会放那条超标的签名过门。**判据取同一地址上最宽的那一条**：一个地址只有在它上面没有任何函数超标时才算花掉。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-21 `wire-ts` 发出 `CITY_RUN`

`RunId::CITY`（nil uuid）标记城一级的记录，而 `RefRain/src/core/belief.ts` 手写了一个同名常量——一个把它拼错的客户端会把每一条城级记录折进一个不存在的 run。生成器因此多发一条：`export const CITY_RUN`，取自 `kernel::RunId::CITY`，与 `WIRE_V`、`WIRE_HASH` 同处文件开头。三者总是一起走且从不被单独选择，故作为一个值 `Constants` 走（`wire_ts.rs` 定义，`emit` 消费），而不是把 `emit` 的参数表加到四个。

客户端从 `wire.ts` 导入 `CITY_RUN`（`RefRain/src/core/belief.ts`），不自写这个常量。

同一条理由也管默认的思考档：`export const DEFAULT_EFFORT`，取自 `kernel::consts_policy::DEFAULT_EFFORT` 的线上拼法（`Effort::as_str`）。选择器标出一次请求会用的档（`RefRain/src/views/talk/picker.ts` 的 `usedLevel`），一份自写的副本在内核改了默认档之后会标出城已经不发的那一档。它是 `Constants` 的一个字段，与其余几样同处文件开头。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-22 `architecture`：机器拓扑（形状 6 数据面）

`architecture::topology(root: &Path) -> Result<Topology, XtaskError>` 从 `architecture.toml` 读取
`[topology]`。三项均为必填：`[topology.crates]` 以 package 的 lib 名（无 lib 时用包名）映射到允许依赖的同类名称集合，
`[topology.directions]` 以仓库相对的模块路径映射到禁止生产代码命名的 Rust 路径集合，
`seams` 是允许声明 `pub trait` 的仓库相对 Rust 文件路径集合。表或字段缺失、形状错误或拓扑内有未知字段均报
`XtaskError::Doc`，位置为 `architecture.toml`。

D69 **架构拓扑由一个类型化表提供给所有机器读者。** `depmap`、`docnum` 的图和 crate 表、`spec` 的跨包导入判定
共享同一读取入口。理由：Markdown 的编号、围栏和表格属于展示，编辑展示时不应同时改变门的输入。
被否：保留机器围栏并生成 TOML；这仍把编排文档变成执行前提。
`cargo xtask gates depmap docnum spec` 验证拓扑、生成引用与跨包导入；
`cargo test --locked -p xtask depmap` 验证越界依赖、模块方向、公开 trait 和无 Markdown 时的读取。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-23 归档里有什么，由一张表说了算（形状 2 值）

**归档里有什么是一个穷举的类型，不取决于 `target/` 里恰好有什么。** 若按盘上有没有那个文件决定，没跑过 `just sbom` 的树打出来的归档会少一项，且一句都不说，同一个 tag 的两次打包对「里面有什么」各执一词。**`Packaged` 三个变体穷举**（`Binary`｜`Document { name, source }`｜`Sbom`），缺哪一项就带着写它的那条 recipe 拒绝。可执行位随变体走，不由「名字是不是 `sprawling`」判。

**归档里那个可执行文件叫什么，向平台表要**（§8-19）：那张表有 `binary` 一列，打包器不另用 `cfg!(windows)` 或「三元组里含不含 `windows`」再判一次。打包器按即将写下的归档名 `-<label>.zip` 向 `platform::with_suffix` 取行；**本次发布不出这份归档的目标被拒绝**，这正是平台表为自己写下的政策。

**发布二进制不再携带 Wasmtime 执行引擎**：wasip1／`sandbox` feature／`carries_engine` 已退役。Python 臂依赖宿主解释器（`SPRAWLING_PYTHON` 或 PATH），围栏由楼臂提供；`package` 仍用 `budget::carries_client` 核对客户端捆绑，不再核对引擎字节。

**发行归档还不带 cargo 包的许可原文。** 归档带 `LICENSE`（本仓库的 MPL-2.0）与 CycloneDX 物料清单；清单列出每个 cargo 包的名字、版本与 SPDX 标识，不带 MIT 与 Apache-2.0 要求随分发附上的版权与许可原文。npm 那一半由客户端产物里的 `THIRD-PARTY-NOTICES.txt` 随二进制发出（client D13）。cargo 这一半缺的是：一个从 `cargo metadata` 的 `manifest_path` 旁读许可文件、按正文去重后写出的步骤，与 `Packaged` 里带着它的一个变体。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-24 `wording` 读 `.ts`：一个不画画的模块也说话（形状 1 判定）

**一个人被城拒绝时读到的那句话住在 `core/` 里，那里一行标记都没有**：只读标记的话，「每一个读者拿到的词都来自 `lang.json`」这条规则会漏掉它最容易被违反的那一半。

**两个位置，都是一次拒绝**：写给 `action`／`subject`／`recovery`／`reason` 的字面量（拒绝被造出来的形状），与传给本模块声明为返回 `AxError` 的函数的字面量（拒绝被造出来的方式）。返回类型由扫描器自己认，不在门里养一份函数名单。机器要的字节——wire 值、存储键、导入路径、类名——三者都不在这两个座位上。

**已知的限**：一句话经两跳函数传进来时，只在外层那一跳被读到；再宽就需要类型检查器已经有的调用图，而这是一个扫描器。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-25 体积与依赖数都只报告，不设门（定规）

**体积是读数，不是门（定规）。** 运行速度先于体积：一个更大却答得更快的二进制是更好的二进制，所以构建产物的字节（`frontend_artifact`、`release_binary`）由 `cargo xtask budget` 印出、`docnum` 引进文档，门不拒绝任何体积。这两行写 `budget_bytes`（设计给的上限，供报告与文档的余量读数）与 `best_bytes`（最近记下的读数），不写 `slack_bytes`，`status` 写「reported, not gated」。门仍按 `status = "gated"` 且三键齐全来挑要称的行；今天没有这样的行，所以那段按字节称重的代码不称任何行。

**依赖数在读取时从锁文件计算。** `cargo xtask budget` 在 `[dependency_count]` 那一行报告 `Cargo.lock` 中的包数，包括工作区成员。文档指向命令，锁文件的变动随即反映在报告里。包数只说明图的大小，删除哪一个包能提高透明度仍需逐项判断。**被否的备选**：在文档保存计数并用 `docnum` 核对。依赖更新器只改锁文件时，这会把可读取的事实变成合入条件，即使新锁文件生成的读数完全正确。


**报告的形状。** 写着三个字节键且 `status = "gated"` 的行进报告开头那张表；其余每一行印成 `名字: 读数 — status`，读数只在 `measure` 认得这个名字时出现（今天只有 `dependency_count`），认不得的行照旧只印 `status`——量不出的数不能印成 0。

**重开参数**：人撤回这条定规，或出现一个按包数计价的外部约束（例如发行件要为每个包附一份逐包审计）。

**账本追加的 p99 不另立一行**：它已经住在 `[ledger_append]` 的 `budget_p99_us` 里并带着读数；再立一行就是同一个数两个家，而两个家会在不同的日子被不同的人改。**视图重建的每 MB 读数**住 `[views_rebuild_per_mb]`。**派活前置**（`[prepare_dispatch]`）先量后门：预算若写在读数之前，它要么形同虚设，要么挡住正是要修它的那次改动。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-26 `survey`：一页画出来之后才有的那些事实

**它量的是布局跑完才诞生的事实，别的一概不量。** 间隙在不在刻度上、颜色是不是 token，读源码就能判（`color` 门读的就是这一类，Tailwind 的方括号值同理）；**两个盒子对不对齐、一行字有没有活着出容器、声明的词里有几个真被画出来**，级联跑完之前谁都不知道。定义里没有 CSS、没有 DOM、没有 Tailwind，所以换一个采集层（桌面控件树、原生视图）填同一份记录，每一条判定原样成立。

**「应该是多少」只有两个来源，按优先级。** 一是页面自己声明的词汇表，运行时从根元素上读回来（`--color-*`／`--text-*`／`--spacing-*`，探针把每个值按浏览器会画的样子解析一遍）；二是**合群判据**——七个盒子的左边在 56、第八个在 58，七票对一票，56 是这一列的事实，58 是一个错字。没有第三份理想设计稿，因为那张稿不存在。

**报告是一次编辑，不是一句抱怨。** 每条读数带着**要写下的那个值**；三十个盒子画同一个未声明的颜色是**一处编辑三十个站点**，不是三十条发现。干净即空：不打印「检查了 847 个元素，0 个问题」，一个人的环视免费，Agent 看一眼要付钱。

**组的顺序是谁使谁失效，不是严重度**：`paint → type → text → edge`。颜色不移动盒子，字号移动行，被裁的文字改变盒子，对齐是前三者的下游；顺序由报告给出，不指望读者自己推。

**三条几何判定从 `render` 迁进来，这是本节存在的第一理由。** `one_left_edge`、`rows_share_a_first_mark`、`nothing_escapes_what_holds_it` 本来写在用它们的那道门旁边——**一页的几何有两个家，正是这件量具要消灭的缺陷**。现在判定只有一处，门是它的消费者。

**门判什么与量具量什么，由 `Standing` 一处分开。** `Refused` 的读数停构建，`Noted` 的读数报给人。理由写在类型上：一件量具装上去当天就把树弄红，是一件会被关掉的量具；而它要求的修改多半是设计裁决，不是缺陷。

**取样面扩大了，门的判定面没有跟着扩大。** 判定要读颜色与被裁的文字，就得量到每一个承载文字的盒子，而门的容纳性判定本来只看「页面的骨架」（区域、控件、标题，以及任何 `overflow` 不是 `visible` 的盒子）。`Sampled { Frame, Words }` 把这件事写在记录上一次：骨架上的越界仍然停构建，取样面新收进来的文字盒子上的越界只报给人。**不写这一格，一次取样面的扩大就会让一道门在它从未判过的东西上变红。**

**容纳性只判「外露」**：`overflow: hidden` 的盒子与滚动盒一样在自己边界上把内容切掉，**什么都没画到外面**；只豁免 `auto`／`scroll` 会把每一个被裁的行读成一个画到邻居身上的盒子。`Overflow { Shows, Clips, Scrolls }` 三态，只判 `Shows`。

**被裁成一个像素的盒子不参与任何几何判定。** 那是页面把一句话只交给读屏器的写法（`sr-only`），它什么也没画，所以既不可能画到邻居身上、也不可能裁掉谁在读的字、更没有边可对齐；`Drawn::shows()` 与 `Drawn::drawn()` 因此是两个问题——它仍然是一个必须有可及名的控件。

**强制色那一趟不判颜色。** 强制色模式用系统的颜色替换掉样式表声明的每一个颜色，此时问「画出来的是不是声明的那些」，是拿一页去比一份被刻意推翻的调色板，答案是整页。`PaintSource { ThePage, TheSystem }` 写在被量的那一页上。

**对比度不在这一档。** 本仓已有一份对比度模型（`xtask::color::contrast`），标定在单色轴上两个**声明的 token** 之间；把屏幕上画出来的一对颜色接进去，要动一处本次改动不拥有的可见性，而在这里另写一个公式就是这件量具自己反对的第二权威。**本档的可读性只量布局造成的那一种：一个盒子把自己的文字切掉又不画任何记号。** 缺的那一半登记为债（F 章），不以一份副本补上。

**住处与称呼。** 阶段一住 `Tools/xtask/src/survey/`，不进产品二进制、不动 wire、不加 `Verb`、不进 `runtime::catalog` 的 `tool_defs`。**它不是一个子命令**：`gates` 那张数组与 `TOOLS` 那张数组各自是自己那件事的唯一权威，为一件还没证明自己的量具各加一行，是在有消费者之前先造 API；`cargo xtask render --survey` 是它的入口，`--route <fragment>` 换一页来量，两个开关都由 `render` 自己读，理由与 `--width` 同（§8-17）。

**探针的记录是一句话，写者与读者同住。** `probe.rs` 生成那段脚本，`probe/read.rs` 读它写下的每一个字段——记录是一行按位置排的字段、背后没有 schema，一边插一个字段而另一边不插，后面每一个字段都会静悄悄错位，而门会继续报出一批已经名不副实的数。父子同住是这里能拿到的全部防御。

**颜色经一个 1×1 的画布取，不自己解析。** 本仓的计算值序列化成 `oklch(…)`，手写一份颜色文法的解析器就是给一份还在长的规范写第二个实现；把值画进画布再读回四个字节，拿到的正是屏幕会收到的那个颜色，且对引擎认得的每一种写法都成立。α 通道按 `src-over` 向祖先合成；链路上出现背景图、混合模式、滤镜或背景滤镜时，答案从文档里推不出来，记录**不带颜色**而不是带一个错的。

**探针读不出声明的词就报错，不静默判。** 词汇表为空会把页上每一个颜色都读成未声明，于是空词汇表是一次「量不了」（退出码 2），不是一页干净。这与 §8-13 点名要避的那一类失效同形。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-28 `features` 那三条命令写在 `justfile` 一处，CI 调它

**决定**：这个仓库对 feature 组合的检查是 `just features` 那三条命令——工作区在默认 feature 集上（`--all-targets`，故测试目标也进编译）；`sprawling` 关掉默认 feature，也就是不带执行引擎的那一份二进制（`sandbox` 是默认 feature 之后，别的命令都不再编译它）；以及 `wire` 关掉 `server`。`ci.yml` 的 Windows features 作业调用这条 recipe，`clippy` 汇合它与 Windows clippy 的判定。

**为什么**：同一个检查写过三遍时它们真的分叉了——CI 那一遍少了 `--all-targets`，于是本地门红的那棵树在 CI 上是绿的；三处又各自声称「别的命令都不编译这一份」，而三句话合起来互相证伪。`--all-targets` 是非对称的那一半：`cargo check` 单独一条不编译测试目标，而 `refusal_matrix` 曾在未声明 gate 的情况下用 `#[cfg(feature = "conformance")]` 的项，唯一编译过它的配置是 `--all-features`。

**败给的方案**：在 `ci.yml` 里照抄那两条命令，附一句「与 `justfile` 保持一致」。那正是分叉发生时的写法，而没有任何东西会注意到它们不再一致。

D27 **验证编排只住 `.github/workflows/ci.yml`，release 经 `workflow_call` 调同一提交的入口。** 本段描述 GitHub Actions 的调用契约，不是 Lean 证明；job 状态与矩阵完整性由 Actions 引擎提供。输入 `release-validation` 是默认 false 的 boolean，true 保持发行原有的阻塞范围：`changes` 照常起、只跳过它的路径过滤，Linux `core` 与条件 `proof` 不跑，其余 job 与普通 CI 共用 recipes、矩阵和准备步骤。`changes` 不整条跳过，因为一个在某条 `needs` 为 skipped 时靠 `always()` 起跑的 job 不会把 outputs 交给下游：一份最小 workflow 证明过，consumer 的 `fromJSON(needs.<job>.outputs.…)` 读到空串，job 以未展开的矩阵名 skipped；`test-build` 正是这样起跑的，而 `test-slice` 的矩阵取自 `test-build.outputs.slices`，所以 `changes` 在每条路径上都是一个成功的依赖。普通 CI 的路径条件与手动 proof 不变；扩大 core/proof 的发布阻塞范围须另有明确决定。`changes` 输出 `rust`（`Sprawling/**`／`Tools/**`／`Calyx/**`／`Mei/**`／工作区清单与会改变 Rust 检查的根文件、以及 `.github/workflows|actions`）、`client`（`RefRain/**` 与 `bunfig.toml`）、`lean`（`**/*.lean` 与 Lean 钉／lake 清单），并以 `code` 为二者之或，供仍要把「任一产品面」当作一票的读者。未触达 `rust` 的变更跳过 `clippy`、测试 archive／分片与 Linux `core`；未触达 `client` 的变更跳过 `swap` 与 `client`；未触达 `lean` 的变更跳过 `models`；仅文档与根散文仍只跑 `gates` 与 `supply`。`workflow_dispatch` 与 `release-validation` 跑满必需集。macOS 上的 `just check-core` 不在每条 PR 上跑：它与 macOS 源码门同住 `platforms.yml`，因为托管 macOS 是最长的单 job（约 7–10 min）、不是分支保护必过项，却占满并发并拖长整次 workflow；ubuntu 上的 `core` 仍随 `rust` 在 ci 里跑。`gates` 拆成 `gates-sources`（fmt、源码门、提交信息、Zig leaf 自测）与 `gates-artifacts`（bundle 上的 render／npm／budget），二者并行，再由同名汇总 job `gates` 对分支保护与 `validation` 交一张票——与 `test` 汇总同构；Zig 全局缓存只在 `gates-sources` 开关。standalone fuzz 的 `cargo check` 离开 `clippy` 岗位，改由 `nightly.yml` 的 fuzz 岗位在跑 sanitizer 之前做稳定编译，以免每条 PR 在 clippy 缓存上再付约 78 s。分片优先用已安装的 `cargo-nextest nextest` 执行 archive。`plain` 片的测试会间接调用 Cargo，故在 fan-out 前串行执行一次 `cargo -vV`，避免 Windows 上并发触发 rustup 安装。`validation` 经 `needs` 汇合 `changes` 与各重作业：`gates` 与 `supply` 必须 success；其余汇合项允许因路径过滤而为 skipped；`changes` 自身 failure／cancelled，以及因依赖失败而被跳过的分片，仍拒绝。分片共用本轮 `test-build` 的 archive；`justfile` 的 `test-slice-plan` 是分片名称与 nextest filterset 的唯一权威，CI 使用该 recipe 输出的矩阵，release 不另写检查清单。构建作业用 archive 的完整 nextest JSON 清单与每个 filterset 的清单比较 `(binary-id, test name)`，包括 ignored 项；未分配、重复分配或清单外的项都失败，只有覆盖验证成功才输出矩阵。filterset 由两层组成：part 是互不相交的测试集合——trybuild 按 package 分开，citysim 独立，其余 unit 按 crate 分组、integration 按 package 分组，其他 kind 归入兜底 part；accounting 的 unit 场景按执行、协作及补集三个模块域分开，域的 module 名称只在 `test-slice-plan` 的 predicates 定义，补集从这些 predicates 生成。分片是一个 runner 承担的若干 part，按实测 nextest 时间凑成四片：Windows 托管 runner 上一个分片在第一个测试之前要付约 60 s 的准备，而多数 part 只跑 10–80 s，一 part 一 runner 时一轮 CI 起 31 个 job、其中 23 个 Windows，与账户约 20 个并发 job 的上限相撞，两轮并发即互相排队，而墙钟并不比四片短。accounting 的执行与协作两个域同在 `worker` 片且该片不带别的重 part，因为它们的文件写入与 worker 场景是一个 runner 最重的负载；`citysim` 与 accounting 补集、runtime、gateway 同在较轻的 `accounting` 片——两轮绿 CI 上 `worker` 约 424 s、`accounting` 约 178 s，把 `citysim` 留在 `worker` 会违反「不带别的重 part」并拉大片间差。新测试必须仍恰好落入一个 part，每个 part 恰好属于一个分片，recipe 对后者自查。

每个分片带一个 `environment`，同样只在 `test-slice-plan` 定义：`compile`（trybuild 自行编译，需要 Zig、registry、完整工具链与 trybuild 草稿缓存），`client`（xtask 测试读客户端依赖与 bundle、枚举锁定的 Cargo 依赖，runtime 测试在临时项目编译 Rust），`plain`（运行 archive 内的测试）。`compile` 和 `client` 在 Windows 工作盘准备钉住的默认工具链，并在启动测试前执行一次 `cargo fetch --locked`。只有 `compile` 安装 Zig。客户端构建把本轮 bundle、已安装的包清单与许可证归档一次；`gates-artifacts` 和 `client` 测试分片用同一 artifact ID 和 SHA-256 读取这些字节。分片等候测试 archive 与客户端输入，两者备齐即开始，render、npm、budget 与 crate-size 同时在独立 runner 判定，`gates` 收取它们的结果。一次冷 Windows 验证中，四个 trybuild 套件用 98 s，随后 wire 单独用 54 s。`accounting` 分片承接 wire，另外四个留在 `trybuild` 分片。各 runner 在自己的 `target/tests/trybuild` 中按顺序运行编译套件，先启动耗时测试以便其他测试同时运行。Windows 按分片名保存草稿缓存，Ubuntu core 与 macOS 各保存一条。

只需几秒工作的判定并入已经装好其工具的 job：fmt、读源码的门、提交信息与 Zig leaf 自测并入 `gates-sources`；bundle 门并入 `gates-artifacts`；各判定步骤以 `!cancelled()` 运行，一处红不遮住其余。`supply` 在 ubuntu 上跑，因为 `deny.toml` 不指定 target，cargo-deny 读的是所有平台的依赖图，判定与宿主无关，且它什么都不编译。被否：保留一 part 一 runner——墙钟没有缩短，排队变长；按 count 均分——把冷 trybuild 与 unit 混在一起，最慢一片由 trybuild 决定；把 macOS `check-core` 留在每条 PR 上——它不是必过项，却常是最长单 job，并与 Windows 测试链争并发。重开参数：并发 job 上限、单个分片的准备开销、某个 part 的实测时间显著变化，或分支保护把 macOS core 列为必过。

编译的 job 经 `.github/actions/toolchain` 装工具链：rustup home 放在 runner 的临时目录，里面只有 `rust-toolchain.toml` 钉住的那一个工具链，并设为默认（测试会在不受 `rust-toolchain.toml` 管辖的临时目录里运行 `cargo`）。原因是 Rust cache 把 rustup 装着的每个工具链都算进缓存键，镜像预装的 `stable` 因而也在键里：某次 ubuntu 镜像把 `stable` 从 1.98.1 换成 1.99.0 后，`core` 的键不再是 main 一小时前写下的那条，冷编译 474 s。在 Windows 上 Cargo home 移到工作盘（D:，checkout 所在）：托管 Windows runner 的系统盘 C: 写小文件慢得多，而 Cargo 在编译前要把构建读的每个 crate 解包进 `registry/src`，Rust cache 不保留这个目录。从 `Updating crates.io index` 到第一个 crate 开始编译，C: 上 test build 25 s、clippy 35 s，D: 上两者都是 9–10 s；trybuild 分片的 `cargo fetch`（含下载）从 49 s 降到 14–22 s。同理 bun 在 Windows 上下载到工作盘且不恢复缓存：88 MB 的缓存条目解包进 C: 的用户目录要 30 s，解包到 D: 是 6–7 s，而完全不用缓存的 `bun install` 是 7 s，条目在那里买不到时间。`proof` 不换：kani 缓存是对镜像自带的两个 home 写的。被否：`compile` 分片按 `Cargo.lock` 缓存 registry 的 index 与 crate 文件——Cargo home 在 D: 后，命中时恢复 3 s 加 `cargo fetch` 14 s，不缓存时两次读数 14 s 与 22 s，差别在 runner 波动之内，却多占一条 88 MB 的缓存；Dev Drive（ReFS）——test build 与分片要求同一 checkout 路径，换盘符要连带改 rust-cache 与全部分片，而 D: 已经拿到了这里量到的收益；直接卸载镜像的 `stable`——在 C: 上删文件同样慢，下一个预装工具链还会进键。重开参数：托管 runner 的磁盘布局，或 Rust cache 改变键的组成。

`test-build` 用 rust-lld（lld-link）链接，设在该 job 的 `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER`：archive 的链接产物以 `cargo nextest archive` 当时列出的为准（citysim 的场景集成测试收进一个 `scenarios` 二进制，避免十个几乎同依赖的集成测试各链一次）；热缓存下从第一个 workspace crate 开始编译到产出 archive，两次读数 171 s 与 194 s，link.exe 时为 201 s。这个 archive 只用于测试、不发布，发布产物由 `release.yml` 用 link.exe 构建，所以发布二进制的链接器不变；`.cargo/config.toml` 的 `/Brepro` lld-link 同样接受。`clippy` 不换：它只链接几个 build script，换链接器还会让缓存键变冷一次。被否：在 `.cargo/config.toml` 里全局设 linker——那会改变发布产物与 `xtask repro` 判定的那份字节。下一刀若要再减链接面，优先清点 `sprawling` 与 `wire` 顶层 `tests/*.rs`（各文件一个二进制），在不牺牲 nextest 过滤语义的前提下收进目录形集成测试。

`setup-zig` 的全局缓存只在 `gates-sources` 恢复与保存（`.github/actions/zig` 的输入 `cache`，缺省 false）：它每次运行、每个 job、每个 ref 都存一条约 17 MB 的新条目，而仓库缓存预算已满，每存一条就挤掉一条旧的。只有 `zig test`（`just check-desktop`）对着空的全局缓存要多编约一倍时间；`build.rs` 的 `build-lib` 对着空缓存只多几秒，与恢复（约 2 s）加保存（约 4 s）的代价相当。`cache-prune.yml` 在常规清理之后若总占用仍高于约 8.5 GB，再按创建时间删最旧的 `trybuild-`／`bun-`／`setup-zig-tarball-`／`setup-zig-cache-v2-`／`v0-rust-title-` 族条目，永不删 `warm-target-`、主 rust-cache 用途键、`elan-` 与 `kani-`，以免 10 GB 预算把 test-build 的热 target 挤掉。

`ci.yml` 与 `.github/actions/client-artifacts` 的开发工具安装只经 `.github/actions/ci-tools`：cache key 由 runner OS、规范化后的工具集合散列与该 action 全部输入文件的散列组成，action 内钉住的 install-action 版本因而也是键的一部分。精确命中时跳过 Release 下载并把缓存目录放进 PATH；未命中时仍由 install-action 下载、核对校验和，再只把本次声明的工具二进制复制进缓存目录，恢复后逐个以 `command -v` 验证。不得缓存整个 Cargo bin，以免 rustup 与未声明的工具进入条目。并发保存同一个键是良性竞争：保存步骤可以失败而 job 不受影响，因为缓存不是验证证据，下载与可执行性检查已经成功。条目很小，PR 也可以写入，其可见范围仍受 GitHub 的 PR cache 隔离；`cache-prune.yml` 把 `ci-tools-` 列为压力清理族。被否：每个 job 直接调 install-action——匿名 Release 下载反复返回 504 时，每个 job 各自支付指数退避，run 42580790431 的 test-build 仅安装就耗时 18 分 54 秒，而同一 PR 前一次运行为 25 秒；新增一个前置工具下载 job——所有验证被迫等待同一外部故障点，正常路径还多付 artifact 传递。重开参数：工具二进制不再能独立搬运，或 cache 的作用域与完整性规则改变。

`sprawling` 片的 SBOM 测试用 `cargo metadata --locked` 两次读依赖图，同片的 `exec_builds` 在临时工程调用默认 Cargo。在 Windows 系统盘上同时启动时，两项分别用时 146 s 和 159 s，故该片也在工作盘准备 registry 和默认工具链。`accounting` 片的 gateway/runtime 测试经 insta 调用 Cargo；run 42579606395 中并发触发 rustup 安装失败，故 `plain` 片在 fan-out 前串行预热 `cargo -vV`。`worker` 片当前没有这类调用，但不为它另增一种 environment：一片少一次秒级版本查询，抵不上把切片准备条件再拆一套接口的成本。重开参数：这些测试不再调用 Cargo，或出现了另一片也需要区分的准备要求。

不做的两项：让 `test-build` 不存缓存、另设只在 main 运行的 job 去写——只有 main 上 lockfile 或 manifest 变化的那一轮受益，而 main 的运行没人等，代价是每轮 main 多一个 Windows job；去重依赖版本——锁文件里 35 个名字有多个版本，没有一个能只靠 lockfile 更新消掉（每个依赖方都已是兼容范围内最新），唯一的 manifest 升级 comrak 0.55→0.56 消掉 phf 0.13 的四个 crate 却新增 fearless_simd、fearless_simd_macros 与 memchr-n，编译量不降。

`test-build` 的 Cargo 环境覆盖（两项 debug 与 linker）只在共享入口定义，main 与 tag 因而读同一种 test 缓存身份；gates/clippy/test 的用途仍各自独立，Rust cache 保持默认 workspace 产物清理，只有 main 写入。缓存恢复不是验证证据。release 调用的 concurrency 以 run id 隔离且不替代取消，普通 CI 仍按 ref 替代旧运行；release 对 ci.yml 的 verify 调用只有 contents read，不传 secrets。release 的 advisories 是本轮新读，发行 archive 仍并行构建，publish 等待 verify、advisories 与 archive 成功，发行消费者只下载 archive-*。verify/archive job 名与 Windows 签名输出 archive-Windows 的位置保留。

Windows 的 `clippy` 汇合 `just clippy` 与 `just features` 两个并行判定；Linux 的 `core (ubuntu-latest)` 汇合核心包测试、核心包 clippy 和 xtask 验证三项。xtask 自己的 runner 执行其 clippy、ci 测试和源码图。一次缓存命中的运行中，核心包 clippy 用 162 s，随后执行的 xtask 验证又用 104 s；两者均只读取本轮源码，可独立起跑。Windows 两项共享依赖缓存，由 clippy 在 main 写入。Linux lint 与测试的缓存分别按用途写入。理由是独立的编译配置和测试进程可以同时启动，串行执行会把后一个判定的时间加到前一个上。两个汇总都要求矩阵成功。`.config/nextest.toml` 控制分片内调度，单独修改它也触发 Rust 检查。发行的阻塞范围沿用 D27。

Windows 的 nextest archive 和 Linux 的核心测试分别从 Cargo 为本轮实际报告的构建单元保存热 target。源码清单取自编译前的检出。每次 main 保存时筛掉旧图留下的单元；文件指纹、构建脚本输出和本轮二进制随活跃单元一起保存。整棵 `target/debug` 反复叠加会让已删除的测试和旧依赖的产物占用后续每个 runner 的传输与解包时间。缓存恢复后仍编译归档、按测试身份核对完整性并运行每个分片。

`test-timings` 读取两份 `gh run view --json conclusion,headSha,startedAt,updatedAt,jobs` 的完整成功结果，对照全 CI、从 test build 启动到 test 汇总结束的测试链、构建与最长分片的 wall time，并逐片列出读数；排队计入全 CI 与测试链，不能从该差额推断分片算法的净收益。未成功或缺少构建、分片、test 汇总的输入不产生测量结论。

`release.yml` 的手动 `workflow_dispatch` 恒为只构建验证，必填 boolean 输入 `build-only` 缺省为 true；即使输入 false 或选择 tag，手动事件也不能执行 publish、channel、system-channels、crates 或取得这些发布 job 的 OIDC 权限。四处发布 job 都要求 push 事件且 ref 以 `refs/tags/v` 开头；tag push 保持既有发布政策。手动运行复用 verify、advisories 与 archive，不设 `SPRAWLING_RELEASE_TAG`，产物标识为源码构建；保留准确 commit/tree、归档摘要、耗时与缓存读数作为验证证据。本契约不改变 D27 的必需 job 集合、矩阵或失败／取消／缺席拒绝。Windows 一行只在仓库变量 `SIGNPATH_SIGNING_POLICY_SLUG` 有值时经 SignPath 签名（以工作区清单的版本与本次 commit、重跑次数命名并上传未签名的可执行文件，提交带 `version` 参数的签名请求，核对返回的签名；artifact configuration 以 `product-name="sprawling"` 与 `product-version="${version}"` 强制这两项元数据），变量未设时跳过这些步骤，打包 `just dist` 构建的未签名二进制；变量有值时推 tag 的运行只接受 Valid 且带时间戳的签名。手动运行是否只构建由事件边界决定，输入值不授予发布能力。

`workflow_call` 给 `channel=source|nightly`、`nightly-tag`、`source-sha` 与 `sign` 四个输入，让 nightly 与 `release-warm` 复用同一份 advisories、矩阵、打包与安装验收，而不复制它们。调用方若传入非空 `source-sha`，archive／advisories 的 checkout 钉在该提交，并在构建前核对 `HEAD`；`workflow_run` 触发的调用者自身的 `github.sha` 是默认分支尖端，不是绿 CI 的那次提交，所以保温路径必须传 `source-sha`。`channel` 是 `workflow_call` 的必填输入，push 或 dispatch 直接触发时不存在，所以 `release.yml` 用它判定「这次是被调用的」：被调用时 verify 跳过，签名只看 `sign` 输入（nightly 传 false），因为 reusable workflow 里的 `github.event_name` 是调用者的事件名，拿它区分不了被调用与直接触发。正式 publish、channel、system-channels、crates 仍只允许既有 tag push，nightly 事件下这些 job 不运行。GitHub 在执行条件的判定之前展开整个调用图，且权限沿调用链只能维持或下降，所以 nightly 的 archive 调用必须声明 `contents: write`、`id-token: write`、`attestations: write` 作为静态上限；否则正式 publish 与 channel 的声明会让整个运行在 prepare 前以 `startup_failure` 结束。上限不是构建 job 的实际授权：release 的 verify、advisories 与 archive 均显式限制为 `contents: read`，nightly 构建没有发布或 OIDC 权限，也不传 secrets。被否：只给调用方 `contents: read`，因为引擎不跳过尚未运行的嵌套权限检查；把上限直接留给构建 job 继承，因为编译不需要写权限。nightly 的 checkout `HEAD` 必须等于 `source-sha`，归档因此只来自身份命名的提交。zip 以完整 nightly tag 命名，跳过 npm/AUR 组装；两个安装验收以实际 nightly tag 与 `SPRAWLING_RELEASE_CHANNEL=nightly` 走生产安装器。正式 tag push 与手动 build-only 的身份、签名和验证边界不变。

release 的墙钟由 Windows archive 决定：冷构建时 `cargo build --release` 约 18 分钟，其中依赖编译约 9 分钟，最后约 9 分钟是 `sprawling` 的 fat LTO 单 codegen unit，只用一个核。发行 profile 不为提速改动（opt-level、LTO、codegen-units、strip 与压缩级别作用于发布的字节，是一条裁决），所以能省的是依赖编译与它周围的串行步骤。archive 的 Rust cache 只在 main 写入，tag 运行能读默认分支写下的缓存，而 tag 从不在 main 上运行：`release-warm.yml` 在 main 上的 `ci` 以 push 事件成功结束后，对照该提交相对其父提交的路径，若触达 `release_cache` 输入（锁文件、各 `Cargo.toml`、`rust-toolchain.toml`、`.cargo/**`），则以 `workflow_call`（`channel: source`，`sign: false`）调用 `release.yml`，写下三条 `release` 缓存供随后的 tag 运行读取；未触达那些输入的提交不重写缓存，因为依赖字节未变。`workflow_run` 对默认分支缓存默认只读，故该工作流显式 `cache-mode: write`，且 `decide` 仍只承认 push 且成功的 CI；调用方权限上限与 nightly 相同（`contents`／`id-token`／`attestations: write`），archive 自身仍为 `contents: read`。concurrency 组 `release-warm-main` 取 `cancel-in-progress: false` 与 `queue: max`，以免后到的不保温提交取消在飞或挤掉已排队的保温。保温与必需的 CI 检查分开，以免冷的 C 依赖或 archive 抖动把分支保护打红。人手仍可在即将打 tag 的 SHA 上 `workflow_dispatch` 一次只构建的 release.yml 作补强；符合条件的 main nightly archive 也会经同一条 `release` 键写入缓存。缓存键由 shared-key、runner 的 OS 与架构、已装工具链与 CARGO/CC/CFLAGS/CXX/CMAKE/RUST 前缀环境变量的散列、以及 manifest、Cargo.lock、`.cargo/config.toml`、`rust-toolchain.toml` 的散列组成，不含事件、ref 或矩阵 target，所以同一提交上的 dispatch 与 tag 算出同一个键。镜像自带的 stable 工具链也进键，而 GitHub 换镜像要几天、新旧 runner 混跑，所以 archive 用 runner 临时目录下自己的 `RUSTUP_HOME`，里面只有 `rust-toolchain.toml` 钉的那一个，键因此只随树变。`cache_hit` 只报精确键；manifest 在两次运行之间变了时，经不含 lockfile 散列的前缀仍能恢复，读数为 false。workspace crate 在保存前被清掉，fat LTO 链接每次都在本运行里做，复用的只是 cargo 以同样输入会编出同样字节的依赖。xtask 在 dev profile 下与发行构建并行编译：cargo 按 profile 目录各自加锁，两者互不等待，构建之后的 `cargo xtask sbom` 不再在关键路径上编译它。`just dist` 带 `--timings`，`cargo-timing.html` 随发行证据上传，供下一次判断分钟花在哪里。archive 与 CI 共用 `.github/actions/toolchain`，Windows 的 Cargo home 因而也位于前述测量更快的工作盘。客户端由 `.github/actions/client-artifacts` 以 `want=bundle` 准备：main 的 test-build 按全部 client 输入的散列写入 bundle，release 与 nightly 在相同输入上恢复，再以 `just --no-deps dist` 跳过且只跳过已经完成的 build-web 依赖；Cargo 构建与 SBOM 不变。advisories 与 `supply` 同理在 ubuntu 上跑，让出一个 Windows runner。被否：tag 运行也写缓存——tag 的缓存只有同一 tag 能读，写了没有读者，还占 10 GB 预算；分支上的 dispatch 写缓存——分支作用域的缓存 tag 读不到；把 npm 包的组装移到 publish 之前的 job——最多省约 40 s，而只在 tag 上运行的发布链无法由只构建运行验证，缺陷会留到真发版时才暴露。重开参数：GitHub 的缓存作用域规则、Windows 托管 runner 的核数、发行 profile，或 `--timings` 显示依赖之外的某一段成为大头。

被否：release 另抄 jobs 或 Cargo 命令，会再次分叉；缓存 composite action 在只有一个 test-build 定义时增加无用的接口；接受历史 CI 绿结果需要本方案没有的来源、时效与完整性协议。重开参数：发行要求 core/proof 阻塞，或确有跨运行结果复用需求。验证以两个 YAML 的解析、inputs/权限/needs、缓存环境唯一性与类型分片覆盖对照为本地边界；真实 cache hit、失败传播与耗时由 Actions 运行确认。

**只有一份**：`features` 不是门。`just check` 已经调这条 recipe，再在 `gates` 里跑同一条工作区检查就是同一次编译每轮跑两遍；只留 recipe 是一条裁决。
-/

/-! ### 8-29 发行件签名：Minisign 分离签名，验签先于落位（验签公钥侧与格式设计；不接签名动作）

**决定**：每份发行归档附一份 **Minisign 分离签名**，名为 `<归档名>.sig`，与归档同目录同版本发布。签名覆盖**归档字节本身**的 Blake2b-512 摘要，Ed25519 签名，载荷两行：`untrusted comment:` 行不参与判定，base64 体解出「算法标记 ＋ 8 字节 key id ＋ 64 字节签名」。三条安装通道——`install.sh`、`install.ps1`、`Tools/xtask/src/channel/shim.js`——都在落位或执行**之前**验签：签名验证通过且 sha256 与发布侧对拍一致才继续，两者缺一即拒收。验签公钥的**唯一权威家是树上的一个文件**（`signing/sprawling.pub`，只含公钥，可公开）；三条通道脚本各携一份钉扎副本，因为 `curl | sh` 读不到树，副本与权威文件的一致由一道 xtask 门对账（`8-11` 后缀表同族先例：明知两个家，就给它们一个对账门）。

**为什么**：sha256 与归档同道而来——发布 API 的 `digest` 字段和资产字节走同一条 TLS 通道，能改写归档的一方也能改写它旁边的摘要，所以「只比哈希」证明的是传输完整，不是来源。非对称签名把来源钉在树上那把公钥上：字节要变，签名就废；签名要换，就得拿到私钥。签名覆盖归档字节而不是清单或摘要文件，因为被保护的对象就是人要落位的那份东西。

**败给的方案**：不验签，只比哈希（`install.sh` 现在的形态）。败因即上面的同道问题——它把「来源」问题降级成「传输」问题，而发行件签名要答的恰恰是来源。sha256 对拍**保留**为第二层：它拦传输损伤与资产错配，且免费。**另一被败方案**是自定义签名格式，败因是自造格式的验证器要自己审，Minisign 的格式小到一次说得完，且有现成的参照验证器。

**签名端 stub 与开发期开关**：私钥托管尚未决定，本设计**不接签名动作**——`just dist` 不签任何东西，发行归档不带 `.sig`。验签侧先行落地，因此**无签名件恒拒收**，拒因指名验签失败与缺件：`verification failed: missing signature: <归档名>.sig`（拒收即声明，不降级、不放行）。开发期一条**显式开关** `SPRAWLING_ALLOW_UNSIGNED=1` 允许安装本地未签名构建；它不得出现在任何文档的默认路径、任何 CI、任何发布作业里，且开着时安装输出一行显式警告。私钥托管、谁签、泄露处置三项是 §3 意义上的开放问题：定下托管方式，签名动作才能接上。

**归档炸弹上限（本表是这四个数的唯一权威家；各执行点引本表，不自立数）**：

| 上限 | 值 | 参数 |
|---|---|---|
| 归档字节 | 512 MiB | 发行归档实测为数十 MiB；上限是炸弹防御不是预算（预算是 `budgets.toml` 那一族） |
| 解压总字节 | 2 GiB | 压缩比防御：上限按最坏压缩比放大约四倍，超限即拒收而不是截断 |
| 条目数 | 100 000 | 合法归档是「一个可执行 ＋ `dist/` 静态资产」，两位数条目；千倍余量 |
| 路径深度 | 16 | 参照实现无此项（它以「剥根 ＋ 拒绝越界分量」代之）；深度是拒绝穿越与嵌套炸弹的第一道形状检查，与剥根规则并用 |

条目类型只收普通文件与目录；符号链接、硬链接与其他类型一概拒收（参照实现同）。路径含 `..` 或绝对分量即拒收。**篡改一字节的归档必被拒收，且拒因指名验签失败**——这是本设计的验收线。
-/

/-! ### 8-30 `mem`：量一个说得出名字的进程，或自己起一座夹具城来量（形状 4 适配器）

**接口**（`just mem` 的量具，恒不入 `gates`）：

```text
cargo xtask mem <pid>          量一个正在跑的进程
cargo xtask mem                在临时目录 init 一座空城，serve 在回环口上，等它接受连接，静置 2 s 再量，然后停掉
cargo xtask mem --city <dir>   同上，但 serve 的是给出的那座城（大账本的启动峰值与稳定值由此读出）
```

```rust
enum Target { Pid(u32), Fixture(Fixture) }          // 没有「量自己」这个值
enum Fixture { EmptyCity, City(PathBuf) }
struct Counter { counter: &'static str, bytes: u64 } // 读数总带着它的计数器名
struct Reading { private: Counter, peak_private: Counter, working_set: Counter }
fn run(root: &Path, args: &[String]) -> Result<String, XtaskError>;
```

**三个计数器分开报**，因为它们回答三个问题：private 是这个进程独占、别人拿不走的字节（B 轴的边际 RAM 就是它）；peak private 是启动折叠这类尖峰付过的最高值；working set 含共享的映像页，而且系统会在进程什么都没做时把它修剪到接近零——它不能当「常驻」用，只作对照。每个平台用自己的词：

| 平台 | private | peak private | working set |
|---|---|---|---|
| Windows | `PrivateMemorySize64`（私有提交） | `PeakPagedMemorySize64`（峰值提交） | `WorkingSet64` |
| Linux | `smaps_rollup` 的 `Private_Clean`＋`Private_Dirty` | `status` 的 `VmHWM`（峰值常驻，含共享页） | `status` 的 `VmRSS` |
| macOS | `ps -o rss`（保守上界，共享页全计） | 同左 | 同左 |

**夹具城的二进制**：`$CARGO_TARGET_DIR`（未设时 `<root>/target`）下的 `release/sprawling`＋平台后缀；`just mem` 不带 pid 时先 `cargo build --release -p sprawling --locked`（`sandbox` 是默认 feature），所以量到的永远是这棵树建出来的、人下载的那个（citysim D9）。端口先由本进程在 `127.0.0.1:0` 上借一个再还回去；等待是按 5 ms 轮询连接，上限约 300 s：40 万条记录的城要先把整条 Ledger 折叠一遍才开始接受连接，在慢盘上是几十秒，而量具自己撞上的上限就是一次丢掉的读数。

**读数不带判词**：预算与读数住 `Tools/xtask/budgets.toml` 的按场景的行（`[resident_empty_idle]` 等），本命令只报它量到的三个数、pid 与量的是什么。

**失败**：`XtaskError::Io`（起进程、读计数器、建临时城）、`XtaskError::Cmd`（参数说不出要量什么、`init` 被拒、夹具城在期限内没有接受连接、二进制不在那里——恢复语指向手动跑同一条 `serve` 或 `just mem`）与 `XtaskError::Doc`（计数器读不懂）。

**决定**：不带 pid 时自己起一座夹具城，而不是量自己。**败给的方案**有两个：缺省量 `std::process::id()`，量到的是 xtask，登记簿里那行 idle 读数会比真正在 serve 的空城还低；没有 pid 就拒绝。它也改掉了错的读数，但「一座空城闲着占多少」是每次都要问的问题，让人自己先起一座城再抄 pid，等于把量具的一半交回给人。
-/

/-! ### 8-31 `gates` 并行判定，按门序报告（形状 1 判定）

**决定**：`gates::run` 把选中的每道门交给 `std::thread::scope` 里的一条线程，再按 `GATES` 的次序逐条 `join`，把 `(门名, 结论)` 依门序交给 `report::finish_all`。一条线程若 panic，那道门报 `could not judge`（`XtaskError::GatePanicked`，带 panic 的消息：载荷是 `&str` 或 `String` 时取其文字，否则写明载荷不是文字），其余各门照常出结论；消息随结论按门序印出，而不是只留在默认 panic 钩子乱序写进 stderr 的那一行里。

**为什么**：各门只读树、互不写同一处，判定时间彼此独立，串行时门阶段的墙钟是各门之和，并行时是最慢那一道。报告按门序而不按完成序，所以两次运行在同一棵树上的输出逐字相同。

**败给的方案**：线程池或 `rayon`。门只有二十来道、每道各跑一次，一门一线程已经是最短墙钟；池只增一个依赖。

**限制**：没有门起 cargo 编译，并行的上限是最慢那道纯读门。
-/

/-! ### 8-32 公开面没有基线命令（裁决）

**决定**：xtask 不保存也不比较任何 crate 的公开面基线；`Tools/xtask/` 下没有基线目录、没有渲染器钉子文件，nightly 工具链不为它安装。这是人的裁决：编译型语言的公开面由编译器守，不为它另设 nightly。

**为什么**：比较基线要一个带日期的 nightly rustdoc 加一个钉住版本的 cargo-public-api，两者任一浮动都会让一行源码没动的基线报漂移；它守的读者（`Tools/adversary/` 与客户端的 `wire.ts`）各自已有更近的守门：`wire.ts` 由 `wire-ts` 门对生成结果逐字比对，wire 的线形由 `Sprawling/wire/tests/wire_contract/main.rs` 的 schema golden 判，kernel 与 wire 的公开类型一变，下游 crate 不编译。

**败给的方案**：留着基线只给 kernel 与 wire、由夜间作业跑：每晚多装一个 nightly，换来的是一张已经由 golden 与编译器覆盖的差异表。

**重议条件**：某个 crate 发布到仓外、有本仓之外的编译读者时，重议为它恢复公开面的比较。
-/

/-! D71 **证明覆盖按身份登记。** `Tools/xtask/proofs.toml` 的必填 `[required]` 表将 Cargo 包名映射到 Kani harness 全名集合。
`cargo xtask gates proof` 比较登记与产品包源码 `#[kani::proof]` 的双向差集，报告每个缺失或未登记的身份。表形错误
报 `XtaskError::Doc`，路径指向登记表。CI 经 `cargo xtask proof` 从源码发现并运行 harness；`--list` 列出可执行项。
显式不证的决定仍记录在现有标记引用的规格。理由：移除一个证明并加入另一个能保持总数，却改变保证覆盖。被否：
从散文读取总数，或让发现的源码同时定义期望覆盖。前者丢失身份，后者无法辨认删除。
`cargo test --locked -p xtask proof` 在无架构文档的夹具上验证登记证明丢失与等量替换均触红。
-/

/-! ### 8-33 `depmap` 也读一个 crate 之内的方向（`depmap::directions`，形状 1 判定）

**接口**：`depmap` 除了 crate 边与 `pub trait`，再读 `[topology.directions]`；键为模块路径，值为 Rust 路径集合。模块路径是仓库相对、不带扩展名的路径（`Sprawling/accounting/src/views` 覆盖 `views.rs` 与 `views/` 下每个 `.rs`），右边是这个模块的产品代码永不写出的路径（`crate::assembly`）。违例报出文件与行号；表里点名的模块在树上不存在也是违例；拓扑表缺失或字段形状错误是文档错误（`XtaskError::Doc`），不当作「没什么可判」。

**读法**：按行读文本。注释行不算代码；测试不算产品代码：名为 `tests.rs` 或以 `_tests.rs` 结尾的文件（本仓把拆出去的测试模块命名为 `<主题>_tests.rs`，如 `views/standing_tests.rs`）、`tests` 目录下的文件、`#[cfg(test)]` 下的那个条目（以 `;` 结尾则一行，否则直到花括号闭合；数花括号之前先去掉本行的字符串与字符字面量，因为 `"{"` 里的花括号不开块，照数会让跳过延续到条目之后，把后面的产品代码悄悄漏判）都跳过，因为测试可以经装配点造夹具，而被测模块并不因此依赖装配点。路径按整段匹配，`crate::assembly_line` 不算 `crate::assembly`。读不出来的写法有四种：`use crate::{assembly, …}` 这种分组写法、`super::assembly` 与 `super::super::assembly` 这种相对路径、拆在几行上的路径、经另一模块 `pub(crate) use` 转出的装配点条目；跨行的字符串字面量里的花括号也照数。这是按行文本读法的代价，块里的路径按树上实际的写法登记；要堵上它们，改为用 `syn` 解析 `use` 树并把相对路径解析成 `crate::` 形式。

**决定**：模块方向写在 `architecture.toml` 的 `[topology.directions]`，由检查 crate 边的 `depmap` 门读取。**败给的方案**：一个在 sprawling 里扫自己源码的测试——它判的是树的形状而不是行为，放在被判的 crate 里会让产品 crate 知道自己的源码路径；也败给新开一道门，因为方向就是依赖图的一部分，门名册不必为它多一行。**重议条件**：某个 crate 的模块要按图而不是按禁止表来判（例如要求整个 crate 无环），那时改为从 `use` 解析出模块图。
-/

/-! ### 8-34 `xtask::attestation`：挂到 tag 上的每份归档都先有构件证明（形状 1 判定）

**要判的事实**：发布页上的每份归档都能用 `gh attestation verify <归档> --repo 2youg1/sprawling` 验出它出自本仓库的 `release.yml`。证明由 `actions/attest-build-provenance` 在发布 job 里生成，签名走 Sigstore 的无私钥流程（OIDC 令牌换短期证书），仓库里不存任何私钥。安装器照旧只比 sha256：`curl | sh` 不验签，文档也不这样宣称。

**权威**：`.github/workflows/release.yml` 与 `.github/workflows/nightly-release.yml` 里执行 `gh release create` 的那些 job。本模块只读它们，不生成它们；两份发布各自独立判定，另一份 job 的权限或证明不能替这一份抵账。nightly 先以 draft 附上同一批经证明的归档，读回齐全之后才公开；draft 未公开不改变旧版。

**接口**：`pub(crate) fn unattested(root: &Path) -> Result<Vec<Violation>, XtaskError>`，挂在 `artifact` 门下（与 §8-19 同理：发布档的形状本来就是 `artifact` 那一行的责任）。纯函数 `fn findings(workflow: &str) -> Vec<String>` 按形状逐行读，不引 YAML 解析器；每条发现是一句违规文字。失败：工作流读不到时返回 `XtaskError::Io`。

**四条断言**，都只在那个 job 的行范围内判（job 以两格缩进的 `名字:` 开头）。「执行 `gh release create` 的 job」指某一行去掉缩进后以这条命令开头的 job；注释里提到这条命令的行不算，否则前面某个 job 的一句注释就会把判定引到错的 job 上。「那一行挂上去的 glob」指这条命令连同它用行尾 `\` 续上的各行：发布命令本来就常折成多行，只读第一行会把写在续行上的 glob 当成没挂。

1. 该 job 的 `permissions` 写着 `id-token: write` 与 `attestations: write`。一个 job 声明了权限就得声明全部，缺哪一条证明步骤都会在服务端被拒，而那时归档已经构建完。
2. 该 job 有一步 `uses: actions/attest-build-provenance@…`。
3. 这一步的 `subject-path:` 与 `gh release create` 挂上去的 glob 逐字相同。两者分叉时，挂上去的归档里会有一份没有证明。
4. 证明那一步写在 `gh release create` 之前，所以一次发布挂出来的每份归档都已经有证明；反过来排，证明步骤失败时发布页上会留下没有证明的归档。

找不到执行 `gh release create` 的 job，本身就是一条发现，而不是「没什么可判」：静默通过会让整条规则随一次改名消失。

**不判的**：证明是否真的上传成功、`gh attestation verify` 能否通过——那要一次真实的 tag 推送，由发布流水线自己在服务端失败。
-/

/-! ### 8-35 `xtask::commits`：一段提交范围里每条提交信息的主题与裁决尾注，以及拉取请求的标题（形状 1 判定）

**要判的事实**：AGENTS.md「Commits」一节的两条可机判的规则。其一，主题行匹配 `^CS\d+\.[0-9A-Z]+: `，即 `CS`、至少一位数字、`.`、至少一个数字或大写字母，再接冒号与一个空格。`CS` 是 `card-S` 的缩写，级号与序号不变。其二，以 `Verdict:` 开头的行只能逐字是 `Verdict: user-approved`；拼错的裁决尾注读起来像一次裁决，实际上谁也没裁。

**标题同判**：本仓库只允许 squash 合并（仓库设置 `squash_merge_commit_title = COMMIT_OR_PR_TITLE`），GitHub 对有两个及以上提交的拉取请求以请求标题为落地提交的主题。标题因此是 main 会收到的那条主题的来源，而它不住在任何一段历史里，`--range` 够不着它；判它的时机只能是合并之前——之后 main 上的范围检查只剩报告的分，历史已经落地。故 CI 在拉取请求事件上把标题随范围一并传入；标题在打开之后仍可改、改了必须重判，而这是编辑事件唯一要判的东西，于是它不走整个矩阵：`ci.yml` 管打开、同步与重开，`title-judge.yml` 只判标题、管编辑。合并人仍可在合并那一刻改写 squash 信息，推送上的范围检查是它最后的绊线。

**历史入口**：`cargo xtask commits --range <base>..<tip> [--title <标题>]` 需要调用者提供历史范围。`ci.yml` 与 `title-judge.yml` 共用 `.github/actions/commit-messages/action.yml` 解释 GitHub 事件：拉取请求判 `base..head` 与请求标题，推送判 `before..after`，手工派发从离开 main 处算起。

D64 **本地分支检查每次判提交消息。** `just check-branch` 用 `just commits` 判从 merge base 到 HEAD 的提交，空范围通过；失败纳入本次结论。改写消息可以保留源码树和 merge base，故先判消息，再读取这两个值对应的源码检查记录。被否：把消息随源码结论复用，同树改写会交出前一次消息的结论；按提交缓存源码检查会让同树重复运行这些检查。

读取工作树状态或提交差异失败时，`check-branch` 退出 2，不复用或写入缓存。Nextest
过滤式生成失败记为分支检查失败，其余独立检查仍运行。

**接口**：`pub(crate) enum Target<'a>` 是 `Range(&'a str)` 或 `RangeAndTitle { range, title }`——标题从不单判，没有一个调用点只有标题。`pub(crate) fn check(root: &Path, target: Target<'_>) -> Result<Vec<Violation>, XtaskError>` 对范围跑 `git log --no-merges --format=%H%x1f%B%x1e <range>`，逐条交给纯函数 `fn findings(message: &str) -> Vec<String>`，每条违规的 `location` 是提交的短哈希；标题交给纯函数 `fn title_findings(title: &str) -> Vec<String>`，违规的 `location` 是 `pull request title`。失败：git 起不来或返回非零时为 `XtaskError::Cmd`，缺 `--range` 时 main 打印用法并以 2 退出。

**合并提交不判**：合并提交不带自己的改动，它的主题由 git 或托管平台生成（`Merge branch …`、`Merge pull request …`），要求它带卡号只会让每次合并都红，而它合进来的每条非合并提交照样被判。Dependabot 的提交由 `.github/dependabot.yml` 的 `commit-message.prefix` 定为 `CS0.DEPS`，Dependabot 在以字母结尾的前缀后自己补 `: `，所以它的主题也落在同一条规则里，不另开豁免。

**败给的方案**：写成第 21 道门并在门里读 `--range`。门名册是树的判定，`just check` 在本地不带范围跑它；一道只在带范围时才判东西的门，在本地永远绿，正是「CI 里有、本地没有」的检查。标题判定另有两个被否的写法：在 YAML 里复制这条正则——模式就有了第二个权威，两处之间没有任何东西拉着它们一致；靠合并人记得改写 squash 信息——没有机制兜底的纪律已经失败过一次。
-/

/-! ### 8-36 `wire-ts` 发出 `BODY_PX`

人可以要的正文字号只有下限，住 `wire::BODY_PX_MIN`，由类型 `wire::BodyPx` 执行：`[ui]` 文件与 `PutPreferences` 帧里小于它的数在反序列化处即被拒（`Sprawling/wire/spec/Preference.lean` D51），没有上限。外观页若自写一个下限，两个下限在其中一个先动的那一刻就是两个数。生成器因此在文件开头多发一条 `export const BODY_PX = { min } as const;`，这个数取自那个常量，随 `WIRE_V`、`WIRE_HASH`、`CITY_RUN` 一起作为 `Constants` 的一个字段走（`body_px_min: u32`），而不是给 `emit` 添参数。schema 里 `Appearance.body_px` 内联的 `minimum` 是同一个常量，管页面读到的答案；`BODY_PX` 管人还在打字时的那个框，两者都从 `BODY_PX_MIN` 来。

**被否**：把下限放进 `PreferencesAnswer`——那个类型同时是 `[ui]` 文件的文法，多一个字段就是文件里多一个人能写、而写了也不生效的键；放进 `Query::Config`——那个回答按地址爬梯子，而正文字号是这个人的、不是某个地址的。下限是这个构建的常量，不随城变，故走生成物而不走一次查询。
-/

/-! ### 8-37 `unused`：清单里声明、源码里从不点名的依赖（形状 1 判定）

**接口**：`unused::check(root) -> Result<Vec<Violation>, XtaskError>`，在 `GATES` 里，随 `just gates` 进 `just check`。两条断言：

- **包的依赖有人点名**：`members` 列出的每个包（§8-39），它的 `[dependencies]`、`[dev-dependencies]`、`[build-dependencies]` 以及各 `[target.*]` 下同名三表里的每个键，把 `-` 换成 `_` 之后，至少在这个包目录下某个 `.rs` 文件里作为一个完整标识符出现一次。违例的 `location` 是 `<包目录>/Cargo.toml`，`violation` 点名表与键。
- **工作区依赖有人继承**：根清单 `[workspace.dependencies]` 的每个键，至少是某个包的某张依赖表里的键。违例的 `location` 是 `Cargo.toml`。

清单不解析或某个包的清单读不到，是 `XtaskError::Doc`／`Io`，退出码 2，不当作「没有依赖」。

**读法**：按词读文本，不解析 Rust。键在代码里的名字就是键本身（`package = "…"` 改名时，代码写的也是键），所以不读 `package`。一个包的全部 `.rs` 文件合成一份文本判三张表：dev 依赖只在测试里点名、build 依赖只在 `build.rs` 里点名，这两条细分不判。这是有意放宽：它挡的缺陷是「依赖留在清单里而代码早已不用」，一个依赖被错放在哪张表里由 cargo 的编译错误来挡。

**为什么**：`-D warnings` 下 rustc 的 `dead_code` 已经挡住 crate 私有的死函数与死类型，`unused_crate_dependencies` 却会对每个只在测试或 bench 里用到的依赖误报，工作区因此不开它；清单里的死依赖于是没有任何一道检查看见，而它每次都多编译一整棵依赖树。死代码里能机械判定、编译器又不判的，就是这一类。

**败给的方案**：`cargo machete` 或 `cargo +nightly udeps`。前者判的正是同一件事，但要多装一个工具，并且 `just prereqs` 在缺它的机器上只能跳过——一道会被跳过的门挡不住回归；后者要 nightly 并且整仓编译一次，判一次要几分钟，不能进每次的 `just check`。本门只读文本，一次在毫秒量级。

**为解析而声明的依赖，由清单自己说出来。** 有一类依赖代码从不点名，却不是死依赖：它在清单里只为约束解析结果。例子是 `idna_adapter`：`idna` 按锁里它的版本线选 Unicode 后端，代码只经 `url` 间接用到它；本仓库眼下没有清单写 `pins`，`Sprawling/gateway/Spec.lean` §13 说明 `idna_adapter` 为何不钉。这样的键写进该包清单的 `[package.metadata.unused] pins`（一个键名数组），键旁的注释写明它约束的是什么。本门对 `pins` 判三件事：`pins` 里的键不受「源码点名」那条断言约束；`pins` 里的每个键必须是本包某张依赖表确实声明了的键，否则报「豁免指向一个不存在的依赖」；`pins` 里的键若已被源码点名，同样报违规，因为豁免已不再需要——与 `#[expect]` 不再触发即红是同一条自清理纪律。违例的 `location` 仍是 `<包目录>/Cargo.toml`。**被否的备选**：在代码里写一行 `use idna_adapter as _;` 让本门看见名字——那会把一条不为代码而存在的声明当成被使用，豁免的理由也不在清单旁，而在一个读者不会去找的源文件里。

**已知的限**：宏展开出来的名字（`#[derive(Serialize)]` 而全文从不写 `serde`）同样判红；把 `use serde::Serialize` 写出来即可。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-38 `render` 量字有没有地方站、弹层有没有地方开（形状 1 判定）

**两条性质，都是对 `Drawn` 的算术**，住在 `Tools/xtask/src/render/room.rs`：

- `no_text_is_crushed`：一个自己写字的盒子（`text` 非空、`shows()`），名字至少两个字且不含换行（作者自己折的行不算挤，例如代码的行号栏），宽度小于两个字宽（`2 × px_x100 / 100`），而高度至少两个字高——也就是字被折成了多行。拒词给出盒子、宽、字号与行数的下界。它挡的缺陷是提示框在 390 宽下正文一字一行：每个盒子都没溢出、都在容器里，`survey` 的包含与截字两条读数都是绿的。
- `every_popover_shows_an_option`：一个弹层（`role` 为 `listbox` 或 `menu`）被已量祖先截过后可见的高度——`Clips` 的祖先按位置截，`Scrolls` 的祖先只按自身高度截（滚得到的不算截掉）——，小于它第一项（`role` 为 `option` 或 `menuitem` 的后代）的高度。没有一项被量到的弹层不判。它挡的缺陷是主模型选择框打开后，列表被外层容器截到只剩一条细线。

**常量**：两个字宽、两个字高（`CRUSHED_EMS = 2`）；一行字至少一个字高，故「高 ≥ 2 个字高」是「至少两行」的下界，单字按钮的内边距不会让它误报——那种盒子名字只有一个字。

**已知的限**：可见高度按祖先的外框截，不算定位上下文：`position: fixed` 的弹层逃出非包含块祖先的截断，会被这里多截一次，是误报而非漏报；见到时把弹层的截断祖先改成不截或把弹层挂到外层，本条不加例外。

**为什么不放进 `survey`**：几何的家是 `browser::survey`（§8-26），这两条本应是它的读数；本节先作为门自己的性质落地，因为改 `Sprawling/browser` 与改门不能同一个提交，而这两条要在修提示框与选择框之前先对今天的 gallery 报红。**重议条件**：`survey` 下一次增加读数时，两条迁进去，本文件删掉。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-39 `members`：包在哪，只问 cargo metadata（形状 4 适配器）

**要答的事实**：这个工作区有哪些包，每个包的包名、lib 名、目录与角色，以及它的正常与构建依赖点名了哪些包。门按包取目录的地方都问这里。一个读者自己推导目录时，它就假定了目录名、包名、lib 名三者相同；三者一分开，或一个包换了目录，推导出的路径上什么也没有，门不报错，只是什么也没判。

**接口**：

```rust
pub(crate) struct Member {
    pub(crate) package: String,              // `cargo -p` 用的名字
    pub(crate) lib: Option<String>,          // lib target 的名字；只有 bin 的包（xtask）为 None
    pub(crate) dir: String,                  // 仓库相对、以 `/` 分段
    pub(crate) role: Role,
    pub(crate) depends_on: BTreeSet<String>, // 正常与构建依赖点名的包名；dev 依赖不在内
    pub(crate) publish: Publish,
    pub(crate) roots: Vec<String>,           // lib、bin、构建脚本、过程宏这几种 target 的源文件，仓库相对；测试、bench、example 不在内
}
pub(crate) enum Role { Product, Tool }
pub(crate) enum Publish { Registry, Never } // metadata 的 `publish` 是空表即 Never，其余（null 或一张 registry 名单）即 Registry

impl Member {
    pub(crate) fn name(&self) -> &str;             // lib 名；没有 lib 的包用包名
    pub(crate) fn holds(&self, rel: &str) -> bool; // 仓库相对路径落在这个包的目录里
    pub(crate) fn in_product_graph(&self) -> bool; // Product：拓扑表与 proof 名册只列这些
}
pub(crate) fn members(root: &Path) -> Result<Vec<Member>, XtaskError>; // 按 dir 排序
pub(crate) fn product(root: &Path) -> Result<Vec<Member>, XtaskError>; // role 为 Product 的那些
pub(crate) fn find<'a>(found: &'a [Member], name: &str) -> Result<&'a Member, XtaskError>; // 按包名或 lib 名找；找不到为 unknown-package
pub(crate) fn owner<'a>(found: &'a [Member], rel: &str) -> Option<&'a Member>; // 持有 rel 的包里目录最长的那个：嵌套的包归它自己
pub(crate) fn run(root: &Path, args: &[String]) -> Result<String, XtaskError>; // `members` 子命令
```

**读法**：一次 `$CARGO metadata --format-version 1 --no-deps --offline`。`CARGO` 环境变量在时用它，否则用 `cargo`：`cargo xtask` 与 `cargo nextest` 起的进程都带着这个变量，于是门用的是钉住的那套工具链。`dir` 是 `manifest_path` 的父目录去掉 metadata 自己报的 `workspace_root` 之后的路径；去不掉时以 `member-outside-checkout` 拒读，不退回绝对路径，因为一个绝对路径拼进 `root.join` 之后照样读得到文件，门会在另一棵树上判出结论。`lib` 取 `kind` 含 `lib` 的那个 target 的名字。只列工作区成员：本仓没有在工作区之外构建的包（D14）。

**角色由包自己声明**（D4）：`[package.metadata.sprawling] role = "tool"`。xtask 与 citysim 写这一行；不写即 Product，写别的值以 `unknown-role` 拒读。

**读者与它们取的东西**：

| 读者 | 取什么 |
|---|---|
| `depmap` | `in_product_graph` 的包；表里的键是 `name()`；一条依赖边以被依赖包的 `name()` 比对，依赖的若不是工作区包则不判；违规的位置取 `dir`；`pub trait` 遍历 `product` 的目录 |
| `modmap` | 全部包减去本门所在的包（D9）的目录：条目过滤与磁盘遍历用同一组目录 |
| `specalign` | 锚点里的 `<x>-SPEC.md` 在全部包目录里找，恰好一个包目录持有它 |
| `artifact`、`secret` 的 `.expose(` 一半 | `product` 的目录 |
| `length` | 每个包的 `src/`、每个包目录下的 `.zig` |
| `proof` | `in_product_graph` 的包；`cargo kani -p` 和覆盖名册均取 `package` |
| `boundary` | 一个文件归哪个包，那个包是什么角色 |
| `spec` | 参数经 `find` 找包，`Spec.lean` 骨架写进它的 `dir` |
| `unused`、`docnum` 的逐包计数 | 全部包的目录 |
| `justfile` 的 `check-branch` 与 `branch-tests` | `members` 子命令 |
| `packaged` | `publish` 为 `Registry` 的包的 `dir` 与 `roots`（§8-49） |

**子命令**：`cargo xtask members --owning <path>...` 逐行打印拥有这些路径的工作区包的包名，去重、排序。三种路径跳过：`.md` 与 `.lean`（文档与 Lean 模型的改动不选中 Rust 测试），以及不落在任何工作区包里的路径（一个分支自己的 diff 会列出已经不存在的旧路径）。一条路径归持有它的包里目录最长的那一个（`owner`），所以 `Sprawling/desktop/ffi` 下的改动选中叶子而不是 desktop。不给路径时从标准输入逐行读：一次改名的 diff 有几百条路径，而 Windows 一条命令行最长 32,767 个字符。`cargo xtask members --dir <package>` 打印那个包（经 `find`，按包名或 lib 名）的目录；没有那个包时以 `unknown-package` 退出码 2 拒绝并列出全部包名，不退回一个猜出来的目录。

**`boundary` 怎样分**：`Tools/fuzz/` 整个是测试代码（`boundary::FUZZ`，它自成工作区，`members` 看不见它）；工具包里，门自己所在的包（`CARGO_PKG_NAME`）按 `#[cfg(test)]` 项判，其余工具包（citysim）整个是测试代码；产品包的 `tests/` 目录整个是测试代码，其余按 `#[cfg(test)]` 项判；不属于任何包的 `.rs` 不判。

**模块图登记除门自己之外的每个包**：门自己的文件由本规格按模块描述，其余工具包（citysim）与产品一样登记每个文件（D9）。新增一个工具包时，它的条目与它的第一个文件同一次提交落地，否则门把那个文件报成表外文件。

**性能**：每个读者各起一次 `cargo metadata`，`--no-deps --offline` 不解算依赖，只读各成员的清单；`gates` 各门并行（§8-31），不缓存（§7）。

**败给的方案**：各读者继续自己推导，只把 `crates/` 扩成 `crates/` 与 `tools/` 两处——下一次搬目录仍是 N 处改动，而漏改的那一处不报错；从根清单的 `members` 表读目录——那张表可以写 glob，也不给包名与 lib 名，depmap 仍要自己起一次 cargo，于是还是两个读者。

**本节属门禁机具，与产品代码分开提交。**

D4 **一个包是产品还是工具，由它自己的清单声明。** `[package.metadata.sprawling] role = "tool"`，xtask 与 citysim 各写这一行；不写即 Product，写了别的值以 `unknown-role` 拒读（§8-39）。理由：声明跟着包走，搬目录、改包名都不必改 xtask；一个忘了声明的新工具按产品受更严的门（要进拓扑表、要进模块图），失败的方向是一次看得见的红，而不是一道门静默少判。被击败的备选：在 `members` 模块里写一张常量表 `TOOLS`——包的一个属性就住进了另一个包，改包名的那次提交不碰 xtask 也能过编译，两份名字从那一刻起各说各话。
-/

/-! ### 8-40 `crate_table`：产品 crate 的那张表由三个已有的权威拼出（形状 4 适配器）

**要答的事实**：产品的每个 crate 住在哪个目录、在 crates.io 上叫什么、lib 名是什么、拥有什么、可以依赖谁、SPEC 在哪。这六件事各有一个家：目录、包名、lib 名由 `members` 给出（§8-39）；可以依赖谁住 `architecture.toml` 的 `[topology.crates]` 表；拥有什么住 `architecture.toml` 的 `[family.<键>] duty`。在 `Sprawling/README.md` 里手写这张表，就是给这三个家各添一份抄件，而 ARCHITECTURE §1 的图与 family 表已经把同一份职责说了两遍。

**接口**：

```rust
// docnum::facts 的 FACTS 多一行：键 `crate_table`，不带参数。
// docnum/facts/crate_table.rs
pub(super) fn recount(root: &Path) -> Result<String, XtaskError>;
// modmap.rs：按 packages 的次序，每个包它的 family 的 duty（D5）
pub(crate) fn duties(root: &Path, packages: &[Member]) -> Result<Vec<String>, XtaskError>;
// architecture.rs：读取拓扑，crate → 表里允许它依赖的 crate
pub(crate) fn topology(root: &Path) -> Result<Topology, XtaskError>;
```

**行**：`in_product_graph` 的包各一行，顺序即 `members` 的顺序（按目录）。

**列**：`Directory | Package | Lib | Owns | May depend on | SPEC`。表头与单元格用英文，因为引用它的 `Sprawling/README.md` 是英文文档。目录与 SPEC 写成仓库相对路径的代码片段，不写成链接：一个事实的读数与引用它的文档住在哪个目录无关，而相对链接的写法取决于那个目录。SPEC 一格写那个包的生效规格：目录里有 `Spec.lean` 就是 `<dir>/Spec.lean`，否则是 `<dir>/<name()>-SPEC.md`，不在盘上即以 `Doc` 拒读，因为一格指向不存在的文件比没有这一格更糟。依赖一列是表中该项的 crate 名，按字母序以逗号分隔，没有边的写 `nothing`；表与 `depmap` 门、`crate_graph` 共用 `architecture::topology`，所以三者不会读出两张依赖表。lib 一列在包没有 lib target 时写 `no lib`。duty 里的 `|` 转义成 `\|`，免得一个竖线把一行切成两格。值不带首尾换行，与 `crate_graph` 相同。

**拥有什么怎样找**：按模块名前缀找 family（D5）。family 表的解析加进 `modmap` 的 `Map`（字段 `family`，缺省为空表），与 `shapes`、`anchors` 共用 `read_map`，模块表仍只有一个读者（§7）。

**判据**：它是 docnum 的一个事实，判据就是 §8-16 那三条：区段不等于读数即红，恢复语 `cargo xtask docnum --write`。一次改名、搬目录、加一条依赖边或改一句 duty，同集跑一次 `--write`。

**败给的方案**：README 里手写这张表（第三份职责清单，下一次改名就会漏改一格）；按 `Sprawling/*` 的目录列行（包在哪已收成 `members` 一处，按目录推导就退回了 §8-39 要拆掉的那种读者）。

**本节属门禁机具，与产品代码分开提交。**

D5 **一个 crate 拥有什么，按它的模块名前缀找 family。** `crate_table`（§8-40）的「Owns」一列取 `architecture.toml` 的 `[family.<键>] duty`，键是这个包目录下全部登记模块共有的名字前缀（`::` 之前），不是 lib 名：family 表本来就按模块名前缀取键，`sprawling` 的文件在 `Sprawling/app/src` 而模块名写 `bin::…`，所以它读 `[family.bin]`。前缀一个也没有、多于一个、或那个 family 没有 `duty`，都以 `Doc` 错误拒读并点名包与缺的那一格，不退回 lib 名。理由：前缀是模块表里已经写下的事实，按它找 family 不需要第二张「包→家族」对照表；一次改名同时动了模块名与 family 键，表就跟着走。被击败的备选有两个：在 `crate_table` 里写一个常量把 `sprawling` 映到 `bin`（包的一个属性住进了门里，改名那次不碰 xtask 也能过编译）；把 `[family.bin]` 改名 `[family.sprawling]`（family 键从此不再是模块名前缀，而 `bin::` 模块的家族要靠人记）。
-/

/-! ### 8-41 `spec`：给一个 crate 新建 `Spec.lean` 骨架（形状 2 值）

`cargo xtask spec <lib>`（`just spec <lib>`）在 `members` 给出的该包目录下新建 `Spec.lean`：开头是 Lean 注释形式的 MPL 头四行，接着一段写明 crate 名的模块文档，然后是 `skills/sdd` 的十七节，每节一个编号的 section comment（一段模块文档注释，正文以 `## <n> <标题>` 开头），标题依次是：需求分解、验收标准、假设与歧义、现状分析、权威信源、命名统一、模块边界、接口先行、工作流程、实现逻辑、边界枚举、错误处理、依赖选型、硬编码声明、影响面、测试与约束、文档关系。

```rust
// xtask::spec
pub(crate) fn run(root: &Path, lib: Option<&str>) -> Result<String, XtaskError>;
fn skeleton(lib: &str) -> String;            // 纯函数：骨架全文
const SECTIONS: [&str; 17];                  // 十七节的中文标题，按 sdd 的次序
// xtask::header
pub(crate) const NOTICE: [&str; 4];          // MPL 通告三行加版权一行，不带注释引导符
pub(crate) enum Leader { Rust, Zig, Lean }   // `//`、`//` 与 `--`
pub(crate) fn notice(leader: Leader) -> [String; 4];
```

- **只新建，不覆盖**：目录里已有 `Spec.lean` 时原样留下，答 `already exists, left untouched: <path>`。骨架之外的每一行都是施工者写下的规格，重写就会抹掉决定。
- **不看 `<lib>-SPEC.md` 在不在**：迁移中的 crate 先有候选 `Spec.lean`，旧 SPEC 在同一个 change-set 里删除（`skills/sdd` 迁移第 4、5 步）。「一个 crate 只有一份生效规格」不由生成器判，由 `spec` 门判（§8-42）。
- **不再生成 Markdown SPEC**：新 crate 从 `Spec.lean` 起步；尚未迁移的 `<lib>-SPEC.md` 由人改，迁移时整份换掉。
- **骨架只有标题，没有每节该写什么**：每节写什么由 `skills/sdd` 规定，抄进骨架就是第二份定义。旧 Markdown 的节号按现行 `skills/sdd` 骨架迁移；`docs/ARCHITECTURE.md` §11「Specifications in Lean」说明入口、分部与 Lean 读取形状。
- **头四行只有一处文字**：`header::NOTICE` 不带注释引导符，`notice(Leader::Rust)` 与 `notice(Leader::Zig)` 给 `header` 门（§8-48），`notice(Leader::Lean)` 给骨架。Lean 文件的头由哪道门判，不在本节。

**失败**：缺 `<lib>` 时 `XtaskError::Doc`（`usage: cargo xtask spec <lib>`）；members 里没有这个 lib 时沿用 `members::find` 的 `unknown-package`；写盘失败 `XtaskError::Io { path }`。

**测试**：`spec::tests::the_skeleton_opens_with_the_notice_and_numbers_the_seventeen_sections_in_order`：骨架前四行等于 `header::notice(Leader::Lean)`，十七段模块文档注释的标题 `## <n>` 依次编号 1 到 17。`spec::tests::a_relocated_package_gets_its_spec_skeleton_in_its_own_directory`：骨架落在 `members` 给的目录里。骨架能被 Lean 编译，由生成一份、`lake build Spec`、再删掉来确认，不写成测试。

**败给的方案**：生成器照旧写 Markdown，由迁移者手转 Lean——十七节的 Lean 形式就没有一处权威，每个迁移者各写一种。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-42 `spec` 门：一个包一份生效规格，Lean 规格守它自己的形状（形状 1 判定）

**与 `spec` 命令的关系**：同一个模块 `xtask::spec` 持有一个 crate 的 Lean 规格这件事的两面。命令 `cargo xtask spec <lib>` 新建骨架，只新建、不覆盖（§8-41）；门 `cargo xtask gates spec` 判树，不写盘。命令不判，门不写，所以一个名字不会同时是两种动作。门在名册里叫 `spec`，与 `header`、`lexicon` 一样只经 `gates` 跑，没有单独的子命令。

```rust
// xtask::spec
pub(crate) fn check(root: &Path) -> Result<Vec<Violation>, XtaskError>;   // 下面九条
// xtask::spec::effective —— 第一、二条
// xtask::spec::source    —— 第三、四、五、九条
// xtask::spec::ratchet   —— 第六、七条：两个数与 budgets.toml 里的钉值比
// xtask::spec::theorems  —— 分部的四类（第六条读它）
// xtask::spec::rustpath  —— 反引号里的 Rust 路径解析到条目（第七条读它）
// xtask::spec::decisions —— 第八条
```

**九条断言**：

1. **一个包恰有一份生效规格。** `members` 列出的每个包（工具在内），以及不是包的检验器 `Tools/adversary`（§8-47），目录里直接放着的 `*-SPEC.md` 与 `Spec.lean` 合起来恰好一份。两份都在，是一次迁移没有在一个变更集里完成（`skills/sdd` 迁移第 5 步）；一份都没有，是一个包没有规格。分部（`spec/` 下的 `.lean`）可以先于 `Spec.lean` 存在（ARCHITECTURE.md §11），不算一份规格。
2. **散文不点名树上没有的 SPEC。** 散文取 `release::is_prose` 的定义（Markdown 与 HTML 的每一行、Rust 的 `//` 行、Lean 的整份）；其中每个 `<名>-SPEC`（带不带 `.md` 都算）都要有一个叫 `<名>-SPEC.md` 的文件在树上。拒词：若有一个包的目录名是 `<名>` 且它已有 `Spec.lean`，指向那份 Lean 规格（`<lib> D<n>` 或分部的路径）；否则让作者改正名字或删掉这句。`CHANGELOG.md` 豁免：它的每一节说的是那一版的树。代码里的字符串不算——测试夹具为它造的包造出 SPEC 文件，那些名字不是给读者的引用。
3. **import 纪律。** `Tools/adversary/` 下的 `.lean`，除了检验器自己的规格（§8-47），只 import `Sprawling` 或 `Sprawling.*`，以及工具链自带的 `Init`、`Std`、`Lean`；检验器的规格只 import 工具链自带的库与它自己的分部；一个包目录下的 `.lean` 只 import 工具链自带的库、本包的规格、以及 `[topology.crates]` 允许本包依赖的包的规格。模块名到包的对应按目录：`Sprawling.agent_protocols.spec.Harness.Session` 属于目录是 `Sprawling/agent_protocols` 的那个包。规格 import 检验器、检验器 import 规格、一个包的规格 import 它不许依赖的包，各是一条违规。
4. **没有 `sorry`、`admit`、`axiom`。** 每个 `.lean` 去掉注释与字符串之后，不出现 `sorry` 与 `admit` 这两个词，也没有以 `axiom`（前面可以带 `private`）开头的声明。这一条原在 `just models` 的一行 grep 里，只看 `crates/`、只在有 Lean 的机器上跑；门不要 Lean，也看得到检验器。`lakefile.toml` 的 `warningAsError` 仍让 `sorry` 在构建时失败，两者判的是同一件事的两端：门在编译之前、构建在 elaborate 之后。
5. **规格引用的仓内路径在盘上。** 包目录下每个 `.lean` 里，以及检验器的规格里，首段是仓库根下一个目录、扩展名在 `release` 的 `CITED_EXTENSIONS` 里的路径，都指向一个存在的文件。`release` 判「首段不是这棵树的目录」，这里判「首段是，文件却不在」——规格点名它规定的 Rust 模块（ARCHITECTURE.md §11），模块搬走而规格没跟上，就是这一条。

6. **状态机分部里没有定理的数只降不升（LV0）。** 每个分部（规格目录 `spec/` 下的 `.lean`，检验器自身之外）归入四类之一，判据全在去掉注释与字符串之后的文本上：**只有文字**——一条 `theorem`／`lemma` 都没有；**只核对常量**——有定理，但每一条都没有约束变量；**量化未连到 Rust**——至少一条量化定理，但没有一条被下面意义上的 Rust 检查导出；**量化且有导出检查**。一条定理**量化**，当它的头部（名字之后、`:=` 之前）有 `∀`、`∃`、`→`、`forall`，或一个 `(名 :`、`{名 :` 形状的约束；否则它**封闭**。数的是：`architecture.toml` 里形状列为 `state machine` 或 `typestate` 的每一行，它的 `spec` 锚点所指的分部，连同与那个分部同名的目录下的全部分部，去重之后「只有文字」的个数。入口 `Spec.lean` 不计：按 `skills/sdd` 它本来就是十七节注释。这个数写在 `Tools/xtask/budgets.toml` 的 `[spec_parts_without_theorem] pinned`；数大于钉值是一条违规，列出全部这类分部；数小于钉值也是一条违规，要求在同一个变更集里把钉值降到新数——这是 `budgets.toml` 的棘轮写法，钉值不动就等于留出了回升的余地。行不在是一条违规，拒词给出今天的数。
7. **反引号里的 Rust 路径解析得到（SD0）。** 读 `.lean`、`.md`（`CHANGELOG.md` 除外，理由同第二条）与 `.rs` 的 rustdoc 行（`///`、`//!`）；一对反引号里恰好是 `首段::段(::段)*`、首段是模块表里某一行名字的首段（`kernel`、`bin`、`gateway`……），就是一个 Rust 路径（尾随的 `()` 与 `!` 去掉）。解析：模块表一行的名字取第一个空白之前的部分（`kernel::ledger (port)` 是 `kernel::ledger`），每个 crate 的根文件（`lib.rs`，没有时 `main.rs`）算作与 crate 同名的模块；取与路径逐段相同的最长前缀那一行；没有剩余段即解析到模块；有剩余段时，第一段要在那一行的文件里被声明（`fn`、`struct`、`enum`、`trait`、`type`、`const`、`static`、`mod`、`union`、`macro_rules!` 之后的名字，任何可见性），之后各段要在那个文件里作为一个词出现（变体、方法、字段）；或者第一段被那个文件的一条 `pub`／`pub(…)` `use` 点名、或被一条以 `*` 结尾的 `pub use` 覆盖（重导出），这时之后各段要在同一 crate 里声明这一段的某个文件里作为词出现，同一 crate 里没有文件声明它（从别的 crate 重导出）时只判名字本身。私有的 `use` 不算：它把名字带进作用域，却不造出一条路径。没有任何一行是它的前缀（模块已删）也是解析不到。解析不到的个数写在 `[rust_paths_unresolved] pinned`，比较方式同第六条；超出时列出每一处的文件与行。
8. **一个决定号在一份规格里只开一个决定。** 一份规格是一个目录里的 `Spec.lean` 连同同一目录下 `spec/` 里的分部（包、检验器的规格与 `RefRain/` 都是这样，按位置认，不经 `members`）；其中每一个模块文档注释，开头标记之后紧跟 `D<n>` 的，开一个决定（这里不写出那个标记，因为它在 Lean 注释里会开一层嵌套注释）（ARCHITECTURE.md §11）。`D<n>` 是 `D` 加数字，可带一个小写字母后缀，`D42a` 与 `D42` 是两个号。同一个号在一份规格里开两次是一条违规，两处的文件与行都写出；拒词要求其中一个改用这份规格的下一个空号，并改掉按旧号引用它的地方。不同规格里的同一个号互不相干，读者写 `<包> D<n>` 来引用。

9. **仓库根有威胁模型，它的引用须解析。** 根文件 `threat-model.md` 缺失时报告该路径；`docs/threat-model.md` 只是指针。读取根文件内的反引号引用。Rust 模块路径指向模块表中有源文件的整条路径；仓库相对文件路径指向盘上的文件；Rust 文件与测试名的组合要求该文件内有同名的 `#[test]` 函数（也接受路径式 test 属性）；Lean 文件与短名的组合要求该文件内有同名的定理或引理。文件引用占满一个反引号区段，字符由 `release::path_tokens` 判：ASCII 字母、数字、下划线、连字符、点或正斜杠。有目录且末段含点的路径不按扩展名筛选；不带目录的文件靠已识别的扩展名或仓库约定的文件名区分，脚本与 lockfile 在内。约定文件名也可写在目录路径内。带空格的命令、普通标识和预算行名不属于文件引用。复用第五条的文件检查、第七条的路径识别与模块表、第六条的 Lean 定理读法。这里任何一条解析失败都直接报出文档行号与失效的引用，不计入第七条的历史棘轮。解析只证明引用存在，控制有效性和清单完整性由评审判断。

D63 **根威胁模型的缺失是一条违规。** 检查读取根清单，缺失时跳过会让引用全失而门仍通过。落选：读文档目录中的指针代替根文件，因为指针没有供检查的资产和证据。

D41 **决定号的唯一性只判模块文档注释开头标记之后紧跟 `D<n>` 这一种开头。** 理由：ARCHITECTURE.md §11 规定决定是一段以 `D<n>` 开头、直接在它所管声明之上的注释，树上四百多个决定都这样开头；正文里以 `D<n>` 开头的行多是引用（「D5 由 D6 取代」）、表格或声明的文档注释，把它们算进来会把引用判成第二个决定。并行的分支各取「下一个空号」，九个号因此各开过两个决定，门让撞号在合并之前就红。被击败的备选：由 `docnum` 生成每份规格的决定表——要先让每份规格都有一张完整的决定表，今天没有。**重开参数**：决定改用别的开头书写时，这里跟着认那种开头。

D22 **「导出检查」以文本判：一个 `.rs` 文件里有 `#[test]` 或 `proptest!`，且同一个文件里写着那个分部的仓内路径与它某条量化定理的短名（最后一个点之后的部分，作为一个词）。** 理由：门只读文本（D8），一条 Rust 检查要说明它从哪条性质导出，最便宜而可核对的写法就是在测试文件里点名分部与定理；这也让读者从测试一步找到性质。被击败的备选：在测试上加一个 `#[derives("…")]` 属性——要一个过程宏或一个约定俗成的注释格式，两者都是第二套文法；按测试名与定理名的相似度匹配——不可判定。**重开参数**：导出的检查改由 Lean `#eval` 生成向量文件时，向量文件名里带分部路径即可同样计入。

D23 **第六条数的是形状 `state machine` 与 `typestate`。** 模块表的形状列今天除 ARCHITECTURE.md §9 的七种之外还写着 `state machine`（13 行），它与 §9 第 5 种 `typestate` 是同一类：模块持有一个阶段转移，而 Lean 分部本该写出这个转移并对所有轨迹证明性质（D90）。协议没有单独的形状，协议模块在表里写作 `state machine`。`port`、`policy`、`grammar` 不计：一个端口的性质由它的一致性测试套件判，一条文法由解析器的往返判，把它们算进来会让这个数先被不需要状态机模型的分部撑大。**重开参数**：形状列收敛到 §9 的七种时，这里只写 `typestate`。

D24 **第七条用模块表加文本扫描解析，不用 `syn`。** 模块表已经把每个模块的路径映射到文件（`modmap::anchors`，模块表唯一的读者），剩下的只是「这个名字在这个文件里有没有被声明或重导出」，词法扫描就够，并且自然认得 `pub(crate)` 条目与 `pub use` 重导出。用 `syn` 解析全部源文件要把整个工作区读成语法树，门从毫秒级变成秒级，而它多解出的只有宏生成的条目与跨文件的 glob 重导出——这两样在规格与文档里几乎不被点名。**已知的限**：同名的词出现在别处会让一个已删的变体仍算作解析得到（假阴性，数只会偏小）；`首段` 只认模块表里的 crate 名，`std::`、`tokio::` 与 `crate::` 开头的路径不计。**重开参数**：假阴性被实际漏报一次，就换成 `syn` 读那一个文件。

两个数都只读文本，路径分隔符统一为 `/`，行尾不论 CRLF 还是 LF 都按行切，所以 Windows、macOS、Linux 上数出的值相同；CI 的 `gates` 在 Windows 上跑，`platforms.yml` 在 macOS 上跑。

**读法**：Lean 以源文本读（D8）。注释是 `--` 到行尾，与块注释从它的开记号（斜杠后跟连字符）到配对的闭记号（连字符后跟斜杠），块注释可以嵌套，字符串是 `"…"`（认 `\"`）；这三样在判第三、四条之前抹成空格，行号不变。

**失败**：读不了文件是 `XtaskError::Io`；`architecture.toml` 缺失或写错拓扑字段是 `Doc`。

**败给的方案**：把第四条留在 `justfile` 里（只在有 Lean 的机器上跑，且看不到 `Tools/adversary/`）；门叫 `spec_gate`（名册里的名字就是门判的那样东西，而那样东西叫 spec）；第二条只判已迁移的包（`wording` 门的 rustdoc 引过一个早已删掉的 crate 的 SPEC，那一行说明悬空引用不只来自迁移）。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-43 门读 Lean 的受限形状：锚点、kernel 的两张表、wire 的 reach，以及扫 `.lean` 的四道门（形状 1 判定）

**一个包迁没迁，只看一个事实**：它的目录里有没有 `Spec.lean`（`lean::specification`）。`specalign`、`wiring`、`spec` 与 `docnum` 的 `crate_table` 都问这一处，所以没有第二张「哪些 crate 已迁移」的名单。

```rust
// xtask::lean
pub(crate) const ENTRY: &str;                                    // "Spec.lean"
pub(crate) struct Source { pub(crate) path: String, pub(crate) text: String }
pub(crate) fn specification(root: &Path, dir: &str) -> Result<Option<Vec<Source>>, XtaskError>; // Spec.lean 加 spec/**；没有 Spec.lean 为 None
pub(crate) fn code(text: &str) -> String;                        // 注释与字符串抹成空格，行不变
pub(crate) fn inductives(code: &str) -> BTreeMap<String, Roster>; // inductive <名> where，一行一个 `| 构造子`
pub(crate) fn arms(code: &str, def: &str) -> Option<Table>;      // def <名> …，一行一个 `| .构造子 => 右边`
pub(crate) fn imports(code: &str) -> Vec<(usize, String)>;
pub(crate) fn module_file(module: &str) -> String;               // crates.<x>.spec.<A> → crates/<x>/spec/<A>.lean
pub(crate) fn dotted(dir: &str) -> String;                       // crates/x → crates.x
```

- **锚点**：已迁移的包，`architecture.toml` 里它的每一行写规定它的那个 Lean 模块名：`spec = "Sprawling.browser.spec.Act"`，入口自己规定时写 `Sprawling.browser.Spec`。`specalign` 判三件事：模块名换成的路径在盘上；那个文件在持有这一行文件的包的目录里（一行引的是它自己那个包的规格）；包迁没迁与锚点的写法一致——已迁移的包写 `-SPEC.md#…`、未迁移的包写 Lean 模块名，各是一条违规。未迁移的包照 §8-10 判。
- **范围**：锚点来自 `modmap::anchors`，它判除本门所在包之外的每个包（D9），所以 citysim 的行也判。
- **kernel 的两张表**（kernel 迁移之后）：kernel 的规格里写 `inductive AxCode where` 与 `def AxCode.carrier : AxCode → Carrier`，每一臂 `| .ConfigInvalid => .Loadtime` 或 `| .Timeout => .Event .ToolResult`；`inductive EventKind where` 与 `def EventKind.windowClass : EventKind → WindowClass`，每一臂的右边是 `.InWindow` 或 `.RecordOnly`。构造子名就是 Rust 的变体名，右边也一样：`Carrier` 与 `WindowClass` 在 kernel 里同样是枚举，规格里与它们同名的 `inductive` 照下一句双向对账，所以右边若写 `.loadtime`、`.inWindow` 这样的另一种拼法，同一份规格就过不了自己的名单。门把 carrier 与窗类逐臂与 `AxCode::ALL`、`EventKind::ALL` 对账，两侧的名单双向比；§8-10 的第四条改为：kernel 规格里每一个与 kernel 枚举同名的 `inductive` 都双向对账。Lean 的 `inductive` 没有省略的写法，所以没有「指路牌」这一类跳过。
- **wire 的 reach**：`Sprawling/wire/spec/Command/Kind.lean` 的 `def Command.reach : Command → Reach`，每一臂 `| .Pursue => .client`，右边是 `.client`、`.push`、`.handshake`、`.sealed` 之一。`wiring` 读这些臂，违规定位在写着这些臂的那个文件；wire 的目录里没有 `Spec.lean`、或任何一个文件都没有这个 `def` 时以 `Doc` 拒判，因为什么都没读到的门会放过每一个动词。
- **受限的形状**：一行一个构造子或一臂；空行与注释行跳过；第一行既不以 `|` 开头、也不是空的，就结束这一块（`deriving` 行也是）。块不在、或一臂的右边不是认得的值，门以 `Doc` 判不动，而不是把缺的当成空的判绿。
- **扫 `.lean` 的四道门**：`docnum` 扫 `.md` 与 `.lean`；`lexicon` 扫 `.md`、`.rs` 与 `.lean`；`release` 把一份 `.lean` 整份当散文读（规格里的代码是模型，其中的路径都是引用，没有城里的地址），`.lean` 进 `CITED_EXTENSIONS`；`proof` 的不证理由含 `.md` 或 `.lean` 都算点名了一份文档。
- **`check-branch`**：分支的 diff 里有 `.lean`，或有 Lean 包的三个文件（`lakefile.toml`、`lean-toolchain`、`lake-manifest.json`）时，多跑一步 `just models`。`members --owning` 早已略过 `.lean`，所以改 Lean 不会选中 Rust 测试。

**测试**：每条都用测试自己造的夹具：kernel 的 Lean 规格少一个构造子、一臂的 carrier 与枚举不符、锚点指向不存在的分部、已迁移的包写 Markdown 锚点、citysim 的一行指向不存在的节、wire 的 reach 臂读成表、`.lean` 进了 `docnum` 与 `lexicon` 的扫描面、Lean 的块注释里点名一份不在树上的文档、`.lean` 作为不证理由。

D8 **门把 Lean 当文本读，不跑 Lean。** `spec`、`specalign`、`wiring` 读一份 Lean 规格时读的是源文本里几种受限的形状（§8-43）：一行一个构造子的 `inductive`、一行一臂的 `def`、`import` 行、去掉注释与字符串之后剩下的词。Lean 与 Rust 两侧的名字逐字相同，门比的是同一个拼写，不做大小写或下划线的换算——换算规则本身就是第二套文法。理由：门在 `gates` 里并行，每道毫秒到百毫秒；判一张表若要先 `lake build` 再读 Lean 的输出，门就依赖构建的次序，而证明本来已经归 `just models`。Lean 自己守着受限形状背后的那一半：一个 `def` 的 match 漏了构造子，`lake build` 编不过，所以门只需判「两侧的名单与映射相同」。被击败的备选：写一个 Lean 程序在 elaborate 之后把名单导成 JSON 给门读——门从此要先等一次构建，而那个导出程序是名单的第二个读法，要自己的测试与自己的格式。**重开参数**：某张表的形状在一行一臂里写不下（例如一个臂要按参数再分支），那时这张表改由 Lean 侧导出。
-/

/-! ### 8-44 `shots`：每一页、每个状态 × 1440／1920 × 暗／亮的 PNG 与索引（形状 4 适配器）

`cargo xtask shots [--origin <url>]`（`just shots`，先跑 `build-web`）把每一页拍成 PNG，写进 `target/shots/`，并在同一目录写一份索引 `index.md`。决定见 D10。

```rust
// xtask::shots —— 路由：找产物、找引擎、按页拍、写索引、核对每张图都在
pub(crate) fn run(root: &Path, args: &[String]) -> Result<String, XtaskError>;
// xtask::shots::pages —— 形状 1 判定：拍哪些、叫什么、缺哪些
pub(super) const FRAMES: [Frame; 2];          // 1440×900、1920×1080
pub(super) enum Lighting { Dark, Light }
pub(super) struct Shot { /* route, fold, folds, frame, lighting, states */ }
pub(super) fn routes_in(route_ts: &str) -> Vec<String>;   // BARE 的键，去掉空键，按表序
pub(super) fn missing(dir: &Path, shots: &[Shot]) -> Vec<String>;   // 没写出或写空的文件
pub(super) fn index(shots: &[Shot]) -> String;
// xtask::shots::camera 与 camera.mjs —— 形状 4 适配器：通过 DevTools 量页、拍一张；每次开页一个资料目录、一个 stderr 文件
pub(super) const CASE_PATIENCE: Duration;   // 45 s：一例的上限
// xtask::shots::case —— 形状 1 判定：一例的两次尝试、点名这一例的失败、每次尝试删掉自己的资料目录
pub(super) fn twice<T>(case: &str, attempt: impl FnMut(Attempt) -> Result<T, XtaskError>) -> Result<(T, Took), XtaskError>;
// xtask::render::engine::launch —— 形状 4 适配器：起一个引擎进程，等它（与它的进程树）走完
pub(crate) struct Launch<'a> { cmd: &'a str, stderr: Stderr<'a>, patience: Duration, after_exit: AfterExit }
pub(crate) enum Stderr<'a> { Discarded, KeptIn(&'a Path) }
pub(crate) enum AfterExit { Drain, AwaitTree(Duration) }
pub(crate) struct Ran { stdout: Vec<u8>, tree: Tree }
pub(crate) enum Tree { Released, Stray(String) }
pub(crate) fn run(command: Command, launch: &Launch) -> Result<Ran, XtaskError>;
```

- **一页是一条路由在一个窗口里画出的样子，一页里的状态按屏往下拍。** 内容在 `<main>` 里滚动，所以先用 DevTools 开一次，读取 DOM 并量 `<main>` 的滚动高度与可见高度，得出要几屏（`fold`）；再每屏、每种光照开一次，用 DevTools 拍下 `<main>` 滚到那一屏时的窗口。量的那一次同时记下每个顶层 `section[aria-label]` 的位置，索引里每张图后面列出落在这一屏里的状态名。文件名 `<route>-<fold 两位>-<宽>-<光照>.png`。一页最多拍 `MOST_FOLDS` = 512 屏，主区比这更高的页被当成不停长高的页，第 512 屏之后不拍；索引上这一页的每一行写「第 n 屏，共 n 屏」，n 是被截断后的屏数；运行的输出不单独点名被截断的页。在当前的包上，唯一受这个上限影响的页是 `#/gallery`：量得它在 1440×900 是 372 屏、在 1920×1080 是 251 屏，见 D26。
- **滚到一屏之后，等那一屏画完两帧，并把读数写到预算用完为止。** 插进页面的脚本把 `<main>` 滚到这一屏后，先等一轮 IntersectionObserver，再等两帧 `requestAnimationFrame`，这时页面已定；量到的高度与各状态的位置不是写一次就算，脚本从那以后每 `POLL_MS` = 100 ms 重写一次，直到离 `BUDGET_MS` 不足两轮，所以引擎报告 `Emulation.virtualTimeBudgetExpired` 时虚拟时钟停下，DOM 与 PNG 各在这同一时点读取，预算 `BUDGET_MS` = 8,000 ms。等的时候它一直让一次加载在途：把仪表页面以 `/?hold=<n>` 当图片取，一次落地就取下一次；没有加载在途时，引擎的虚拟时钟从一个计时器直接跳到下一个，中间不出帧；有加载在途时时钟停住、帧照常来，每次加载落地时钟走 10 ms，这一串加载于是既是取帧的手段，也是这一例的计时。帧到了之后加载就停，正常一页只取十几次，重写读到的仍是同一份；一页永远不出帧时加载一直取到预算用完，这一例付满整个预算（约 6.6 s 虚拟时间、约 660 次加载），而不是在一个固定的次数上放弃、留下一份没人看过的页面。决定见 D25。
- **光照经引擎的配色偏好给，不改页面。** 每次开页用一个新的引擎资料目录，页面里的光照设置因此是缺省的 `system`，按 `prefers-color-scheme` 画；引擎开关 `--blink-settings=preferredColorScheme=0` 是暗、`=1` 是亮。这台机器自己的明暗设置于是不影响结果：不带这个开关时，无头引擎跟着操作系统走。
- **两种来源**：缺省开 `just build-web` 产出的包，与 `render` 共享回环 HTTP 服务，截图的根文档在内存中加上仪表脚本与 `render::engine::preloads` 的预取行，构建目录只读；给了 `--origin` 时，路由页开 `<origin>/#/<route>`，那是一座正在服务的城，页面上是真数据，页面不能插脚本，所以每页只拍一屏。
- **拍完核对**：每张计划中的图都要在、都不为空，否则整次运行以 `XtaskError::Cmd` 失败并列出缺的文件名——引擎有时退出了却没写图，一份缺图的索引读起来像是那一页什么都没有。
- **每次开页互不相扰。** 资料目录取标准库的 `std::env::temp_dir()` 下 `sprawling-shots-<pid>/<序号>`，拍完删掉，运行结束时连上一级一起删；引擎的 stderr 写进 `target/shots/engine/<图名>.log`（量屏那一次是 `<route>-<宽>-folds.log`），随图一起上传，卡住的一例因此留下引擎自己说的话。等引擎退出之后，再等它的进程树放开 stdout 管道（`AfterExit::AwaitTree`，上限 `TREE_PATIENCE` = 2 s，与 `render` 排空管道的时长相同；在 Windows 的 Edge 上一次开页常要付满这个上限，一次运行约六百次开页），下一次开页才开始：浏览器先退出、辅助进程后走，是 `render::engine::launch` 已知的行为。过了上限还有辅助进程握着管道，这次开页仍算成功（图已写出），结果是 `Tree::Stray`：macOS 与 Linux 杀掉它的进程组；Windows 上 `taskkill /T` 要领头进程还活着才找得到这棵树，所以留着它。它占着的是自己那份资料目录，下一次开页碰不到它；删不掉的资料目录同样记下，运行结束时每一条都列在输出里，不让整次运行失败。被击败的备选：把 `Stray` 当失败重拍——在 Windows 的 Edge 上实测，辅助进程过 10 s 仍握着管道是常态而非例外，同一例两次都会这样失败，整次运行就停在第一个这样的例上。
- **一例超时就杀整棵树，重拍一次，点名这一例。** 一例（量一次屏或拍一张图）超过 `CASE_PATIENCE` 就杀掉引擎的进程树——Windows 用 `taskkill /T /F /PID <pid>`，macOS 与 Linux 把引擎放进自己的进程组（`CommandExt::process_group(0)`）再 `kill -KILL -- -<pid>`——然后同一例重来一次，重拍的 stderr 写进 `<图名>.retry.log`。第二次也失败时整次运行以 `XtaskError::Cmd` 失败，`cmd` 点名这一例，`msg` 给出两次各自的原因；重拍成功的例在输出里逐个列出。
- **失败**：没有包时 `XtaskError::Doc`，recovery 是 `just build-web`；没有引擎时 `XtaskError::Doc`，recovery 是装一个 Chromium 一族的浏览器或设 `SPRAWLING_BROWSER`；读不出 `BARE` 时 `XtaskError::Doc` 点名 `route.ts`；引擎失败沿用 `render::engine::launch::run` 的 `XtaskError::Cmd`。

**测试**：`shots::camera::tests::the_reading_carries_a_state_written_late_in_the_budget` 用这台机器上的引擎开一页夹具：唯一的状态由一个比早期读数晚得多的计时器挂上，它不靠帧，所以它只量「读数是引擎能给的最后一次」。找不到引擎时 `render` 门已经失败，这个测试没有东西可开，直接结束。**同一夹具的另一半分出来单跑**：`shots::camera::tests::a_frame_after_the_scroll_writes_a_state_the_reading_carries` 里唯一的状态在脚本滚动之后才开始看自己，看见之后的下一帧才给自己挂上 `aria-label`——CodeMirror 只在编辑器进入视口之后的帧里量自己，夹具照这个样子做；它是 `#[ignore]` 的，由 `just shots-frames` 在画得出帧的机器上跑，因为 hosted runner 的引擎在 dump 那一跑里一帧都不画（D25 记的同一个读数），前提在那台机器上是缺席而不是假，留在 `just check` 里则每一次 CI 都红。`shots::pages::tests::every_route_gets_four_pictures_and_a_missing_one_is_named`：一份夹具 `route.ts` 读出的每条路由，在两个宽度、两种光照下各有一张图，夹具目录里缺一张时 `missing` 恰好点名那一张。`shots::case::tests`：`twice` 第一次失败第二次成功时报 `Took::Retried`，两次都失败时的错误点名这一例。`render::engine::launch::tests` 用测试二进制自己当夹具进程：stderr 进了 `KeptIn` 的文件；一个超时的进程连同它的子进程被杀掉，管道随即关闭；`AwaitTree` 收得到辅助进程在浏览器退出之后才写的输出。真跑要先 `just build-web`，归整合者或前端会话。

**本节属门禁机具，与产品代码分开提交。**

D10 **截图矩阵是给人看的产物，不是门。** `cargo xtask shots`（§8-44）不进 `gates::GATES`，不断言任何性质，也不比较两张图：它产出每一页在两个宽度、两种光照下的 PNG 与一份索引，给改画面的人与验收的人逐张看。理由与 `render` 断性质、不断图片（本规格的「`render`」一节）是同一条：截图对比会被字体 hinting 弄红，也放过没人拍过的错版面，所以机器判性质，人判图片，两件事各有一个工具。页面清单不另写一份：路由取 `RefRain/src/core/route.ts` 里 `BARE` 那张表的键，一个页面里的状态取画出来的页面上每个带 `aria-label` 的顶层 `section`（`#/gallery` 的每个夹具就是这样画的），所以前端改了外壳或加了夹具，这个工具不用跟着改。浏览器只经 `render::engine::browser` 找，与 `render` 门在同样的地方找同样的牌子。被击败的备选：①把截图当 `render` 的第六次开页——门就要为一件不判的事多开一次引擎，门名册上也多一个不会变红的步骤；②在 xtask 里写一张页面清单——前端加一条路由而这里没加，那一页就悄悄没有图。

D25 **截图等滚动之后的两帧，等的时候用一次在途的加载停住虚拟时钟，并把读数一直重写到预算用完。** CodeMirror 编辑器只在进入视口之后的帧里量自己（IntersectionObserver 的回调要求量，下一帧的 `requestAnimationFrame` 才量），而 `--virtual-time-budget` 下的引擎在没有加载在途时从一个计时器跳到下一个、中间不出帧，所以滚到一屏之后预算可能先用完，行号栏留着估计的行高——画廊里 RefRain 的几屏就是这样拍坏的。脚本因此滚完之后等一轮 IntersectionObserver 和两帧，并在等的时候让一次加载一直在途，把时钟停住、让帧进来。帧到了之后页面就定，但这一例还没结束：引擎的两个输出都在预算用完那一刻产生，所以读数跟着重写到那一刻，引擎拿到的是它自己能给的最后一次读数，读数与图片因此看的是同一个页面。被击败的备选：①用 `setTimeout` 等——计时器正是虚拟时钟跳过去的东西，等多久都不出帧；②加大 `render::engine::BUDGET_MS`——两个工具开页的方式要一致，而且更大的预算只是让时钟跳得更远，并不多给一帧；③在客户端给 CodeMirror 一个同步量的钩子——为了截图改产品代码，且每一种只在视口里量的部件都要一个钩子；④在一个固定的加载次数上放弃——那个次数是一次测量的命名（hosted runner 上，量屏那一例在 100 次加载里没等到帧，读数里一个滚动之后才出现的状态都没有），把它写进脚本等于把一次测量的偶然当上限，帧来晚一点这一例就悄悄留下一份没人看过的页面。重议的参数：引擎改用由调用方发帧的模式（BeginFrame 控制），或页面能在预算耗尽前发出同等的可复验就绪信号。**这一条的性质分两处查，因为只有一处在这台机器上成立**：计时器那一半由 `shots::camera::tests::the_reading_carries_a_state_written_late_in_the_budget` 在 `just check` 里查，帧那一半由 `shots::camera::tests::a_frame_after_the_scroll_writes_a_state_the_reading_carries` 在 `just shots-frames` 里查——前者不靠帧，每台机器上都成立；后者要一个画得出帧的引擎，而 hosted runner 上没有，留在 `just check` 里就是每天一次的假红。

D26 **上限从 200 提到 512：量出来的画廊高度定下限，余量定这个数。** 当前的包上 `#/gallery` 在 1440×900 是 372 屏、在 1920×1080 是 251 屏（`<main>` 的 scrollHeight 除 clientHeight），200 屏的上限让这个页的 172 屏与 51 屏从未拍过，RefRain 源码、文本、替换草稿几个夹具正在其中；没被拍过的屏没有人判过，而这一页正是夹具最多、最该看的一页。512 不是照 372 抄：画廊每加一个夹具就长高一次，只比今天高一点的上限下一次加夹具就得再动；512 屏仍让一个真的不停长高的页结束。被击败的备选：①不设上限——一个不停长高的页会让整次运行跑不完；②按路由给上限——第二个家，路由表里没有页的高度；③按运行时间设上限——时间随机器和负载变，屏数是页面自己的性质。重议参数：画廊量到 512 屏，或某个页真的不停长高。
-/

/-! ### 8-45 `wiring::class`：§19-2 的 `class` 列与中继的匹配是一个决定（形状 1 判定）

```rust
enum Class { Read, Act, LocalOnly }                                         // 拼法同 remote_access::door::VerbClass
fn stated(root: &Path) -> Result<Stated, XtaskError>;   // def Command.verbClass 的每一臂，与写着它们的文件
fn coded(root: &Path) -> Result<BTreeMap<String, Class>, XtaskError>;            // sprawling 包里 fn command_class 的每一臂
fn judged(all: &[String], stated: &Stated, coded: &…) -> Vec<Violation>;
```

- **表说给读者，匹配说给设备**：`Sprawling/wire/Spec.lean` §19-2 的 `class` 列是远程设备的一帧属于哪一类的陈述，`bin::outside::verbs::command_class` 是中继据以放行的穷尽匹配（`Sprawling/wire/Spec.lean` §8-65）。两者谁也推不出谁，门把两者逐个动词对照，`wiring` 的同一次运行里报出。
- **缺臂点名那个动词**：一个动词在 `def Command.verbClass` 里没有一臂，或那一臂的右侧读不成 `.Read`／`.Act`／`.LocalOnly` 之一，违规写「`<动词>` has no class in `def Command.verbClass` …」，替代办法是写 `.LocalOnly`，除非人决定了城外的设备可以做它。Lean 对漏了构造子的 `def` 编不过，可门不跑 Lean，所以这一条在门里同样判。整个 `def` 都不在时每个动词各报一条，定位在 wire 的 `Spec.lean`。
- **两边说法不一点名动词与两个值**：「`<动词>` is <表的值> in the table and <匹配的值> in `command_class`」。
- **匹配按文本读**：从 `fn command_class` 读到函数结束，每个 `Command::<动词>` 归到它后面第一个 `=> VerbClass::<值>`。函数按包找（`members` 的 `sprawling`），与 `performed` 按包找 `run_command` 同一个理由：拆文件不让门读空。找不到这个函数以 `Doc` 拒判。
- `class` 写成 `def Command.verbClass` 的一臂一行，右侧是 `.Read`／`.Act`／`.LocalOnly`，与 `remote_access::door::VerbClass` 和中继匹配里的 `VerbClass::<值>` 同一个拼写（D8：门比的是同一个拼写，小写的写法不再收）；读法与 reach 的 `def Command.reach` 相同（§8-43），违规定位在写着这些臂的文件。

**测试**：`wiring::class::tests::a_verb_whose_class_arm_is_not_a_class_is_named_by_its_verb`：夹具的 `def Command.verbClass` 里一臂用小写拼写、一臂与夹具匹配说法不一，两条违规按动词点名，都定位在夹具的 `Spec.lean`。

**本节属门禁机具，与产品代码分开提交。**

D11 **动词类由表与中继的匹配各写一次，门对照两者。** `wiring` 读 §19-2 的 `class` 列，也读 `sprawling` 包里 `command_class` 的每一臂，逐个动词比（§8-45）。理由：表是人读到并决定的地方，匹配是设备真正碰到的地方，两者都要；只有一处时，要么决定藏在代码里没人读，要么二进制要在启动时解析一份 Markdown 来授权。按文本读匹配而不是用 `syn` 解析：门要的只是「哪个动词归哪个值」，臂的形状由穷尽匹配自己守着，`syn` 的模式树在大版本之间换形，门不该为一张两列的对照表跟着它走。被击败的备选：①只判表里每行都有 class，不读代码——表与中继各自漂开时没有红；②在 wire 里给 `Command` 加 `class()` 再让门读它——wire 要么依赖 `remote_access`，要么另立一个同值的枚举（wire D6）。重开参数：`command_class` 的臂长出守卫条件（同一个动词按参数分两类）时，文本读法不够，改用 `syn`。
-/

/-! ### 8-46 `guard` 判工作区 lint 表与源码抑制理由（形状 1 判定）

`guard::reason` 读取源码树中的 Rust 属性，包括未在本平台编译的分支和
`cfg_attr` 内嵌属性。每个 `expect` lint 属性必须给出非空白的字符串
`reason`，违规位置为属性名所在的源码行。

D91 **理由随 lint 属性进入源码门判定。** 只在文档约定会漏掉缺少理由的
属性，为单个平台配置编译检查也会略过其余平台的分支。源码门检查属性形状，
理由是否足以支持这处抑制由评审判断。被否：匹配源码文本，因为注释与字符串
可以携带同形文本且合法的属性允许跨行。宏展开后的属性由编译阶段处理。

`wall::check` 读根 `Cargo.toml` 的 `[workspace.lints]`，再经 `members`（§8-39）读每个成员的清单：

- **叶子**（目录是 `LEAF`，`Sprawling/desktop/ffi`）：它的 `[lints.rust]`／`[lints.clippy]` 与根 `[workspace.lints.rust]`／`[workspace.lints.clippy]` 逐键比对，两个方向都比，例外只在 `RECORDED`（今天一行：`rust.unsafe_code`，理由见 `Sprawling/desktop/Spec.lean` D14）。不相等且不在 `RECORDED` 即红，位置写 `Sprawling/desktop/ffi/Cargo.toml [lints.<表>] <键>`；在 `RECORDED` 而两侧已相等，红在那一行上，替代写「删去这一行」。
- **其余成员**：`[lints]` 恰是 `workspace = true`；不是即红，位置写那个成员的 `Cargo.toml [lints]`，替代写「改成 `workspace = true`」。
- **叶子不在成员里**：红在 `LEAF` 上，替代写「划掉 `LEAF` 与它在 `RECORDED` 里的行」，因为一条没有对象的例外是谁都没有再决定过要给的许可。
- 读不出的清单是 `XtaskError::Doc`。

**测试**：`guard::wall::tests` 在 `judge` 上判夹具清单：叶子的表与根表只差 `unsafe_code` 时无违规；少一条、放宽一条、多一条各一例；一个别的成员写了自己的表；叶子不在成员里；`unsafe_code` 两侧相等时那一行须划掉。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-47 `spec` 门认得检验器自己的规格（形状 1 判定）

检验器 `Tools/adversary` 不是 cargo 的包，`members` 列不出它，而它的规格从 Markdown 迁到 Lean 时落在 `Tools/adversary/Spec.lean` 与 `Tools/adversary/spec/`（ARCHITECTURE.md §11，`lakefile.toml` 为它加 `Tools.adversary.Spec` 与 `Tools.adversary.spec.+` 两个 glob）。门因此按位置分出第三种文件主人：

```rust
// xtask::spec
const CHECKER: &str = "Tools/adversary";        // 检验器的目录，两个子模块共读这一处
// xtask::spec::source
enum Owner<'a> { Checker, CheckerSpecification, Package(&'a Member) }
// xtask::spec::effective
pub(super) fn one_per_package(root: &Path, out: &mut Vec<Violation>) -> Result<(), XtaskError>;  // 包，再加检验器
```

- **检验器的规格**是 `Tools/adversary/Spec.lean` 与 `Tools/adversary/spec/` 下的 `.lean`。它只 import 工具链自带的库与 `Tools.adversary.Spec`、`Tools.adversary.spec.*`；import `Sprawling`（检验器）或任何一个 crate 的规格都是一条违规，拒词点名那个模块，替代是「import 工具链的库或本规格的分部」。理由是 ARCHITECTURE.md §11 那一句「no part imports the checker」：规格陈述检验器要守的性质，检验器实现它们，一份 import 了实现的规格就成了实现的第二份读法。
- **检验器**是 `Tools/adversary/` 下其余的 `.lean`，规则不变：只 import `Sprawling` 与工具链的库，所以它也 import 不到自己的规格。
- **一份生效规格**：第一条断言在包之外再判 `Tools/adversary` 一次，那里的 `*-SPEC.md` 与 `Spec.lean` 合起来至多一份。
- **引用的路径在盘上**：第五条也读检验器的规格。

**测试**：`spec::tests` 在夹具上判：检验器的入口 import 自己的分部不报；分部 import `Sprawling.Door` 报；检验器的源文件 import 规格报；规格引用一个不在盘上的路径报；Markdown 与 Lean 两份规格并存报。

**本节属门禁机具，与产品代码分开提交。**

D13 **检验器的规格由位置认出，不由 cargo 认出。** `spec` 门按路径把 `Tools/adversary/Spec.lean` 与 `Tools/adversary/spec/` 认作检验器的规格（§8-47），常量 `CHECKER` 是检验器目录的唯一拼写。理由：检验器是一个 Lean 程序，不进 workspace 也不进发布物（`Tools/adversary/Spec.lean`），cargo 没有一个包能代表它；而它的规格与 crate 的规格守同一组规则——一份生效规格、不 import 检验器、引用的路径在盘上——所以门要认得它，否则它整份落在「检验器」那一侧，入口 import 自己的分部会被报成违规，分部 import 检验器反而放行。被击败的备选：①给检验器造一个只为门存在的 `Cargo.toml`——一个包从此出现在 `members`、depmap、modmap、`unused` 的每一次遍历里，为了一个不编译 Rust 的目录；②在 `architecture.toml` 里登记它——那张表登记 Rust 模块，检验器的规格不是任何 Rust 模块的锚点。**重开参数**：第二个不是 cargo 包的目录也有了 Lean 规格（例如 `client` 的 §7），那时位置表从一个常量变成一张表。
-/

/-! ### 8-48 `header`、`length`、`modmap` 读 `.zig`（形状 1 判定）

ARCHITECTURE §2 准一片 Zig 叶子进树的第 5 条要求这三道门读 `.zig`。今天树里的 `.zig` 只有 `Sprawling/desktop/ffi/zig/` 下的三份，三道门按同一个扩展名认它们，不按这个目录认，所以下一片叶子落在哪里都一样受判。

```rust
// xtask::header
pub(crate) enum Leader { Rust, Zig, Lean }   // Zig 的行注释与 Rust 同为 `//`，正文仍是 NOTICE
// xtask::length::zig —— 形状 1 判定：一份 Zig 源码的函数，按 Zig 的词法读
pub(super) fn measure(text: &str) -> Vec<Body>;          // 每个具名且带函数体的 `fn`，`test` 声明里的除外
// xtask::length::measurement
pub(crate) struct Body { name: String, line: usize, lines: usize }   // 一个函数体从 `fn` 到右花括号
pub(crate) struct Found { body: Body, args: usize }                   // Rust 一侧多一个参数数
```

- **header**：同一次全树遍历收 `.rs` 与 `.zig`，引导符按扩展名取 `Leader`；判据不变：前四行逐字节等于 `notice(leader)`，且第二份头即红。违规的规则写「every .rs and .zig file carries …」。
- **length**：每个包（§8-39）目录下的每个 `.zig`，嵌套包里的文件只量一次。函数面用 Rust 同一个预算（`budgets.toml` 的 `function_length`）、同一条 `data` 形状豁免；参数面不判 Zig（D15）。函数从 `fn` 那一行量到函数体的右花括号那一行，与 Rust 一侧取 `fn` 记号与块尾的量法相同；没有函数体的原型（`extern` 声明）不量；`test` 声明之内的函数不量。
- **modmap**：受判包目录下的每个 `.zig` 都要登记，不论在不在 `src/` 下——Zig 文件没有 `build.rs` 那种不是模块的文件，也没有索引文件豁免。条目以 `.rs` 或 `.zig` 结尾才进判定。行名写 `<family>::…::zig::<文件名>`，`desktop_ffi` 的三份是 `desktop::ffi::zig::boundary`、`desktop::ffi::zig::leaf`、`desktop::ffi::zig::step`，family 仍是 `desktop`（`family_of` 按名字前缀取）。磁盘一侧按仓库相对路径去重：`Sprawling/desktop` 的目录包含 `Sprawling/desktop/ffi`，同一个文件不报两次。
- **失败**：`.zig` 读不出是 `XtaskError::Io`；词法上不完整的文件（一个函数体没有右花括号）不是判不动，那个函数量到文件末尾，因为 `zig fmt --check` 与构建会先拒这份文件。

**测试**：每道门在自建的夹具上判一份 `.zig`：`header::tests::a_zig_file_without_the_header_is_named`（一份缺头的 `.zig` 与一份带头的 `.rs`，只点名前者）；`length::tests::a_long_zig_function_is_named_and_a_long_zig_file_is_not`（`root::fixture::relocated` 上一份四百多行、含一个超过函数预算的函数的 `.zig`，只点名那个函数；`test` 声明里同样长的函数不报）；`length::zig` 的单测：返回类型里的 `union(enum) { … }`、`error{ … }` 不是函数体，字符字面量 `'{'`、字符串与 `\\` 多行字符串里的花括号不计，`extern` 原型不量，`test` 声明里的函数不量；`modmap::tests::an_unregistered_zig_file_is_named`（夹具里一份未登记的 `.zig` 被点名，一份登记了的不报）。

**本节属门禁机具，与产品代码分开提交。**

D15 **Zig 的函数按 Zig 的词法量，不引解析器；参数面不判 Zig；`test` 声明里的函数不量。** `length` 量 Rust 用 `syn`，§13 记着按行数括号会错的三处：`#[cfg(test)]` 被当成文件截断点、`'{'` 被当成开括号、跨行字符串。Zig 的词法让这三处各有一个确定的答案：语言参考的 Comments 一节写「There are no multiline comments in Zig (e.g. like /* */ comments in C). This allows Zig to have the property that each line of code can be tokenized out of context.」；文法里 `string_char` 与 `char_char` 都排除换行，只有 `\\` 开头的多行字符串跨行，而它像注释一样到行尾为止；`test` 是关键字，测试只能写成 `test` 声明。于是 `length::zig` 只认行注释、字符串、字符字面量与多行字符串四种要跳过的东西，剩下的花括号与圆括号就是结构。函数体之前唯一会出现花括号的地方是返回类型（文法 `FnProto` 的 `TypeExpr`），那里的花括号只跟在 `error`、`struct`、`enum`、`union`、`opaque`（可带一个括号里的参数）、`switch (…)` 或一个块标签之后，量法跳过这些组，第一个别的 `{` 就是函数体。**参数面不判 Zig**：本仓的 Zig 只做 C ABI 叶子，一段缓冲过边界是 `(ptr, len)` 两个参数，`extern` 原型是 Win32 自己的签名，把它们收进一个 `extern struct` 就为一条管 Rust 数据团的规则改了边界的 ABI。**`test` 声明里的函数不量**：它只在 `zig test` 下编译，`build.rs` 链进二进制的库里没有它，与 Rust 的 `#[cfg(test)]` 同理。被击败的备选：①调 `zig ast-check` 或 `zig fmt` 取结构——每台跑 `cargo xtask gates` 的机器就都得装 Zig，而 Zig 今天只是编叶子的前置，且没有一种稳定的 AST 输出；②引 tree-sitter-zig——为三份文件往工作区工具链里加一个 C 构建依赖；③不量 Zig——叶子的函数就无人看守，而 ARCHITECTURE §2 准一片叶子进树的第 5 条要求它受同一个函数预算。重开参数：本仓进来一份不是 C ABI 叶子的 Zig（参数面随之进来），或 Zig 的文法让返回类型里出现上面五种之外的花括号。
-/

/-! ### 8-49 可发布的包只编译它自己带着的文件：`packaged` 门与 `guard::version`（形状 1 判定）

**要挡的事**：`cargo package` 把一个包目录里的文件打进 `.crate`，crates.io 上只有这份文件；验证构建与 `cargo install` 都在解开的包里编译。一个 `include_str!("../../../docs/x.md")` 在工作区里编得过，在包里指向 `target/package/` 或 registry 目录之外不存在的文件，构建失败；而这个失败只在有人发布或安装时才看得见。依赖那一侧同理：一个 path 依赖没有 `version` 就发布不了，`version` 与被依赖包的版本不一致时 cargo 拒绝解析。

```rust
// xtask::packaged
pub(crate) fn check(root: &Path) -> Result<Vec<Violation>, XtaskError>;
// xtask::guard::version
pub(super) fn pins(workspace: &toml::Value, members: &[(String, toml::Value)]) -> Vec<Violation>;
// xtask::package
pub(crate) fn workspace_package(root: &Path, key: &str) -> Result<String, XtaskError>; // 根清单 `[workspace.package]` 的一个字符串
pub(crate) fn package_field<'a>(manifest: &'a toml::Value, key: &str) -> Option<&'a str>;
```

**`crate-size` 判什么**：`cargo xtask crate-size` 在客户端构建之后，由 Cargo 同批打包准备发布的工作区成员。检查读取各个实际 `.crate` 的压缩文件长度，超过 crates.io 的 10,485,760 字节上限时，给出绝对路径、长度及重新打包的命令，退出 1。缺少客户端入口时给出带 `crate-size-bundle-missing` 错误码的 TOML 诊断，恢复命令是 `just build-web`。缺少客户端入口、Cargo 失败或归档不可读时，xtask 进程退出 2。CI 的 `gates-artifacts` 跑这条检查，发行的 `publish` 等候该结果。

D48 **包大小从生成的归档读取。** 发布 0.18.0 时 Cargo 打出 12.4 MiB 的主包，crates.io 在另外 19 个包上传后以 HTTP 413 拒绝主包。提前称量每个准备发布的压缩包能在任何渠道上传之前暴露超限。被否的是用前端目录的原始大小估算，因为 Cargo 的归档还含 Rust 源码与清单，不同文件的可压缩性也不同。测试用上限和超出 1 字节的文件验证边界。

**`packaged` 判什么**：

- **哪些包**：`members`（§8-39）里 `publish` 为 `Registry` 的包；`publish = false` 的工具包（xtask、citysim）不判，因为它们不会被打包。
- **哪些文件**：从每个包的 `roots`（lib、bin、构建脚本、过程宏的源文件）出发，沿 `mod` 声明走。没有 `#[path]` 的 `mod name;` 落在「子模块目录」下的 `name.rs` 或 `name/mod.rs`：`lib.rs`、`main.rs`、`mod.rs`、构建脚本与经 `#[path]` 载入的文件，子模块目录就是文件自己的目录；其余文件是自己目录下与文件同名（去掉 `.rs`）的子目录；内联 `mod a { … }` 在其上再加一段 `a`。带 `#[path = "p"]` 的声明落在声明它的文件的目录加 `p`（内联块里再加内联模块那几段）。cfg 谓词在 `test` 为假时不能成立的项不进（D16）：它是 `test`；或它是 `all(…)` 且某一支如此；或它是 `any(…)` 且每一支都如此；`not(…)` 与别的谓词都算可能成立。一个声明找不到文件，门判不动，`XtaskError::Doc` 点名声明它的文件与模块名。
- **哪些调用**：走到的每个文件里、不在上面那种测试项内的 `include!`、`include_str!`、`include_bytes!`，连同嵌在别的宏的记号里的。参数有三种读法：字符串字面量按文件所在目录解析；`concat!(env!("OUT_DIR"), …)` 是构建脚本的输出，不判；`concat!(env!("CARGO_MANIFEST_DIR"), "…", …)` 按包目录接上其余字面量。别的写法门读不出它指向哪里，一律是一条违规，替代是改成上面三种之一。
- **判据**：解析出的路径按词法消去 `.` 与 `..` 之后，落在包目录之内，且不落在嵌套在其中的另一个成员的目录里（cargo 打包时把带 `Cargo.toml` 的子目录整个留下）。违规的位置是 `<文件>:<行>`，规则写「a published package compiles only files it carries」，替代写「把文件挪进拥有它的包；或由构建脚本找到它、写进 `OUT_DIR`；或让那个包交出一个常量给这里读」。

**`guard::version` 判什么**：根清单 `[workspace.dependencies]` 里每一个带 `path` 的项，`version` 恰是 `=` 加 `[workspace.package] version`；没有、或写成别的，红在 `Cargo.toml [workspace.dependencies] <键>` 上，替代给出应写的那一行。成员清单的任何依赖表（`dependencies`、`dev-dependencies`、`build-dependencies`，以及 `target.<cfg>` 下的同名表）里带 `path` 的项都红在 `<目录>/Cargo.toml <表> <键>` 上，替代写「改成 `<键> = { workspace = true }`」：路径与版本只在根清单写一次。版本的唯一权威仍是 `[workspace.package] version`，guard 不另抄一份，只判那十几行 `=` 钉子与它相等；cargo 的依赖表不能写 `version.workspace`，所以钉子必然是抄件，这道判定就是它们的持有者。

**`xtask::package` 的 `workspace_package`**：`[workspace.package]` 的字段只经它读。`package` 与 `channel` 取 `version`，`channel` 取 `description` 写根包描述，并取 `repository` 写进每个 npm 包的 `repository` 与 `homepage`（原先是 `channel.rs` 里的常量 `REPOSITORY`，与根清单是同一个事实的两个家）；guard 经 `package_field` 读已解析的根清单。

**测试**：`packaged::tests` 在 `root::fixture` 上建一个小工作区：一个可发布的包的 `lib.rs` 写 `include_str!("../../x.txt")` 必须报一条违规并点名那一行；包内的 `include_str!`、`concat!(env!("OUT_DIR"), …)`、`#[cfg(test)] mod tests;` 声明的文件里的包外 `include_str!`、`#[path]` 载入的文件里的包外 `include_bytes!` 各一例，只有最后一例报；`publish = false` 的包里的包外 `include_str!` 不报。`guard::version::tests` 在夹具清单上判：工作区 `0.0.8` 而某项写 `=0.0.7` 报一条；缺 `version` 报一条；一个成员按路径点名工作区包报一条；全都对时无违规。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-51 `motion`：曲线与时长只住主题；`color` 判玻璃；`render` 判对话页的常驻入口（形状 1 判定）

**要挡的三件事**，都是 docs/frontend-method.md §4-43 与 refrain P2、P6、P11、P12 写下、而今天没有机器读者的规则：一条过渡在视图里自己写曲线或毫秒数，于是同一种位移有五个答案；玻璃的不透明度被调低到字压不住背后；对话页长出一条固定的顶栏或浮动操作栏，或常驻入口悄悄变多。

```rust
// xtask::motion
pub(crate) fn check(root: &Path) -> Result<Vec<Violation>, XtaskError>;
fn literal_at(line: &str) -> Option<&'static str>; // 一行里第一处被拒的写法
// xtask::color::glass
pub(super) fn judge_glass(source: &str, mode: Mode) -> Vec<Violation>;
// xtask::render::talk
pub(super) fn the_conversation_page_holds_its_controls(
    drawn: &[Drawn], at: &str, words: &Words, out: &mut Vec<Violation>,
) -> Option<u64>;                      // 这一次开页里对话页常驻入口的最大计数
pub(super) fn talk_controls_within_register(
    counted: Option<u64>, register: &toml::Value, at: &str, out: &mut Vec<Violation>,
);
```

**`motion` 判什么**：`RefRain/src` 与替代外观的目录 `RefRain/swap/`（不在盘上就不走，`walk::client_files`）下每个 `.tsx`、`.ts`、`.css`、`.html` 文件（主题——入口 `RefRain/src/theme.css` 与 `RefRain/src/theme/` 里它 import 的部分，`theme::is_theme`——是产地，豁免，与 §8-8 的产地表同形），逐行找下面的写法，一行至多一条违规，位置 `<文件>:<行>`。每一行都找：

- `cubic-bezier(`；
- `linear(` 与 `steps(`，**只在括号里第一个非空白字符是数字、`.` 或 `-` 时算**：CSS 的这两个函数只收数，而 `{#snippet steps(each: Walk)}` 是一个名叫 `steps` 的片段，不是一条时间函数；
- Tailwind 的 `duration-<数字>` 与 `duration-[`、`ease-[`，前一个字符不是字母、数字、`-` 或 `_`（`group-hover:duration-150` 的冒号算边界，`--transition-duration-short` 不算）；
- 变体 `motion-reduce:` 与 `motion-safe:`，边界同上。替代写 `still:`（D36）。

样式表行（`sheet::lines` 判为 `Reading::Sheet` 的行：组件的顶层 `<style>` 块、主题之外的 `.css` 与 `.html`，§8-8 D35）另找三种：

- `@keyframes`：动画的词表住在主题的动效部分，组件用那里的类；
- 声明 `--ease-*`、`--transition-duration-*`、`--animate-*`、`--default-transition-*`（前面是行首、空白、`{` 或 `;`，后面跟名字与冒号；`var(--ease-arrive)` 是读，不是声明）；
- `transition`、`transition-duration`、`animation`、`animation-duration` 的值里出现时长字面量（按空白、逗号与括号切开后，形如 `<数>s` 或 `<数>ms` 的一段，如 `200ms`、`.2s`、`1.5s`）。值从属性的冒号起到下一个 `;` 或 `}` 止，可以跨行，字面量报在它所在的那一行。值只能读 `var(--transition-duration-*)` 与 `var(--ease-*)`：`data-motion="off"` 与机器的减少动效都把时长令牌归零（docs/frontend-method.md §4-43），只读令牌的样式表因此自动服从动效关闭，这就是规则的理由。

规则写「a transition's curve and duration are named once, in the client's theme」，替代写「`duration-short|panel|page` 与 `ease-arrive|leave`（docs/frontend-method.md §4-43）；要第四种时长或第三条曲线，先在主题的动效令牌里声明它」。**不读**：`style=` 里的 `animation-duration` 与 `animation-delay`（城市插画的环境动画与逐个错开的延迟，不是位移）、样式表里的 `animation-delay` 与 `transition-delay`、`delay-*`（悬停意图的门槛，4-18，不是动效的时长）。

D36 **动效关闭是人的选择，也是机器的；组件写 `still:`，不写 `motion-reduce:`。** `motion-reduce:` 与 `motion-safe:` 只听操作系统的 `prefers-reduced-motion`：人在外观组把动效关掉、系统没要求时，按钮按下的缩放照旧发生。`still:` 是主题动效状态部分（`RefRain/src/theme/motion-state.css`）里的 `@custom-variant`，与那里的三态同义：在 `data-motion="off"` 的子树里成立；系统要求减少动效、且根元素不是 `data-motion="on"` 时成立。Tailwind 自带的动画（`animate-pulse` 等）的曲线与时长不是本项目的令牌，主题用 `--animate-*: initial` 清掉，`pulse` 改成主题动效部分里读 `--transition-duration-page` 的类，进动效关闭的清单。被击败的备选：在每个调用处写任意变体 `[[data-motion=off]_&]:transition-none`——三态的规则就有了十三份抄本。**重开参数**：Tailwind 的 `motion-reduce:` 能读一个由页面属性给出的偏好。

**`color` 多判一件事：玻璃按自己的不透明度盖在页面最亮的表面上，字仍够得到层级。** `judge_glass` 在每种打光的读法上各跑一次（§8-8 的 `Mode`）：读 `--glass-opacity: <n>%`（缺席、不是 1–100 的整数百分数各是一条违规），读 `--color-glass` 单跳到的那一档、`raised-hover` 单跳到的那一档、`--color-text` 的明度与 `--tier-text`；把玻璃那一档的 sRGB 按 n% 盖在 `raised-hover` 那一档上（逐通道在编码空间里线性混合，即引擎合成一层半透明底色的做法），算 `--color-text` 对合成色的 APCA Lc，低于 `--tier-text` 即红，拒词写出两种打光里哪一种、够到多少、要多少。**为什么是 `raised-hover` 而不是最亮的墨**：玻璃的模糊（24 px）把背后的字摊进它所在的表面，留下的是表面；页面画面积的表面里最亮的是悬停中的抬起控件。墨不按面积画，按墨判会把不透明度逼到 97%，玻璃就不是玻璃了。`glass` 进 `ROLES`（§8-8 的封闭词表），共 22 个。

**`render` 多判两件事，都在画廊里每一张对话页上**。对话页是这样认出来的：一个可及名等于 `lang.json` 里 `region_conversation` 值的区域，与一个可及名等于 `region_edge` 值的区域（区域是地标或带名字的 `section`：同一个词在区域里还会作别的字出现，例如对话模式也叫「对话」），二者最近的共同受测祖先（画廊里是那一个 Case 的 `section`）就是一张对话页；整次开页一张也没有，是一条违规（拒词：`the gallery draws no conversation page`），因为一道找不到对象就沉默的门会替一张没人看过的页面报绿。

1. **对话区里没有固定导航，也没有浮动操作栏**（P2）：对话区域之内，一个画出来的可操作控件若在一个会滚动的祖先里（`down` 或 `across` 为 `Scrolls`：它随内容走），或在 `role` 为 `alert`、`status` 或 `dialog` 的祖先里（需要及时恢复的故障提示与展开面，P2 明说不限制它们），就不是常驻的；其余的是常驻控件。**对话框由它的文本框认出**：区域里第一个不随线程滚动的文本框（`TEXTAREA` 或 `role="textbox"`）的上缘是一条线，常驻控件的下缘越过这条线就属于对话框（同一行的硬币键、横线下的设置行），整个落在线上方就是固定导航或浮动操作栏，红，拒词给出控件与它的位置。**唯一的例外是对话的页头**：对话区域里一个 `<header>`（探针按地标量它）之内的第一个常驻控件不红，计入对话框那一簇；同一个页头里的第二个常驻控件照样红。那一个控件是地址行（`RefRain/Spec.lean` 4-10a）：方向 D 不给对话页任何位置控件，地址只在页头画一行，按下打开命令面板，触屏没有 Accel-`/` 时它是到达面板的唯一入口；一个控件的页头说不出导航，两个就开始是一条栏。区域里没有这样的文本框也是一条违规。探针不量 `<form>`（它既不是地标、控件，也没有 `role`），所以对话框不按表单的名字认。
2. **常驻入口按三簇计数**（P11）：一张对话页里，对话框那一簇的常驻控件，加上可及名等于 `region_edge` 与 `region_inspect` 值的两个区域之内画出来的可操作控件。每次开页取各张对话页里最大的那个数，与 `Tools/xtask/budgets.toml` 的 `[talk_controls]` 比：大于 `best_count + slack_count` 即红，规则写棘轮（与体积登记同形：数可以自由变小，变大只许在余量之内）。`region_inspect` 是右侧打开时检视面那一簇的地标名；右侧没开的对话页那一簇计 0。

**为什么按区域的名字认页与簇，而不是按类名**：门读的是画出来的页（§8-13），类名是写下来的；名字既是屏幕阅读器跳转用的那个名字，也是 `lang.json` 里的一个键，门经 `lang.json` 读这个键的每一种语言的值，不另抄一份：画廊按浏览器的语言画，跑门的机器说中文时地标就叫中文名。

**为什么不读 `position`**：探针今天不写计算后的 `position`（`browser::survey::Drawn` 没有这一格），而「不随内容滚动、又不属于对话框」正是 P2 要拦的那一类，用已有的读数（父链、滚动轴、地标名、角色）就说得出来；改 `Sprawling/browser` 的探针不能与改门同一个提交（§8-38 同理）。

**登记**：`[talk_controls]` 有 `what`、`measured_by`、`status`、`best_count`、`slack_count`。`status` 不是 `gated`，所以 `budget` 门不去称它（`budget::gated_rows` 只取 `status = "gated"` 的字节行）；读它的只有 `render`。`best_count` 由已验收的夹具登记，设计目标 8（refrain §5）写在行旁的注释里，不是一个门读的数。

**测试**：`motion::tests` 判 `literal_at` 的正反例（三种函数、`steps(each`、`duration-150`、`hover:duration-[90ms]`、`ease-[`、`duration-panel`、`--transition-duration-short` 各一例）；`color::tests` 判玻璃：今天的样式表两种打光都绿，把 `--glass-opacity` 改成 40% 时浅色那一面红，缺这一行时红；`render::talk::tests` 在手写的 `Drawn` 夹具上判：对话框里的控件、滚动区里的控件、`status` 里的控件都不红，对话地标里一个不在三者之中的按钮红；三簇各两个控件计 6；计数大于登记时红、等于时不红；画廊没有对话页时红。

D20 **曲线、时长与玻璃的下限各有一个机器读者，且读者读的就是层叠用的那个数。** `motion` 拒绝主题之外的时间函数与 Tailwind 的时长字面量，`color` 用 `--glass-opacity` 本身判玻璃的可读性，`render` 用画出来的页数对话页的常驻入口。理由：三条规则写在 docs/frontend-method.md §4-43 与 refrain P2、P6、P11、P12 里，若没有读者，第一个赶时间的视图就会写下 `duration-200`、第一次调玻璃的人就会把字调到读不清；而玻璃那一条若另立一个 `--glass-floor` 给门读，层叠用的数与门判的数就是两个可以分开的家。被击败的备选：①只拒 `cubic-bezier(` 等三个函数（路线图的原文）——同一种位移今天有 90、100、120、150、200 ms 五个答案，函数一个都没写；②按类名认对话页的三簇——类名是写下来的，门判的是画出来的页；③在探针里加 `position` 一格再判 `fixed`——那是改 `Sprawling/browser`，与门不能同一个提交，而父链与滚动轴已经说得出同一件事。**重开参数**：`browser::survey` 下一次加读数时，对话页的两条性质迁进去（§8-38 的同一条）；客户端出现第二个产地（例如第二套主题），`motion` 的产地从一个主题变成一张表。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-52 `wire-ts` 发出 Effect 4 的 `Schema`（形状 1 判定）

客户端升到 Effect 4（client D29），生成器随之改写它发出的表达式；读的 JSON Schema 子集、依赖排序、递归、命名与 brand 的规则都不变，变的只是每个关键字落成哪一种 Effect 4 写法：

| JSON Schema | Effect 4 表达式 |
|---|---|
| `oneOf`／`anyOf`（两项且一项是 `null` 除外） | `Schema.Union([a, b, …])` |
| `enum`／`const`，一个值 | `Schema.Literal("a")` |
| `enum`，多个值 | `Schema.Literals(["a", "b"])` |
| `prefixItems` | `Schema.Tuple([a, b])` |
| `additionalProperties`（有值） | `Schema.Record(Schema.String, v)` |
| `string` 带 `pattern` | `Schema.String.check(Schema.isPattern(new RegExp(p, "u")))` |
| 非裸原语的具名定义 | `….annotate({ identifier: "Name" })` |
| 递归定义的显式类型 | `Schema.Codec<Name, NameEncoded>`，`Schema.suspend` 同注 |

`Schema.optional`、`Schema.NullOr`、`Schema.Array`、`Schema.Struct`、`Schema.brand` 与五个原语的拼法 4.0 未改，照旧发出。

D21 **生成器只发 Effect 4 的写法，不留 3.x 的分支。** 理由：`RefRain/package.json` 只钉一个 `effect` 版本，生成物只有一个读者；发两种写法就是让一个永远不走的分支随门一起维护。被击败的备选：①给 `wire-ts` 加一个版本参数——一个只有一种取值的参数；②生成器只发出值、类型留给手写——那是线的第二个家（本节开头的「手写第二份线」）。重开参数：`effect` 再升一个大版本。

**本节属门禁机具，与产品代码分开提交。**
-/

/-! ### 8-53 nightlies 的保留：一份滚动窗口，稳定版取代它已包含的快照（裁决）

D42 **nightly 保留最新一份，加上稳定版尚未包含的那一份。** `.github/workflows/nightly-release.yml` 的 publish job 在公开之后重读 `releases?per_page=100`，只认已公开、tag 以 `nightly-` 开头、`target_commitish` 是 40 位十六进制的条目，按 `published_at` 倒序：第三份及以后删除，第二份再问一次祖先关系——以它自己的提交为 base、以最新已公开 curated release 的提交为 head 调 `compare`，返回 `ahead` 或 `identical` 时删除。最新一份永不删。

**为什么**：nightly 是滚动窗口而不是归档（`docs/getting-started.md` 的 nightly 一段写明只保留最新两份）。稳定版包含某份快照的提交时，那份快照的代码就在稳定版里，而且是 curated 通道支持的那一份；留着它，下载页上就有一份比 curated 通道更旧的代码。判据只能是祖先关系：tag 的发布时刻不说明它包含哪些提交，重切一个 tag 或从较旧的提交切版时，按时间删除会删掉唯一带着更新代码的快照。curated release 的 `target_commitish` 写的是分支名 `main`，所以提交要从 tag ref 读，annotated tag 再剥一层——本仓的 `v0.0.15-Alpha-261102` 就是 annotated tag。

**最新一份为什么留**：`install.sh` 在选定通道为空时以「no published release is available」拒装，而 prepare 的「候选必须延伸当前 nightly」守卫要最新已公开 SHA 作 base；删空会让 nightly 通道失败到下一次发布，并把那道守卫关掉一轮。

**失败方向**：curated tag 解析不出来、`compare` 调用失败、还没有 curated release，都保留。清理失败让这次运行红，但不带走任何一份 nightly。

**已有的代价**：最新那份的说明在删除之前生成，「Previous nightly」的标签链接可能指向刚被删的一份。这不是新的一类缺陷：保留两份时，第三份发布就会删掉第一份，第二份的说明从那以后也指着一份已经不存在的 nightly；这次只是让它提前一轮，而比较链接按提交，一直有效。

**被否**：①在 `.github/workflows/release.yml` 的 publish 里删——nightly 保留从此有两个权威，而且是在不可逆的公开动作之后加一个删除步骤，失败会把一次已公开的发布变成红色运行；要即时生效，就把这段判据抽成 `workflow_call` 的 job，由 nightly 发布与 `release: published` 共同调用，而不是抄一份。②按发布时间删——见上。③把被包含的两份都删——通道会空到下一次发布。④判每一份是否被任一 curated release 包含——只被更旧的 release 包含的快照会留着；这是保守方向，留着不损坏任何承诺，删错则删掉唯一带着更新代码的那份。

**验证**：`.github/workflows/test-nightly-release.sh` 用 mock 的 GitHub 响应驱动这一步，覆盖三份、被包含、`identical`、annotated tag、快照领先稳定版、`diverged`、没有 curated release、tag ref 缺失、`compare` 失败、以及上限与被包含同时命中的十种情形。

**重开参数**：curated release 的频率高到「最多滞后一次 nightly 发布」不可接受，或 nightly 通道需要保留可回退的上一份——那时改的是保留几份，不是这条判据。
-/

/-! D65 `cd Calyx && zig build` 的安装树 `Calyx/zig-out/` 不属于源码验证图的输入。
`Calyx/build.zig` 同时安装可执行文件和归档到该根，源码捕获与 Git 基线都按这个仓库相对目录排除其内容。
这个根的普通目录是构建产物，文件或别名仍经过源码捕获校验。其他位置的 `zig-out` 仍是源码候选，直接运行的扫描门沿用其遍历规则。
用通用目录名排除会遗漏同名源码，把安装产物加进快照则使源码门对开发者刚构建出的可执行文件报结果。
-/

/-! ### 8-55 内容寻址验证图：源码门的生产切片

**验证结果只绑定实际读取的完整输入闭包（D47）。** `Tools/xtask/src/ci.rs` 与其分部持有验证节点、输入散列、依赖闭包、结果存储与并行执行；`ci/view.rs`
在每用户私有临时目录持有本轮输入副本，`ci/baseline.rs` 只比较固定 Git tree 的对象与该副本；形式模型住
`Tools/xtask/spec/Ci.lean`。`ci.yml` 的 `gates-sources` 调用 `cargo xtask ci run`，不再把一组互相独立的
步骤写成固定的串行列表。默认、branch 与 CI 使用同一图；`gates-sources changed` 保留以
`--files-from` 或显式路径调用 gates roster 的公开兼容入口，不复用内容结果。GitHub 与本地分支的历史检查均在图外
每次运行（§8-35），与源码图的内容结果分别取结论。

**接口**：`cargo xtask ci <plan|run> [--full | --base <rev>] [--scope-base <rev>] [--store <dir>]`。
缺省选择完整图；`--base` 明确选择 affected 图并为文件门提供同一基线，`--scope-base` 只限定文件门，不改变节点选择。
Unix 上固定基线比较也包括普通文件的 owner 执行位，副本保留该位；无法表示 Unix 执行位的平台只比较内容，不把特殊 Git 模式视为普通文件。
两种 base 互斥；`--full` 与 `--base` 互斥，与 `--scope-base` 可同时使用。固定基线与 owned manifest 只比较一次，结果同时供选择与文件作用域使用。无法解析的基线报告原修订与恢复办法，保留原比较和选择，不替换成空差异。
所有基线 Git 读取使用 `--no-replace-objects`，不允许可变 `refs/replace` 在固定对象号下替换 tree 或 blob 字节。
图覆盖门表中的源码门并加入外部节点，生产切片测试核对门表。只有 `length`／`comments`／`unsafe` 接收文件作用域，其他门保持整树结论。
`translation-skill` 用 Bun 运行翻译技能的测试。翻译检查器、测试文件和固定 Bun 版本的 `RefRain/package.json` 都进入该节点的输入。
命令行路径继续经 `source::Scope::new` 校验；捕获清单的仓库相对 UTF-8 路径直接成为有序作用域，保留 Unix 名称中的合法冒号与反斜杠。执行和内容键共享同一范围，不重新打开清单或读取 live diff。
`source::Scope::paths()` 只读地暴露规范化有序清单，供键和实际调用共享；`PreparedAction` 持有该已验证值。
没有基线时 `None` 保留全树迁移盘点，显式空名单是 `Some(empty)` 且严格判空；非空名单只判那些触改文件。
CI 使用 `--full --scope-base <event-base>`，始终选择完整图，不用 affected 模式绕过旧债。`--store <dir>` 明确选择
本地结果目录；GitHub 适配器由 `SPRAWLING_CI_CACHE_ADAPTER` 指向 `.github/ci-cache/cache.ts`。
`just verify-sources` 按位置完整转发参数；`--full` 与 `--base` 互斥，重复选项明确拒绝。
相对 store 与适配器路径以原检出为基准；store 与执行日志必须位于扫描面之外，解析现存父目录的别名后仍落在源码内时拒绝。
显式外部 `--store` 不能跳过 `target/ci/logs` 的同一边界检查；日志写入解析后的路径。
Windows 的脚本 shell 从实际 Git 安装的 exec-path 定位，不假定安装盘符；不可用时给出修复诊断。
GitHub 通过同目录 `runs.using: node24` 的本地 action 启动原有 `just verify-sources`，让 runner 的缓存运行时环境
直接传给子进程。只有 SDK 的 frozen 安装步骤允许失败；验证器启动失败、拒绝与异常退出必须令 action 失败。
发行标签（`v*`）的 push 不论新建还是重打，文件门基线都是检出提交的第一个物理父提交；重打标签的 `before` 指名的已退役标签对象不被任何 ref 触达，新 clone 无法解析，故标签事件一律不读 `before`。其他事件的无效基线仍拒绝。
SDK、适配器与缓存目录留在原检出，安装产物不进入输入副本；Linux core 另运行 xtask clippy、ci 域测试与同一生产图。
所有键使用工作区唯一的 BLAKE3，内容记录包含路径、字节摘要、可观察的执行位、节点定义、平台、实际验证器字节身份与依赖键。
capture 每文件只读取一次，同一 buffer 写入独立普通文件并计算身份；检查读取副本而不是之后可能改变的原树。
副本保留全部源码扫描面，包括顶层 workspace member；链接或特殊项无法忠实表示时明确拒绝。副本不复制
`.git`、依赖或构建目录，原入口仍先通过 `root::judged`；需要 HEAD 的工作流自测使用一次捕获的显式值。
该自测在已有 API 与 jq 替身旁固定 Git describe/count 的夹具答案，不从副本外读取标签或历史。
清理失败明确报告，不能把运行后丢弃副本当成检查成功的一部分默默忽略。可复用纯门独占其只读输入视图；
每个不可复用动作从该捕获视图取得独立的可写副本，外部命令与 Cargo 不能改写纯门读取的目录。

D68 **格式检查的私有副本有独立 Git 根。** 执行 `fmt-check` 前只在其动作副本内初始化无模板的空 Git 目录，
清除 Git 报出的仓库定位环境变量，不复制原检出的元数据。Bun 依然读取副本自己的忽略规则；临时目录位于一个
外层 Git 检出的忽略路径时，外层规则不能让副本的文件免于检查。初始化失败使动作判为无法执行。被否：直接
传文件名或 `.` 给 Bun，格式器仍会读到同一外层规则；在原工作树执行格式器则离开了捕获的输入。真实
`fmt-check` 夹具在外层忽略目录中拒绝坏格式、接受修正，又保留副本自身的忽略文件。

**复用边界**：只读 `green` 且键完全相等的结果；`refused`、`broken`、损坏记录、缺失文件与不可达存储
都回到真实执行。缓存写失败不改变已经得到的绿色结论，缓存读失败也不会把未执行读成绿色。非 hermetic
节点必须声明 `never`，包括依赖外部进程或尚未固定 Cargo 配置的门；只有显式声明的纯源码门可复用，新增门默认
不可复用。未闭包门的源码声明保守取全树，因此顶层 workspace member 和两种 Cargo config 文件名的变化都进入选择。
当前六个纯门是 header、lexicon、motion、wording、wire-ts、release；Linux 从
`/proc/self/exe` 读取实际运行映像作为身份，其他平台无法由现有接口固定该身份，全部真实执行而不读写结果缓存。
Linux 映像探测失败也记录原因并降为不可复用；可选缓存能力不能阻止真实验证。
图拒绝重名节点、未知依赖与环；独立失败不遮住其他可执行节点，后继在前置非绿时不得执行，阻塞逐级传播且不依赖声明顺序。
缓存的动作与键子路径逐段拒绝文件系统别名，日志使用独占的新文件；缓存失败改为执行并报告结构化修复诊断，命令用法错误、无法执行及日志失败以结构化诊断返回。

**验收**：`lake build Tools.xtask.spec.Ci` 证明复用、闭包与完整性的性质；Rust 测试覆盖相同输入、不同
内容、不同路径、删除输入、损坏缓存、失败重跑、受影响及前置闭包、并发执行和原子发布。Linux 的映像替换自测以有界重试（每次 20 ms，至多 50 次）跨过并发 `fork` 下 exec 刚写入的文件时的 `ETXTBSY`，不把内核的瞬时拒绝当成失败。生产验收是
`cargo xtask ci run --full --scope-base <base>` 在本变更的完整图上全绿，并在两个不同输入树上展示正确的 miss／hit 与节点选择。
-/

/-! ## 9 工作流程

`cargo xtask <gate>` → 定位仓库根（`root::judged`，见 D3）→ 读数据面（`architecture.toml`／ARCHITECTURE.md／`lexicon.toml`／`budgets.toml`）→ 纯函数判定 → 渲染违规 → 退出码。`gates` 每道门各占一条 `thread::scope` 线程并行判定，按门序汇合结果后统一渲染（§8-31）；汇合取哪个退出码，见 `spec/Report.lean`。

D3 **判的是哪棵树。** 仓库根取「当前目录往上第一个含 `Cargo.lock` 的目录」（`root::checkout_of`），与编进二进制的根（从 `CARGO_MANIFEST_DIR` 往上按同一条规则找到的目录）规范化后比较；cargo 把锁文件写在工作区根，所以这条规则与 xtask 住在哪一层无关，测试要本检出的根时也经 `checkout_of`，不按层数往上数父目录；两者不是同一目录时以 `StaleBuild` 拒判，恢复是 `cargo clean -p xtask` 后重跑；当前目录往上没有检出时以 `NoCheckout` 拒判。理由：cargo 对工作区成员的指纹只比源文件的相对路径与 mtime，不比 `CARGO_MANIFEST_DIR`；一个 target 目录从另一份检出复制过来后，`cargo xtask` 报 `Fresh`，跑的是那份检出编出的 xtask，而编译期的根把它钉在那份检出上，缺 MPL 头的文件因此可以报 `ok`。被击败的备选有三个：只在运行时取根（二进制的门逻辑本身也是另一份检出的，拿旧门判新树同样静默通过）；只认编译期的根（就是上面那次静默通过）；调 `git rev-parse --show-toplevel`（往上找一个文件是微秒级，起一个 git 进程在 Windows 上是十毫秒级，而规则与 cargo 找工作区的方式相同）。
-/

/-! ## 10 实现逻辑

1. **walk**：手写递归（不引 walkdir），跳过 `walk::SKIP_DIRS` 的五个构建目录名（`target`、`node_modules`、`.lake`、`.zig-cache`、`web-dist`），也不进根以下自带 `.git` 条目的目录（另一份检出）；名为 `.git` 的条目按结构跳过，不在表里。输出按路径字符串排序——报告顺序确定，diff 可比。路径统一正斜杠（Windows 反斜杠归一），因为模块表以正斜杠书写。理由见 §8「扫描面」一节。**隔离区**：仓库根 `local/`（gitignore，恒不入库）存一台机器自己的工作记录；从仓库根扫描的四门（header／lexicon／secret／color）排除它——门只对入库对象作证。modmap 扫除本门所在包之外每个包的目录，depmap 扫产品包的目录（§8-39），包目录里嵌套的 `local/` 仍被封闭清单咬住。
2. **modmap**：读 `architecture.toml` 的 `module` 条目；只判 `name` 含 `::`、`file` 落在某个受判包的目录（§8-39 的全部包减去本门所在的包，D9）之下且以 `.rs` 或 `.zig` 结尾的条目，磁盘一侧遍历同一组目录里 `src/` 下的 `.rs` 与任何位置的 `.zig`（§8-48），嵌套包的文件只判一次，状态取 `planned`／`building`／`built`／`frozen` 之一。双向对账：表有文件无（状态不是 `planned` 才要求在盘）；盘有表无（lib.rs、索引文件与测试模块豁免，D40）；盘有而状态仍是 `planned` →「状态未翻转」。同一文件两个条目即红。索引文件的依据：文件名去 `.rs` 后与同目录某子目录同名，且该子目录内有表内文件。
3. **depmap**：`architecture.toml` 的 `[topology.crates]` 是 crate 边的机器权威；包与它的依赖取自 `members`（§8-39），表里的键是包的 lib 名，一条依赖边以被依赖包的 lib 名比对，工具包不进产品图；只查 normal 与 build 依赖（dev 依赖留给测试自由）。实际边是允许边的子集，允许边可以尚未使用。`[topology.directions]` 判一个 crate 之内的模块方向（§8-33）。
4. **guard**：`wall` 把叶子的 `[lints]` 与根 `[workspace.lints]` 逐键比对，再判其余成员都继承根表（`spec/Guard/Wall.lean`）；`version` 判工作区自己的包在 `[workspace.dependencies]` 里各钉 `=` 加 `[workspace.package] version`，且没有成员绕过那张表按路径点名一个工作区包（§8-49）；只读工作树，不调 git。
5. **vocabulary（挂在 lexicon 门下）**：**退役词必须指向被定义过的词**——`lexicon.toml` 说哪种说法作废，`docs/glossary.md` 说该用哪个词；二者不对账时，一条退役词可以指向一个词汇表从未定义的名字，照门的建议改词的人会落到一个没有释义的词上。依据宽一格：replacement 命中任一词汇表**粗体词**或含 `.md`（指向一份文件也是一种定义）。文档里的门数不在这里对账：`docnum` 的 `gate_count` 从 `gates::COUNT` 重算它，一个数只有一个重算者。重算只到受管标记为止：标记之外用数字或数词写出的门数，没有任何一道门读它，所以文档只在 `gate_count` 标记里写门数，别处写「全部门」，评审守这一条。
6. **release**：公开树**由过滤生成**而不由手工挑选，分类是一条**封闭的前缀规则**（`is_scaffolding`）；未被规则点名的一律归产品面——**失败方向是故意的**：未分类的文件出现在产物里会被人看见，反过来则无声消失。其中三条的依据值得写下来：①公开树上零脚手架路径；②产品文档不得链向或在正文里点名脚手架（无链的「去看 SPEC」最好写也最难发现，故扫全文而不只扫链接）；③**任何发布文件不得携家目录路径**（`machine_path`）。第三条的口径是**隐私而非整洁**：`/tmp`、`/etc`、`C:/windows` 是关于一类机器的事实，而且「绝对路径被拒」那三条测试必须写出一个绝对路径，故规则收窄到家目录形状（`:\users\`／`:/users/`／`/home/`／`/root/` 等七种，大小写不计）。扫描面是**全部可读成文本的发布文件**，不只 `.md`：源码与清单里的硬编码家目录更坏而不是更好。报告只截二十字符，因为把整行引进 CI 日志就是把它再公开一次；文件自豁免（同 secret／color 两门：写不出不包含待检形状的检测器）。本规格的入口也在 `DETECTORS` 里，理由与 `AGENTS.md` 在那里相同：一份写下这条规矩的文档必须说得出它禁的是什么。

   **第五条断言：发决定，不发场合。** 一份产品文档说的是决定，不是决定发生的场合。这一条与第三条同性质而更宽一类——家目录有形状，而「这台机器验不了什么」写成散文时没有形状。能查的部分收成两张封闭的字面表：

   - `WORKING_SHAPES`：`本机`（意思是**我的**那台机器；本地那台在这座城里叫 `回环` 或 `这台机器`，两者说的都是「正在跑的那台」而不是作者的那台）、`前端会话`。
   - `ADDRESSEE_SHAPES`：`待人裁`、`立场归人`、`这一步我不做`——把一句话变成一个读者不在场的对话回合，且决定一落地它就过期，那比从没写过更坏。
   - 另加一条带数字规则的形状：`会话` 接**一位**数字。第二位数字即不算，因为 `会话` 也是产品自己的词，而量它的探针会数它（`4 会话 29 ms`）。一个计数很少停在一位数，界就划在数字结束的地方。
   - 再加一条带锚词规则的形状：`roadmap`（大小写不计，前面不接字母或数字）后接空格，再接 `§` 或一到三个大写字母加一位数字。**计划标号是指向一份树里没有的文档的索引**，与编号的会话同类：它告诉读者有一份计划存在，离开那份计划这一句就读不懂。规则锚在这个词上，因为标号自己没有形状：`M2` 是一份 SPEC 自己定义的开城里程碑，`TF1` 是另一份定义的落盘次序，`W3` 是 APCA 的一个版本；前面写着 `roadmap` 的标号才属于一份计划而不属于这棵树。城自己的 `Roadmap.md` 后面接的是 `.` 而不是空格，不进这条规则。被否：把 `W` 加数字的波次标号也收进来——它会把 `APCA-W3` 这类名字一起拒掉，而一个名字列表又是一张会悄悄变长的豁免表。

   **`裁`／`判` 本身不是病**：`判定`／`判断` 是这个项目的常用词，一条拒词里的「请人裁」说的是**系统升级给人**这一产品行为，权威阶梯点名那个人是刻意的。只有文档用自己的声音指定收信人才是缺陷。

   **中文不写词界，所以一张字面表要配一张「吞掉形状的词」表**：`版本机制` 是这套词汇里唯一的一个。两个词的封闭名单查得动，一个分词器查不动。

   **这一条抓不住的部分写在明处**：不带 `roadmap` 这个词的计划标号（波次 `W7`、写成中文的「路线图 §4-9」、另一份设计稿的节号）同样没有形状；写成普通散文的工作语境没有形状——「只验得了三分之一」、一句对话的逐字引用、一个账号的额度状态，门读到的都是句子。那一半由评审持，`xtask secret` 的模块头为同一理由写着同一句话。`AGENTS.md` 进 `DETECTORS` 表：一份教这条规矩的文档必须说得出它禁的是什么，而它那两行**描述形状而不拼出形状**，并在同一句里说明为什么。
7. **length**：文件面限制一次阅读的模块规模，函数面限制一条控制流。文件面使用 `source::length_files_in`：每个工作区包目录下的 `.rs`，以及 `RefRain/` 下的 `.ts`、`.tsx`；嵌套包去重，构建目录仍由 `walk` 排除。`text.lines().count()` 大于 500 即红，位置是文件路径，替代是按职责拆分，不是把同一段控制流搬一个家。
   **参数面**：一条参数表长过预算就是一个 data clump——总是一起走的那几个值，是一个还没被命名的值。本仓库已经写下过这个修法：`Reporter` 的 doc 说「四个值总是一起走、从不被单独选择，所以它们作为一个走」。预算比 Clean Code 的 3 宽一格，因为三字段值的构造函数正当地需要三个，门不该跟它们吵。接收者不算：`&self` 是这个函数之所以是方法的原因，不是谁决定要穿过去的值。豁免表是一张名字数组（`文件路径::函数名`），**表上没有的名字直接拒绝**，划掉一个名字的办法是给那几个值起个名字，不是把预算调大。一条断言核对表上每个名字仍然存在且仍然超标，所以一个已经修好的豁免不会留在那里等下一个人花掉。
   **扫描面**：每个包（§8-39）的 `src/` 与每个包目录下的 `.zig`（§8-48、D15）；`tests/` 与 `benches/` 不在内，因为测试代码本就允许放松约束（AGENTS.md）。**两类不量**：① 带 `#[cfg(test)]` 的项（它标的是**一个项**而不是文件剩下的部分）；② 模块表形状列为 `data` 的文件（ARCHITECTURE §9 形状 6：数据而无分支）。**两类豁免都取自已有权威**（属性、模块表），而不是新建一张名单——一张名单就是一个可以悄悄变长的豁免口。形状列由 `modmap::shapes` 交出，与 modmap 共用同一个解析器。

   D39 **Rust／TypeScript／TSX 源文件至多 500 行（人的定规）。** 未来的代码以模块边界清楚、一次能读完为目标； sprawling `read` 单页 512 行使 500 行留下少量余量，但这只是附带收益，不是拆分必须依赖工具分页的理由。旧文件阈值曾逼出无缺陷收益的拆分，所以这次不把历史阈值当成证据：新决定接受一段渐进迁移，全量门先列出全部旧违规，触及旧文件时才强制清完，不设旧文件豁免。被否：①只在 `ub-mode` 提醒——提醒不能阻止新的大文件继续出现；②把阈值写成 512——500 是本工作流选择的模块预算，不冒充工具上限。重开参数：拆分反而造成可复现的正确性或可维护性退化，且更小的职责边界无法消除它。

   **comments**：文件面在 Rust／TypeScript／TSX 的既有扫描面上增加全仓 `.zig`、`.py`、`.js`、`.mjs` 与 `.css`；`walk` 排除构建输出与隔离区，`source` 排除上一版城市夹具，后者是字节断言而不是本树源码。精确的 MPL 文件头在扫描前整段剥除：斜线四行头、Python `#` 四行头、CSS 的 `/* ... */` 头。除此之外，含语言所支持的注释 token 的物理行都使文件被拒；同一行同时有代码与注释仍拒绝，文档注释、安全说明、shebang 与工具指令没有例外。各语言分别识别字符串与注释：Rust raw string 与嵌套块注释、JavaScript template／regex、Zig `\\` 多行字符串、Python 单／三引号字符串、CSS 块注释与字符串。Python 的 f-string 再分二层：字符串部分是数据，替换表达式按其代码词法扫描（其中的注释计入评论行），替换表达式顶层冒号后进入格式说明符，格式说明符也是数据且可嵌套替换字段；raw 前缀下反斜杠是普通字符，其后 `{` 仍开替换字段，非 raw 前缀的 `\N{...}` 仍是一个转义。TSX 内的 JS 表达式用 TypeScript 词法扫描。Python 再以官方 `ast` 识别 Module／ClassDef／FunctionDef／AsyncFunctionDef 的首个字符串表达式，其 `lineno..=end_lineno` 全计为文档注释；赋值、参数与 return 字符串仍是数据。判定只问注释行数是否为零。

   **unsafe**：扫描全仓 `.rs`，解析为 `proc_macro2::TokenStream` 并递归进入 Group；Ident 恰为 `unsafe` 即违规，位置取 token 的起点行。字符串与注释不进入 token 流，`unsafe_code` 是另一个 Ident，宏定义与宏调用参数中的真实 `unsafe` 仍在 token 树内。解析失败是 `Doc` 错误而不是静默通过。每个文件报告首行与 token 数；修复只能是安全接口或边界重设计，不能移动或抑制。

   D43 **新增与触及文件的非 MPL 注释零容忍，存量按文件迁移。** 注释会把代码的命名、形状或类型缺陷复制成第二份会陈旧的叙述；非法状态应在类型中不可表示，其余约束由具体的 lint、测试或门禁执行，不搬进另一段 prose。精确 MPL 头是唯一豁免，因为它承载法律通告而不是代码说明。任何新增或修改的源文件不得带入或保留其他注释；未触及文件的旧债只在全量盘点中报告。被否：①保留正数比例——任何正数额度都准许新注释继续进入；②给文档、安全说明或工具指令单列例外——同一说明换一种注释引导符就能绕过禁令；③立即机械删除全仓旧注释——文档可进入生成产物，部分指令可承载语义，未迁移契约就删除会改变行为；④把上一版城市里的 JS／CSS 当本树源码——那会改动兼容性测试所断言的历史字节。重开参数：法律或工具实现要求一种无法放在 MPL 头、属性、配置或独立数据文件中的注释语法。

   D44 **文件门支持显式的变更文件作用域。** `length comments unsafe --files <path>...` 只判这些仓库相对路径；空清单判空，绝不回退全树，绝对路径、盘符与 `..` 以 `invalid-file-scope` 拒绝。只有这三道文件级门接受该参数，其他门入选时以 `unsupported-file-scope` 拒绝，因为局部读取不能冒充它们的整树结论。全量运行保留迁移盘点；日常与 `check-branch`／CI 判变更文件，触及旧违规就必须清完。被否：①记录旧文件豁免表——第二份债务名册会漂移，而路径范围来自本次变更本身；②无路径时自动全扫——一次没有源码变更的提交会重新背上全部旧债；③只按增量行判断——在旧文件任何位置改动都必须清理整份文件，不能靠把新违规放在未变行里逃逸；④unsafe 继续只凭 crate lint 例外管理——例外没有终态，而文件门要求每次触及都减少旧债。重开参数：其他门形成同等的局部判定契约，逐门增加，不共用一个假称全树的参数。

D45 **产品根路径表是搬迁与残留门的唯一权威；旧路径在标记 retired 之前不判红。** `architecture.toml` 的 `[[product_root]]` 列出 `Sprawling`／`Tools`／`Calyx`／`RefRain`／`Mei` 五个根（路径大小写锁定），`layout` 区分今日已有与计划根，`transition` 记录改名前仍持有的目录（今日 `RefRain`←`client`）；`[[legacy_path]]` 记录 `crates`／`client`，`status = "live"` 时本门只校验表形与当前根的错误大小写同级目录，不因未搬迁布局变红；`status = "retired"` 后拒绝根目录残留与活动配置中的路径记号（`crates/` 形），隔离区 `local/`（遍历跳过）与 `CHANGELOG.md` 文件名范围除外，表内定义该路径的行除外；无逐行豁免；引号标签不算路径。`product_roots::path_of` 供后续搬迁与包叶名拼接成目录，禁止第二张路径对照表。被否：①在 CI／Nix／Lean 各自硬编码根——加产品要改多处；②迁完才加残留门——迁后无法证明「零残留」曾被机器拒绝过。重开参数：第二个过渡别名，或活动配置的文件类需要扩大。
8. **报告**：三段式渲染，与产品的 Gate 拒绝同构——施工者被拒时拿到的也是「规则｜违反点｜替代」，不是一句 fail。

### 两个设计

**模块图 A（选中）：结构化清单 `architecture.toml`**——modmap 读它的字段（`name`、`file`、`status`、`owns`、形状）。杠杆：一个结构化文件没有「位置」要人维护，读者可以按名字问一个模块，而不是在一张七百行的表里扫。
**模块图 B（落选）：modmap 直接解析 ARCHITECTURE.md 里的竖线表。** 单一权威、改表即改门，但每一行的位置与每个标题下的行数都由人维护，行数会在行都对的时候陈旧，而这份表占掉了架构文档的大半篇幅。重开参数：若模块图的读者变成人而不再是门（例如门被撤掉），表格回到文档里更近。
依赖图、模块方向与缝清单在 `architecture.toml` 的 `[topology]`，由 `architecture` 读取（D69）。
（lexicon 同样用 TOML：退役词是数据不是结构，必须有仓库内数据面。）

**体积读数不渲染成徽章（人的裁定）。** 预算与读数只住 `budgets.toml`，`cargo xtask budget` 打印每一行的读数、最好读数与预算。README 不引体积，于是没有第二个要与读数对齐的呈现，也就不需要一道陈旧判定。README 顶部的徽章（npm、DeepWiki、CodeRabbit）由外部服务出图，每次打开 README 都向这些服务各发一次请求；本包既不生成也不校验它们。

### 代价

零字节：本包不进任何 Run 的 prefix；施工者只在门红时读到三段式报告——边界反馈优于开头说教的施工侧实例。
-/

/-! ## 11 边界枚举

词汇表粗体词一个都解析不出（表结构变了→ `Doc` 错误而非静默通过）；表内同一文件两个条目；状态取值非法；围栏块缺失（→ `Doc` 错误，非零违规）；CRLF 行尾（比对前去掉 `\r`）；非 UTF-8 文件（lossy 读，不 panic）；**一份散文档不可能原样引用 `docnum` 的开标记**（引了它就成为一段受管区段，这是标记即语法的直接后果，故文档描述这个机制时写注释的内容而不写整句注释）。

一次 `gates` 运行里判不动的门可以排在任何位置、可以不止一道：`spec/Report.lean` 对任意前缀与后缀
证明结论仍是 `Broken`，且前后各门判出的违规一条不少。`cfg` 谓词的空 `all()` 恒成立、空 `any()`
恒不成立，`spec/Packaged.lean` 把两者按此判，门的读法与之一致。
-/

/-! ## 12 错误处理

门的结论有三种：判过而干净、判过而带违规、判不动。前两种是 `Ok(Vec<Violation>)`，第三种是
`Err(XtaskError)`；一次运行怎样把各门的结论合成一个退出码，见 D2（`spec/Report.lean`）。判定路径
不写盘（§7），所以任何一种失败之后树都与运行之前逐字节相同。

D1 **门自身的故障是一个类型，退出码 2。** `XtaskError`（thiserror）的变体各说一种判不动：`Io{path}`（读写失败）、`Doc{file,msg}`（数据面不可解析）、`Cmd{cmd,msg}`（git/cargo 调用失败）、`CrateSizeBundleMissing`（`crate-size-bundle-missing`）、`UnknownGate`（`unknown-gate`）、`GatePanicked`（`gate-panicked`）、`UnsupportedFileScope`（`unsupported-file-scope`）、`InvalidFileScope`（`invalid-file-scope`）、`StaleBuild`（`stale-build`）、`NoCheckout`（`no-checkout`）、`OutsideCheckout`（`member-outside-checkout`）、`UnknownRole`（`unknown-role`）、`UnknownPackage`（`unknown-package`）；除前三个外，每个的消息都带动作、主体、码与恢复。理由：门坏了必须显性，静默通过是门最坏的失效。被击败的备选：把数据面坏折算成一条违规（退出码 1），那会让「文档坏了」与「代码违规」同形，读者去修错的那一侧。
-/

/-! ## 13 依赖选型

serde 与 serde_json（cargo metadata 解析；工作区已钉）；toml（`lexicon.toml`、`architecture.toml`、`budgets.toml`；xtask 独用，不入产品面）；thiserror（工作区已钉）；kernel（secret 门复用 `kernel::secret::scan`，一个判定一个家）。blake3（内容身份复用工作区实现）与 tempfile（CI 的私有输入、独占输出与原子落位）；不引 walkdir/regex/clap：手写遍历十几行；判定用子串与前缀即可；子命令分发一个 match 足矣。

**comments 不新增 Rust 解析依赖。** `syn` 会丢掉普通注释，不能识别它们；这里需要的是词法扫描而不是语法树。一个共享扫描器按 Mode 携带 Rust、JavaScript、Python、Zig 或 CSS 的词法，也读 TSX 中的 JS 表达式。模板插值使用有界输入驱动的显式状态栈，不按模板嵌套递归。Python docstring 由该文件语法自己的 Python `ast` 标准库识别，不引入 Rust Python parser，也不把 docstring 的位置规则复制到手写扫描器。解释器由 `uv python find` 选择，与 doctor 的检测和安装入口一致；解析或启动失败以带路径和修复命令的结构化诊断拒绝。正反夹具覆盖注释标记出现在各类字符串、字符、生命期、raw string、regex、模板文本与插值里的情况，以及文档字符串与数据字符串的区别。

**syn 与 proc-macro2**（`syn` 开 `full`，`proc-macro2` 开 `span-locations`）：**量一个 Rust 函数从哪行到哪行是一个解析问题，不是一个数括号问题**。按行数括号的量法有三处必然的计数错误，每一处都产出一张错的违规名单：`#[cfg(test)]` 被当成文件截断点，其后的生产函数全部隐形；`'{'` 这样的字符字面量被当成开括号；跨行字符串同理。一道量错的门比没有门更坏：它会把人送去拆一个不需要拆的函数。被击败的备选是手写一个状态扫描器（行注释、可嵌套块注释、转义与跨行字符串、raw string 的 `#` 计数、以及 `'a` 生命期与 `'x'` 字符的区分）——八十行代码养第四个计数错误的地方。`syn` 是编译器旁的那个解析器，且已因每一个 derive 宏而在 `Cargo.lock` 里。维护成本：仅工作区工具链，恒不入产品二进制（同 flate2／zip）。

D28 **发行 ZIP 使用 Deflate level 9，级别只在 `package::write_archive` 的 options 链上设置。** 复用 §13 的 zip／flate2 后端，保留 `CompressionMethod::Deflated`、固定 `DateTime`、`unix_permissions`、目录前缀与成员顺序，接口与失败传播不变。对同一份 v0.0.9 Windows 发行输入（18 个成员，明文 31,097,274 字节），在 i5-1340P、16 GB 内存的 Windows 机器上用 zip 8.6.0／flate2（miniz_oxide）交错运行各两次，level 6 与 level 9 的归档分别为 14,584,335 与 14,529,867 字节，压缩中位耗时分别为 8.94 s 与 16.58 s；两档各自重复输出一致，解压中位均约 0.23 s。采用 level 9 以增加一次发行压缩的耗时换取 54,468 字节（0.37%）下载节省；这些读数不代表其他输入或 release runner 的耗时。

**被否的替代方案是 7z LZMA2。** 其体积收益不能抵消 cargo-binstall 不支持 7z、PowerShell `Expand-Archive` 只解 ZIP、SignPath artifact configuration 未列 7z，以及三平台新增解码器与 provenance 的维护成本。**重开条件须同时满足**：cargo-binstall 官方支持 7z 容器；SignPath artifact configuration 明确支持 7z 或能签名其内部 PE；三平台默认解码能力有据可查；用当时的发行产物复测，收益仍显著。

**zip**（`default-features = false, features = ["deflate-flate2"]`，净增两个包）：复用 xtask 已有的 flate2 做压缩后端。被击败的备选是在 justfile 与 CI 里按平台分支调 `Compress-Archive`／`zip`／`tar`：git-bash 携的是 GNU tar，不产 zip，三个平台因此需三段 shell，且一台开发机与 CI 的产物不同源——那正是这里要关掉的那类差异。维护成本：仅工作区工具链，恒不入产品二进制。

分部只用 Lean 工具链自带的库，不 import 任何别的规格：xtask 不在 `architecture.toml` 的 `[topology.crates]`
表中，`spec` 门因此只准它 import 工具链与自己的分部。
-/

/-! ## 14 硬编码声明

函数行数与参数预算都**不**硬编码在门里，它们是 `Tools/xtask/budgets.toml` 的行（`[function_length]` 与 `[argument_count]`，后者带子表 `[argument_count.predating]`）——那份登记表持着设计所声明的每一项函数面预算。文件面的 500 行只住 `length::FILE_LINE_LIMIT`；注释规则没有数值预算，`comments` 直接拒绝非零注释行，`spec/Comments.lean` 证明同一零条件。改这些值或条件是门机械的改动，与被判源码分开提交。

MPL 头四行（通告三行加版权一行）的文字只写在 `header::NOTICE`，不带注释引导符；`header::notice(Leader)` 按 Rust 与 Zig 的 `//` 或 Lean 的 `--` 拼出整行，`header` 门与 `spec` 骨架都从这里取；判据是「整份文件只出现一次」而不是「前四行相等」——只比前四行时，一个由两份文件拼起来的模块可以带着第二份头与半段属于别处的 rustdoc 过关；门机械的路径清单（`Tools/xtask/`、`.github/`、`deny.toml`、`Cargo.toml`、`rust-toolchain.toml`、`clippy.toml`、`justfile`）；`boundary` 的 `FUZZ`（`Tools/fuzz/` 自成一个工作区，不是任何包的成员或依赖，`members` 看不见它，故以一个具名常量写明它整个是测试代码）；两份数据文件的仓库相对路径 `budget::REGISTER` 与 `lexicon::PATH`，拼路径与报错都用这两个常量；模块状态四值。各随其权威变更而改。

`docnum` 的两个标记文本（两句 HTML 注释，内容分别是 `xtask:begin <fact>` 与 `xtask:end`）硬编码在 `docnum.rs`，因为它们是文档与门之间的语法本身，没有第二个读者；改它们要把树上全部受管区段同集改掉。**事实清单不硬编码在任何文档里**：它是 `docnum::FACTS` 那张数组。带冒号的键（`dep_version:toml`、`budget_reading:frontend_artifact`）把参数写在文档里，故一个生成器服务一族事实，而不是一族事实各占一行。

分部里的字面值（`spec/Packaged.lean` 的 `unix`）只出现在说明规则不是空真的
例子里，不是规则的值；预算的值只住 `budgets.toml`。
-/

/-! ## 15 影响面

CI 与 justfile 调用面；`architecture.toml` 的模块表与拓扑表字段，即本包的解析契约。改这些格式就是改本包。Lean 规格的受限形状（`docs/ARCHITECTURE.md` §11 与本规格 §8-43）同是解析契约：一份迁到 Lean 的规格改写它的 `inductive` 或一行一臂的 `def` 的写法，就是改 `specalign` 或 `wiring` 读到的东西。
-/

/-! ## 16 测试与约束

单测：`length` 的文件面在 500 行通过、501 行拒绝；`comments` 对精确 MPL 头通过，对任意其他注释拒绝，覆盖行尾注释、空文件、JSX 注释表达式与 markup URL、嵌套块注释、raw string、生命期、template 插值、regex、Zig 多行字符串、Python 三引号、f-string 替换表达式、格式说明符与 raw 前缀、docstring 与 CSS 字符串。TSX 属性的表达式经过 TypeScript 词法，字符串中的花括号与注释状文本保持内容。`unsafe` 在字符串、注释与 `unsafe_code` lint 名上不报，在普通块、unsafe extern 与宏 token 树内必报；真实违规夹具触红，文件作用域只交出目标文件。文件作用域空清单无违规，非相对路径与不支持局部判定的门各自拒绝。`spec/Comments.lean` 对同一零条件证明空输入、合法输入与两种拒绝都可实现。`members` 读本仓（kernel 在 `Sprawling/kernel`，desktop 与它的叶子都是成员，xtask 是 Tool，仓库根不是一个包）；包目录落在检出之外以 `member-outside-checkout` 拒读；一棵包名、lib 名、目录三种拼法各不相同的夹具检出（`root::fixture::relocated`：`sprawling-k`，lib `k`，住 `tools/k`）上，depmap 按 lib 名判边、`spec` 把骨架写进 `tools/k`、specalign 读到 `tools/` 下的模块行、proof 读到 `tools/k` 的 harness、`root::judged` 从 `Tools/xtask` 找到检出根，五条各一个测试；`architecture.toml` 条目解析（正例／状态非法／同一文件两个条目）；索引文件判定；三种拼法的测试模块无条目不报、旁边的生产文件照报（D40）；lexicon 命中与 `lexicon-ok:` 豁免；`wording-ok:` 豁免跨过格式化器折出的行、块关掉之后不再豁免、同行的豁免仍生效；shim 表被折成多行时每个条目仍读成一行；depmap 的类型化拓扑、脱离 Markdown 的判定与违例；header 比对（CRLF）；隔离区前缀判定（`local/` 命中、`localx/` 不命中）；`guard::wall` 五例（叶子的表少一条 lint、放宽一条 lint、多一条 lint、一个别的成员写了自己的表、叶子不在成员里）加一条自清理断言（记下的差异消失即须划掉）；docnum 区段解析（整行形与行内形各保持自己的形状、陈旧区段的拒词带 `--write`、未知事实不写盘、三种坏标记各报一例）；`crate_table` 在 relocated 夹具上画出整张表（`sprawling-j` 的模块名写 `bin::`，于是读 `[family.bin]`；duty 里的竖线被转义；没有边的写 `nothing`），夹具缺 `[family.k]` 时以点名它的 `Doc` 拒读（§8-40）。不写「本仓自身通过」一类的单测：门在 `just check` 里对本仓跑一遍，同一断言再跑一遍只多花时间，不多判一件事。约束：直接执行门不接外部网络、不改受判树；`render` 使用临时浏览器资料与本机回环 HTTP／DevTools。CI 编排的临时副本与结果适配器另由 §8-55 约束（§7）；输出顺序确定。

**证明的性质**（`lake build Spec`，经 `just models`；不依赖 `sorry`、`admit`、`axiom`）：

| 分部 | 定理 | 它对着的 Rust 与守着一致的测试 |
|---|---|---|
| `spec/Report.lean` | `a_broken_gate_outranks_a_violation`、`a_broken_gate_drops_no_later_finding`、`green_means_every_gate_judged_and_found_nothing`、`the_outcome_ignores_gate_order`、`every_outcome_is_reachable` | `report::finish_all`、`RunOutcome::of`；`report::tests::a_broken_gate_outranks_a_violation` |
| `spec/Guard/Wall.lean` | `a_key_agrees_exactly_when_the_record_matches_the_difference` | `guard::wall::judge`；`guard::wall::tests` 的五例与自清理断言 |
| `spec/Packaged.lean` | `an_excluded_item_never_builds`、`the_reading_is_not_vacuous` | `packaged::excludes_production`；`packaged::tests` |

模型的证明是参照定义的证明，不是 Rust 实现的证明：两侧逐分支对应，对应由右列的单测守着，门的
`just check` 运行再对本仓判一次。
-/

/-! ## 17 文档关系

新增或删去一道门时，同一枚提交改 `gates::GATES` 与 docs/gates.md 的门表；没有门比较这两者（docs/gates.md 写明），由评审核对。门机械的路径清单变时，docs/gates.md 的清单同集更新。

文档里的数字不靠同步，靠受管区段：把数字圈进一对 `xtask:begin` ／ `xtask:end` 注释，`cargo xtask docnum --write` 负责它此后的每一次取值（§8-16）。

- `architecture.toml` 的 `[topology]`：depmap 的数据面；改格式即改本包（§15）。
- `docs/ARCHITECTURE.md` §11「Specifications in Lean」：Lean 规格的布局、`lakefile.toml` 的 glob（本规格是
  `Tools.xtask.Spec` 与 `Tools.xtask.spec.+` 两条）、门读的受限形状；§8-42、§8-43 是它的门一侧。
- `lakefile.toml` 的 `Spec` 库：本规格进 `just models` 的地方。
- `architecture.toml`：modmap、specalign、`crate_table` 的数据面；xtask 自己的文件不登记在那里（D9）。
- `Tools/xtask/budgets.toml`、`Tools/xtask/lexicon.toml`：各自一份数据面，
  本规格只说门怎样读它们。
- `docs/glossary.md`：退役词的 replacement 指向它的粗体词（§10 第 5 条）。
- `skills/sdd/SKILL.md`：`spec` 骨架的十七节（§8-41）与本规格的十七节。
- `Tools/adversary/Spec.lean`：检验器的规格，`spec` 门按位置认出它（§8-47、D13）。
- `Sprawling/desktop/Spec.lean` D14：叶子那张 lint 表为什么存在（§8-46、D14）。
-/

/-! wiring 的设置覆盖：从 person 配置及 building CONFIG.toml 的 Deserialize
声明枚举每个命名字段，含嵌套类型与带字段的枚举；每个字段在 owning SPEC 有一行
`settings-control Type.field RefRain/src/path` 或 `settings-reason Type.field 理由`。
记录字段名而不再声明 TOML 拼写；控制路径必须存在，理由不能空。新增可设字段没有
记录时 wiring 变红；无字段的枚举由其承载字段覆盖。该检查确认覆盖决策，控件行为
由客户端类型检查、interaction contracts 与 render 判断。
-/

/-! D32 归档派生 AUR

本节描述 Tools/xtask/src/channel/system.rs 的包管理器接口，不是形式证明。
channel::run 从 platform::PLATFORMS 读取平台，计算归档 SHA256 后交给生成器。
Linux x86-64 归档生成 PKGBUILD 与 .SRCINFO，两者共享摘要、URL 与版本；没有该
平台时不生成 AUR，未知平台仍拒绝。URL 从 repository、已验证 tag 和归档名派生。
版本用 kernel::Release 的 npm_version，将连字符转换为下划线。
包名取 kernel::release::AUR_PACKAGE_NAME，安装目录取 aur_install_directory()，
二进制链接至 /usr/bin/sprawling，许可另到 share/licenses。
包不调用 sprawling install，不修改用户登录配置。
release.yml 在 Linux 的 Arch 容器以非 root 执行 makepkg，安装并运行 --version。
validate.py 只替换 aur/PKGBUILD 与 aur/.SRCINFO 的下载基址为回环 HTTP，
其他文件按字节保留；validate_test.py 用 ELF/Mach-O 非 UTF-8 字节验证同一入口。
发布仅限 tag push，AUR_SSH_KEY 缺失以 notice 跳过发布，生成与验证仍执行。
验收：channel 摘要与共享布局 fixture、makepkg --printsrcinfo 对拍与 --version。
-/

/-! ### 8-54 `upstream`：被监视的上游表一行一个项目、一个路径、一个水位（形状 1 判定）

`docs/third-party.md` §1 的表由 `.github/workflows/upstream_watch.py` 读取。项目取
`github.com/<owner>/<repo>`，路径列解开反引号后交给 commits API，水位列与返回的 head
做前缀比较。一格写两个路径会把无效路径送给 API，所以门在提交前判行形状。

`upstream::check(root: &Path) -> Result<Vec<Violation>, XtaskError>`（`Tools/xtask/src/upstream.rs`）
读同一份文档，判工作流真会动手的行：以 `| [` 开头且含 `github.com/` 链接的行。§3 的
crate/许可表以 `| [` 开头但没有 GitHub 链接，§4 的字体表不以 `| [` 开头，两者都不判；把 §1
的一行写成没有 GitHub 链接的六列表行时，形状本身让它仍然被判。判据四条：项目链接映射到
owner/repo；路径格去掉首尾空白后恰好是一对反引号包住的非空路径，反引号外无别的内容，路径内
无空格与逗号；水位是 12 到 40 位十六进制。违规位置是 `docs/third-party.md:<行号>`，修复语
分别是「一行一个路径」「链接成 github.com/<owner>/<repo>」「把读过的 commit 写回水位」。

**D33 判形状而不联网（形状 1 判定）。** 门只回答「工作流能否把这一行拆成一次监视」，不回答
「上游是否仍如这一行所述」，也不发网络请求：事实是否仍成立由人在同一个 change-set 里对着上游
复核，`docs/CONTRIBUTING.md` 已把这件事写成提交规则。被否：①只修那一行——下一个人照样写回两
格；②让工作流按逗号拆多路径——文档的约定是一行一路径，宽松解析会把「两个路径共用一份水位」
这种错误数据也吞下去；③在门里手写一张路径清单——同一份表有两个权威；④在门里联网核对
head——门的红会由 CDN 与限流决定，而 `cargo xtask gates` 必须在离线树上可重放。

**已知的限**：门判单元格形状与水位格式，不判 commit 是否真的读过该路径；前缀比较也发现不了
「水位指向一个从不触及该路径的 commit」。这两件事只能由人复核，写在明处而不是静默。

**本节属门禁机具，与产品代码分开提交。**
-/

/- 对必须由真实子进程或设备 WebSocket 验证的 Rust 测试，boundary.reviewed 把路径、原语句和理由一起登记。每行最多覆盖一次跨界，重复的语句、已移除的语句和空理由均使门禁失败。 -/
