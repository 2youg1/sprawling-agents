-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Project 本地存储

§1–7。成员解锁原有 Project 后继续读页、修订段落、写草稿并核对发表读者。重复提交
同一确认只得到一份边注和一份待发记录。`threat-model.md` B23–B25 和 B29–B33 约束
Project 身份、保留和恢复。成员、版本及意图的判定由 `Kasanagi/spec/Publication.lean`
规定。本章将该判定及密码库成功解锁抽象为可信输入，验证存储的提交边界。

§8–9 接口和工作流。`ProjectStore::create` 和 `open` 接受路径及保密口令。按已知
Project 打开时额外校验身份。一次打开仅持有一份 Project 的当前设备私钥和数据库。
`open` 只授予本地缓存和草稿。`open_with_trust` 另外从 OS 用户私有状态目录读取
Project 与设备关联的独立检查点，核对库中的提交代次及随机标记，恢复保护操作。
桌面缓存打开与备份恢复持有同一设备锁，永久撤销标记禁止同机重新打开旧副本。
本地桌面的存储错误保留失败操作、所选路径与类型化原因，使用单个带稳定代码的
TOML 块说明可执行的修复。路径字符按 TOML 转义。诊断不持有口令，不经过 MCP 或中继。
已可信打开的 Project 可确认独立胁迫口令，并把派生校验值绑定至当前库路径、密文头与已打开文件的身份。
Unix 使用设备号和 inode，Windows 使用卷号和文件索引。拒绝存在多个硬链接的目标。
旧 Windows 记录缺少文件身份，须在可信打开时重新登记口令。
锁定后，现有打开入口匹配该口令时先持久撤销设备，再截断已核对的加密数据库。
胁迫校验不持有解锁口令或库密钥。残留日志单独报告，独立设备和其他文件不受影响。
Plan、页和边注均通过该 Project 的类型化句柄访问。草稿绑定其段落版本，交付请求
与该草稿绑定。可信适配器显示确切正文、锚点和读者后调用 `confirm_publish`。
阅读页显示每个段落的最新版本，并按段落首次插入时分配的页内位置排列。
普通编辑、仓库摘要与记忆导入在写段落的同一事务内记录位置；新版本沿用原位置。
旧加密库按每个段落最早的修订行填入位置。旧备份恢复使用备份中的原始行顺序，
新备份保存显式位置。位置迁移不改变授权或独立检查点。
`preview_draft`、`confirm_publish` 和首次发表校验 MLS 正文与完整负载大小。
本地草稿可继续编辑。超限时保留草稿，拒绝新边注和待发记录。
`publish` 从数据库重读实际草稿，通过 Publication Authority 核对后，原子记录边注、
幂等权威状态、待发记录和草稿状态。`cancel_publish` 在发表前清理生效意图。
Agent 产生的草稿记录原能力作用回执，保留来源而无需再次传递能力凭据。预览、确认
和首次入账分别核对来源与当前目标读者的覆盖。草稿编辑和显式改锚保留来源。

新设备加入先核对创建设备的带外指纹和已签名的 Project 邀请。新设备独立生成身份，
签署绑定邀请的加入请求。维护者核对新设备的带外指纹，在同一事务消费邀请并登记
新设备，签署绑定请求的准入凭据。重试同一已接受请求返回原凭据。其他设备拿同一
邀请请求加入被拒绝。新设备以准入凭据建立空的加密 Project 数据库和原次设备键。
加入本身不分发历史、页或 MLS reader group 密钥。成员身份没有签发邀请的权限。

D36。签名准入在创建成员库时同时保存已核对的邀请者及其当前政策代次。已加入设备
发送签名的名单查询。名单来自持有独立当前检查点的唯一 Project 维护者，每张答复绑定
Project、收件设备、一次性随机查询和三分钟期限。收件设备核对已钉住的维护者签名，
展示完整成员指纹供人确认，再原子应用名单与维护者代次。代次下降、同一代次不同名单、
过期答复及不同会话的审阅被拒绝。停止活动的成员从已有页读者中移除。新增成员需再由
页面独立授权，由 MLS 成员变更分发后续密钥。缺签名准入记录的旧库仍能打开。维护者
不可由成员列表推断，缺记录的库不能启动名单查询。

D34。仓库进度通过用户明确选择的本地独立 Git checkout 导入。目录句柄内仅读取
HEAD、对应本地分支的 loose 或 packed ref 和操作状态标记。普通工作区内容、Git
配置、远端及提交记录留在仓库。摘要含对象编号和 Git 操作状态，工作树是否干净不在
此读口。加载仓库配置、启动 Git 进程及自动获取远端都会扩大此读取的权限。普通 `.git`
目录以外的 checkout 被拒绝。路径在内存用于选入，库只持有按本地 Project 随机盐绑定
的指纹。`preview_repository` 给出原样摘要、目标页和现有读者。`import_repository`
核对同一打开会话、读者版本及同一仓库状态，原子绑定一个本地 checkout 并新增本地
段落。新设备可自行选本地 clone。后续披露按既有页段授权和发表。仓库目录不会作为
能力资源或挂载交付给 Agent。`cargo test --locked -p kasanagi --lib repository`
核对读取、确认、失败和字段边界。
-/

/-! D54. Two per-device Coordinator setups remember executable locations inside the
encrypted Project. Saving paths issues no grant and starts no program. Both backup
modes exclude executable settings. Each run stages the reviewed executable bytes anew. -/

namespace Kasanagi.ProjectStore

inductive DuressResult where
  | unchanged | cutoffOnly | erased
  deriving DecidableEq

def duress (verified sameFile durableCutoff cleared : Bool) : DuressResult :=
  if verified && sameFile && durableCutoff then
    if cleared then .erased else .cutoffOnly
  else .unchanged

theorem wrong_file_preserves_access (verified durableCutoff cleared : Bool) :
    duress verified false durableCutoff cleared = .unchanged := by simp [duress]

theorem wrong_code_preserves_access (sameFile durableCutoff cleared : Bool) :
    duress false sameFile durableCutoff cleared = .unchanged := by simp [duress]

theorem incomplete_clear_retains_cutoff : duress true true true false = .cutoffOnly := rfl

structure Effect where
  project : Nat
  request : Nat
  anchor : Nat
  body : Nat
  deriving DecidableEq

structure Store where
  project : Nat
  receipts : Nat → Option Effect
  notes : List Effect
  held : List Effect

inductive Outcome where
  | wrongProject | denied | conflict | interrupted | recorded | replayed
  deriving DecidableEq

/-! §10 决策 D30。SQLCipher 单库事务提交持久授权状态、发表和待发箱。保留一个仓库
内连接和写者排他锁，使内存权威、读者与可见的持久状态一起前进。把待发状态改为
发送需要独立验证当前授权和实际出口。恢复副本在缺该证据时仍只能本地工作。 -/

def commit (state : Store) (effect : Effect) (authorized durable : Bool) : Outcome × Store :=
  if effect.project ≠ state.project then (.wrongProject, state)
  else if !authorized then (.denied, state)
  else match state.receipts effect.request with
    | some prior => if prior = effect then (.replayed, state) else (.conflict, state)
    | none => if durable then (.recorded, { state with
        receipts := fun key => if key = effect.request then some effect else state.receipts key
        notes := effect :: state.notes
        held := effect :: state.held })
      else (.interrupted, state)

theorem denied_or_wrong_project_preserve_store (state : Store) (effect : Effect)
    (authorized durable : Bool) (refusal : effect.project ≠ state.project ∨ authorized = false) :
    (commit state effect authorized durable).2 = state := by
  rcases refusal with wrong | denied
  · simp [commit, wrong]
  · by_cases same : effect.project = state.project <;> simp [commit, same, denied]

theorem interruption_keeps_store (state : Store) (effect : Effect)
    (fresh : state.receipts effect.request = none) (same : effect.project = state.project) :
    commit state effect true false = (.interrupted, state) := by
  simp [commit, fresh, same]

theorem committed_publication_adds_note_and_held_exactly_once (state : Store) (effect : Effect)
    (fresh : state.receipts effect.request = none) (same : effect.project = state.project) :
    ∃ next, commit state effect true true = (.recorded, next) ∧
      next.notes = effect :: state.notes ∧ next.held = effect :: state.held ∧
      commit next effect true true = (.replayed, next) := by
  simp [commit, fresh, same]

inductive EnrollmentOutcome where
  | denied | registered | repeated | used
  deriving DecidableEq

def acceptEnrollment (already : Option Nat) (candidate : Nat) (valid : Bool) :
    EnrollmentOutcome × Option Nat :=
  if !valid then (.denied, already)
  else match already with
    | none => (.registered, some candidate)
    | some registered =>
      if registered = candidate then (.repeated, already) else (.used, already)

theorem accepted_invitation_binds_one_request (candidate different : Nat)
    (distinct : candidate ≠ different) :
    acceptEnrollment none candidate true = (.registered, some candidate) ∧
    acceptEnrollment (some candidate) candidate true = (.repeated, some candidate) ∧
    acceptEnrollment (some candidate) different true = (.used, some candidate) := by
  simp [acceptEnrollment, distinct]

structure IndependentCheckpoint where
  committed : Nat
  prepared : Option Nat
  wiped : Bool

def resume (database : Nat) (authority : IndependentCheckpoint) : Bool :=
  !authority.wiped && decide (database = authority.prepared.getD authority.committed)

theorem old_snapshot_cannot_resume_after_prepare (prior next : Nat) (distinct : prior ≠ next) :
    resume prior ⟨prior, some next, false⟩ = false ∧
    resume next ⟨prior, some next, false⟩ = true := by
  simp [resume, distinct]

theorem wiped_checkpoint_never_resumes (database committed : Nat) (prepared : Option Nat) :
    resume database ⟨committed, prepared, true⟩ = false := by
  simp [resume]

structure IdentityNote where
  project : Nat
  text : Nat
  deriving DecidableEq

def archivedNotes (project : Nat) (selected : Bool) (notes : List IdentityNote) :
    List IdentityNote :=
  if selected then notes.filter (fun note => note.project == project) else []

theorem archived_identity_note_requires_selection_and_project (project : Nat) (selected : Bool)
    (notes : List IdentityNote) (note : IdentityNote)
    (included : note ∈ archivedNotes project selected notes) :
    selected = true ∧ note.project = project := by
  cases selected <;> simp_all [archivedNotes]

/-!
§11–14。D31 使用工作区锁定的 Rusqlite 0.43、SQLCipher 4.20 及 SQLite 3.54.1，
在触及项目数据前核对运行时版本，并指定 PBKDF2-HMAC-SHA512
与每个库的盐，开启 HMAC、内存清理和内存临时表。初始化在同目录临时文件中完成，
再以拒绝覆盖的方式放到选定路径。持续写入用 WAL 和 FULL 同步。数据库内保存
一次生成的随机 Project 标识和 Ed25519 种子，初始化和解锁失败无明文回退。
数据库使用常规安全文件路径，打开已有文件核对格式，PRAGMA 和验证错误对调用方
仅暴露稳定分类。数据库密钥和设备种子从公开接口及诊断中排除。

D32。保护操作以独立检查点为准。单一 OS 文件锁串行化同设备及 Project 的授权写入，
包括库被复制到别处的情况。先持久记录下一代准备用标记，再提交 SQLite 中的对应
标记。相同准备标记证明当前库已提交，可以完成恢复。若只能得到旧库，保留旧库的
本地草稿和读取能力，优先寻找与准备标记一致的已提交文件。独立擦除标记拒绝任何
旧库的授权恢复。该状态目录排除于 Project 归档。对同账户可更改目录或整机回滚的
对手，需独立设备或受信任服务提供新鲜度。

D33。导出选择当前单一 Project，并用独立输入的口令生成 SQLCipher 个人归档。
笔记按已核对设备项目密钥保存，默认标记为本地库专有。显式启用时才写入归档。
GPUI 在现有读者列表打开选定设备的备注，保存只写本地备注，空白保存清除备注。
编辑结束清掉控件缓存并返回当前读者列表，成员核对和待保存的页读者集合仍由各自操作管理。
省略备注时，经由随机临时密钥保护的暂存库过滤，再向最终口令保护的归档复制活数据。
归档格式标记区分个人归档和活动库。恢复核对标记及模式，将归档写入不同的新路径和
新库口令下，现有路径保留。恢复返回本地缓存和草稿权限。持有原设备且匹配独立的
当前检查点时可重新开启保护操作。没有该证据的替换设备使用已签名的邀请作为新设备
加入，其权限和历史范围重新授予。归档自带的身份、检查点和成员记录均不能升级权限。

§15–17。`cargo test --locked -p kasanagi --lib project_store::` 检查创建、重开原设备、
错误口令、跨 Project 句柄、排他权威、锚点、读者、事务回滚和幂等。`lake build
Kasanagi.spec.ProjectStore` 检查模型。操作系统的长期凭据保管、物理断电、异机恢复
时获得当前授权的通道、实际模型或中继的出口属于各自集成的验收。
-/

def mayImportRepository (selected reviewCurrent sameBinding : Bool) : Bool :=
  selected && reviewCurrent && sameBinding

theorem expired_repository_review_holds (selected sameBinding : Bool) :
    mayImportRepository selected false sameBinding = false := by simp [mayImportRepository]

theorem another_repository_keeps_existing_binding (reviewCurrent : Bool) :
    mayImportRepository true reviewCurrent false = false := by simp [mayImportRepository]

def mayApplyRoster (previous offered : Nat) (verified sameOrFirst : Bool) : Bool :=
  verified && (decide (previous < offered) || (decide (previous = offered) && sameOrFirst))

theorem earlier_roster_cannot_revive_member (previous offered : Nat) (verified sameOrFirst : Bool)
    (earlier : offered < previous) : mayApplyRoster previous offered verified sameOrFirst = false := by
  simp [mayApplyRoster, Nat.not_lt_of_ge (Nat.le_of_lt earlier), Ne.symm (Nat.ne_of_lt earlier)]

end Kasanagi.ProjectStore
