-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# storage::sessions

规定 `sessions`、`sessions::from_ledger`（`Sprawling/storage/src/` 下同名的文件）。每个 room 一份可弃的投影文件，在 Ledger 落盘之后写。本文件是 `Sprawling/storage/Spec.lean` 的一个分部；下面每一节保留它在 storage 规格里的标签 §8-n，别处引作 `Sprawling/storage/Spec.lean §8-n`，决定引作 `storage D<n>`。

槽位选择模型证明不会选择归属不符的槽位，且重新打开后继续采用归属正确的备用位；文件识别与账本重建由 Rust 测试守住（`Sprawling/storage/Spec.lean` §16）。
-/

/-!
### 8-24 `storage::sessions`：账本投影到各楼的 sessions（形状 7 投影）

```rust
pub struct Sessions { /* layout、ledger、vfs、open、first_seen —— 私有 */ }
impl Sessions {
    pub(crate) fn for_ledger(ledger_dir: &Path) -> Option<Sessions>;   // 非城账本 → None
    pub fn absorb(&mut self, record: &EventRecord) -> Result<(), StorageError>;
    pub fn absorb_batch<'a>(
        &mut self,
        records: impl IntoIterator<Item = &'a EventRecord>,
        refused: impl FnMut(StorageError),
    );
}
impl JsonlLedger {
    /// 把切片交出去：此后这个写者不再写切片，由拿到它的线程按账本序逐条 absorb。非城账本、已交出过的答 None。
    pub fn hand_off_session_slices(&mut self) -> Option<Sessions>;
}
pub(crate) const SLICE_MAGIC: &str = "slices v1";
```

**账本不拆链。** 一条链、一个写者、一本完整历史（`docs/glossary.md` 的 one Ledger 与 one writer）一个字不改；工作区里出现的是一份**从账本投影出来、可删可重建的切片**：一个地址一份，落在它所属 Building 的 `.sprawling/sessions/` 下。**城自己的那条记录（地址即城名）不落任何切片**：那个地址是城，不是城里的 Building，给它落一份就会在城根里造一个与城同名的目录（`Sprawling/kernel/Spec.lean` §8-56 的 `city_address`）。路径及其所有权判定都归本模块；crate 内唯一对外的是谓词 `pub(crate) fn is_session_projection(relative: &Path) -> bool`，供检查点判断一条路径是不是切片。

**一条线程写，而且写在账本落盘之后。** `JsonlLedger::append_all` 在一段 wave 全部 `sync_data` 后交给 `absorb_batch`。服务中的城在写者起好之后经 `hand_off_session_slices` 把切片交给视图线程（`Sprawling/app/Spec.lean` §8-123）：视图折完并广播后把已提交批次交给 `absorb_batch`。交出之后写者一条也不再写；交接在写者线程上、观察者接上之前完成。切片可以比账本晚一个视图批次。`absorb_batch` 按账本序判定路径、更新切片，并逐条报告失败。一次切片失败不会拒绝已经落盘的账本，也不会阻止本批的其他地址恢复。**投影永不进检查点。** `checkpoint::stage_scopes` 用 `is_session_projection` 跳过 `sessions` 下的路径，否则索引读到一半发生追加，会把整波拒成 `E_WORKTREE_BUSY`（8-8）。

**先证实归属，再恢复。** 每份切片首行是 `slices v1 <first_seq>`，即该文件第一条记录的 seq。完整记录行必须属于同一个地址；只剩完整头部时，首 seq 必须与账本上该地址的首见吻合。已证实归属但头部旧或次序无效的切片从账本重建；断在半行的尾巴先截掉再续。文件不存在时先问常驻的 `first_seen`（地址 → 账本里它的第一条 seq）：第一条就是正在 absorb 的这条，账本里没有更早的行，切片就从这一条落下，一个段也不读；否则扫账本、按地址过滤、按账本序写下。缺少尾巴的切片从相关段补齐；段名带首 seq，故不可能含新记录的段不打开。

**投影只读本次序号区间。** 补齐覆盖 `(after, through]`，重建从 `Seq::FIRST` 到 `through`。`through` 是当前折叠的提交记录，物理账本可能已写进更晚的段。空区间不访问账本。段名只提示可能的起始段；候选首行是可读记录，且实际首 seq 不晚于区间起点，才可跳过它之前的段。候选的字节用于本次读取。提示不能证实时从首段扫描，扫描中的读取失败继续报告。逐行按 seq 与地址筛选并保留原字节，读到 `through` 的实际记录就停止，无论它属于哪个地址。完整链证明属 `chain_audit`。只凭段名跳过旧备份的记录（被否）会漏行，因为链可以有效而名字与首行不符；扫描全部已提交段（被否）会让短区间的投影读取量随未来历史增长。

`cargo nextest run -p sprawling-storage -E 'test(a_session_prefix_reads_only_segments_overlapping_its_sequence_range)'` 用账本写者生成 8 和 16 段，逐字节对照完整历史中的目标记录，并断言 `FaultFs` 的准确读取量。用例覆盖 `through` 恰为段首、`after` 恰为前段尾、其他地址、不能解读或与首行不符的段名、相等及倒置的序号。

**新 room 不扫段。** `first_seen` 在本进程首次需要时从账本折叠，此后按已提交记录增量写入。首见就是当前记录且没有可恢复的旧切片时，用当前记录建立切片。打开账本时折叠会给从未恢复切片的进程增加一次整账本读取。

**重建逐字节相同。** 每一行都是账本 `canonical_line` 的副本，头部由内容决定（首条记录的 seq），所以删掉整个 `sessions/` 再放一遍得到相同的逐地址字节。一般地址的路径也相同；旧布局中为避免移动或覆盖而留在原位的特殊地址重建后使用下述路径。

**产品不读它做判断。** 它只给人的眼睛与城外 agent 的 `read`；`runtime` 的 `read` 工具照旧拒绝 `.sprawling`，城里别的模块连它的路径都拼不出（路径推导是 `storage::sessions` 的私有项）。

**自带的 `RealFs`，不借账本那条缝。** `RealFs` 同一时刻只持一个追加句柄，写投影会把账本的热句柄挤掉；投影可弃，不该让主干为它付句柄开销。代价是投影不参与 `FaultFs` 的断电模型：断电后它可能落后，下一次 attach 补齐，这正是它可重建的含义。

**没有第二份 session 索引。** 「全城有哪些 session」走目录遍历；切片在追加时写，写者当场就知道 room 地址，索引只会在两者之间造出一个可失效的家。
-/

/-! D99 已提交批次共用缺片的历史读取。每次处理最多 64 条记录，同一个地址只为
首次出现在本次处理中的记录收集历史，且最多保留 8 MiB 的选定记录和行元数据预算。
首次折叠 `first_seen` 时，顺手收集本批尚未打开的地址的恢复前缀；已有首见表时，
只有本批实际需要重建才共读前缀。完整切片和正常的窄区间补齐不启动批量回读。
地址超出预算时释放其已收集的字节，由该地址照常独立回读；共享扫描失败时也独立回读，
逐条报告仍无法恢复的地址。预读只缓存材料，路径和归属仍在处理原记录时核实，
既不新建其他地址的文件，也不添加晚于本地址当前记录的行。逐地址扫整账本会使共享历史的
读取量乘上缺失地址的个数；为每个波持续保留整个账本会让常驻内存按历史增长。 -/

/-! D97 地址拥有切片，文件名只在证明归属后才可复用

楼 `lab` 与同名房间 `lab/lab` 的旧名都是 `lab.jsonl`，一个旧浅层文件的名称也可能是更深旧路径的一段目录。按路径缓存会使一份文件收到不同地址的记录，因此缓存保存地址到已选投影的映射。普通房间仍以相对楼的路径加 `.jsonl` 保存；楼根和中间段以 `.jsonl` 结尾（忽略 ASCII 大小写）的地址新建时使用 `sessions/.sprawling/<address BLAKE3>.jsonl`。用整个地址的 UTF-8 字节计算摘要，所以原地址的大小写进入身份；保留段不能来自地址，固定长度文件名也不会成为另一文件的父目录。

已有备用切片归属正确就继续写。其次复用归属正确的旧位，或在普通空位新建。否则只用空的备用位；若两处都被占据则报告失败。目录、链接、混写文件与无法识别归属的数据不改动。旧副本留在原位，新的有效切片可从 `sessions/.sprawling/` 下文件首条记录的地址找到。以删除整个旧投影目录换新格式的替代方案会动来源无法确认的数据；逐地址从账本重建则无需改变账本或其他历史读者。
-/

namespace Storage.Sessions

inductive Occupant where
  | vacant | owned | other
  deriving DecidableEq

inductive Slot where
  | ordinary | reserved
  deriving DecidableEq

def select (ordinary reserved : Occupant) (ordinaryByDefault : Bool) : Option Slot :=
  match reserved, ordinary with
  | .owned, _ => some .reserved
  | _, .owned => some .ordinary
  | _, .vacant => if ordinaryByDefault then some .ordinary else if reserved == .vacant then some .reserved else none
  | .vacant, .other => some .reserved
  | .other, .other => none

theorem ordinary_occupants_are_preserved (reserved : Occupant) (ordinaryByDefault : Bool) :
    select .other reserved ordinaryByDefault ≠ some .ordinary := by
  cases reserved <;> cases ordinaryByDefault <;> decide

theorem reserved_occupants_are_preserved (ordinary : Occupant) (ordinaryByDefault : Bool) :
    select ordinary .other ordinaryByDefault ≠ some .reserved := by
  cases ordinary <;> cases ordinaryByDefault <;> decide

theorem an_owned_reserved_slot_survives_reopen (ordinary : Occupant) (ordinaryByDefault : Bool) :
    select ordinary .owned ordinaryByDefault = some .reserved := by
  cases ordinary <;> rfl

end Storage.Sessions
