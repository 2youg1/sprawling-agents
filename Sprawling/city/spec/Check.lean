-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# city::check

规定 `check`（`Sprawling/city/src/` 下同名的文件）。一座城的治理 TOML 逐份用运行时的规则校验；拒词带文件路径，TOML 能定位的错误也带行列。本文件是 `Sprawling/city/Spec.lean` 的一个分部；下面每一节保留它在 city 规格里的标签 §8-n，别处引作 `Sprawling/city/Spec.lean §8-n`，决定引作 `city D<n>`。

这一分部只有文字：它是说明文档，不是形式规格，这里没有一句是被证明的；它写下的接口形状与取舍由 Rust 的类型与 `city::check::tests` 守住。
-/

/-!
### 8-29 city::check：逐份校验治理 TOML，并给出能定位的错处（形状 1 判定）

`sprawling check <city>` 的判定半边。每份文件交给运行时使用的解析器（`LayerFile::parse`、`policy::evaluate`、`Schedule::parse`、`Watch::parse`）；配置文件的路径与层级由 `LayerFile` 一并提供。解析器拒了，就用同一个文件形状（`ConfigFile`、`Written`、`ScheduleFile`、`WatchFile`，`pub(crate)`）再解析同一份文本，取 `toml` 报的 span，折成行列。

```rust
// city::check
pub struct Position { pub line: usize, pub column: usize }   // 都从 1 数；列按字符数，不按字节
pub struct Finding { pub path: PathBuf, pub at: Option<Position>, pub error: AxError }
pub struct Report { pub read: usize, pub findings: Vec<Finding> }  // read：存在并读到的文件数
pub fn check(city_root: &Path) -> Result<Report, AxError>;
pub(crate) enum CityFile {
    Config(LayerFile), Rules { path: PathBuf, addr: Address }, Schedule(PathBuf), Watch(PathBuf),
}
pub(crate) fn files(city_root: &Path) -> Result<Vec<CityFile>, AxError>;
impl CityFile { pub(crate) fn versioned(&self) -> Option<(&Path, FormatFile)>; } // §8-42
```

- **读哪些文件**：城层 `CONFIG.toml`；`building::all` 列出的每栋楼的楼层 `CONFIG.toml` 与 `RULES.toml`；`room::all` 列出的每个房间的居民层 `CONFIG.toml`；`SCHEDULE.toml`、`WATCH.toml`。不存在的文件不是错——城没写它就是默认。
- **每份文件至多一条 Finding**：解析器在第一处错停下。`Finding::path` 提供文件。层级错误的 subject 点名受限的表及其允许的位置，终端一行即可说明该改哪份文件。
- **`at` 为 `None`**：文件形状读得过、错出在形状之后的判定（房间写了 `[search]`、一个不是 Address 的写前缀、一个空的 match），`toml` 没有 span 可给；`Finding::path` 仍给出文件。
- **失败**：列楼、列房间、读文件的 I/O 失败原样上传（`E_STORAGE_FATAL` 一族），因为那时「这座城有没有错」答不出来。

**决定**：位置从同一形状的二次读取来，而不是给 `AxError` 加一个位置字段——`AxError` 是全仓的错误形状，为一个只读动词给它加字段，每个构造它的地方都要多想一件事；二次读只在已经出错时发生，成功的读仍是一次。
-/
