-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Kasanagi publication

`Kasanagi/src/publication.rs` 管 Project 内的人类边注发表。成员核对、页读者、锚点和发表记录在可信服务的一份进程内状态中。
作者预览正文、版本和读者，明确确认后才产生签名；重连时向同一当前权威提交。根威胁模型 B23–B25、B29 和 B31 约束这条路径。
-/

namespace Kasanagi.Publication

structure RequestKey where
  holder : Nat
  request : Nat
  deriving DecidableEq, BEq

structure NoteAnchor where
  page : Nat
  pageVersion : Nat
  paragraph : Nat
  paragraphVersion : Nat
  deriving DecidableEq

structure Effect where
  anchor : NoteAnchor
  audience : List Nat
  body : Nat
  deriving DecidableEq

structure Intent where
  project : Nat
  key : RequestKey
  effect : Effect
  policyVersion : Nat
  expiresAt : Nat
  generation : Nat

/- D11. 每个新 Project 的权威在构造时生成身份，持有成员和页的唯一可变实例。
   可信适配器比较带外的本地 Project 指纹后登记对应设备，维护页政策，并使用同一可信时间源的非递减 Unix 秒数。
   以只读、不可反序列化的意图替代可回放的授权快照，
   因为签名有效不能证明成员或读者状态仍然当前。独立恢复检查点和跨进程授权需要另外的证明。 -/
structure Authority where
  project : Nat
  policyVersion : Nat
  verified : Nat → Bool
  currentAudience : NoteAnchor → Option (List Nat)
  recorded : RequestKey → Option Effect
  pending : RequestKey → Option Nat

inductive Refusal where
  | wrongProject | wrongHolder | unverifiedMember | invalidSignature | bodyChanged
  | requestConflict | expired | stalePolicy | staleAnchor | audienceChanged | notPageReader | inactiveIntent
  deriving DecidableEq, Repr

inductive Outcome where
  | recorded (request : Nat)
  | replayed (request : Nat)
  deriving DecidableEq, Repr

/- D12. `preview` 借用原文并显示精确锚点、期限和读者，`confirm` 在该版本仍然有效时消耗预览并签名。
   不受信任的自报身份无法提交本地私钥。正文以私有 BLAKE3 摘要纳入签名，Project 和用途由 Identity 的签名域绑定；
   固定宽度的带版本锚点、期限、请求键、持有人、确认代次和按序集合避免字段边界歧义。再次确认同一请求时，
   唯一当前确认代次取代上一个未入账意图，即使其正文后来变回原值。Lean 将正文、密钥和摘要抽象为值，
   将签名验证及私钥控制抽象为可信谓词，不证明密码强度。 -/
def checkCurrent (state : Authority) (intent : Intent) (now : Nat) : Except Refusal Unit :=
  if intent.expiresAt ≤ now then .error .expired
  else match state.currentAudience intent.effect.anchor with
    | none => .error .staleAnchor
    | some audience =>
        if audience ≠ intent.effect.audience then .error .audienceChanged
        else if intent.key.holder ∉ audience then .error .notPageReader
        else if state.policyVersion ≠ intent.policyVersion then .error .stalePolicy
        else .ok ()

def confirm (state : Authority) (intent : Intent) (holder now nextGeneration : Nat) : Except Refusal Authority :=
  if state.project ≠ intent.project then .error .wrongProject
  else if holder ≠ intent.key.holder then .error .wrongHolder
  else if !state.verified holder then .error .unverifiedMember
  else match checkCurrent state intent now with
    | .error problem => .error problem
    | .ok () =>
        match state.recorded intent.key with
        | some previous =>
            if previous ≠ intent.effect then .error .requestConflict else .ok state
        | none => .ok { state with pending := fun key =>
            if key = intent.key then some nextGeneration else state.pending key }

def cancel (state : Authority) (intent : Intent) (holder : Nat) : Except Refusal Authority :=
  if state.project ≠ intent.project then .error .wrongProject
  else if holder ≠ intent.key.holder then .error .wrongHolder
  else if !state.verified holder then .error .unverifiedMember
  else if state.pending intent.key = some intent.generation then
    .ok { state with pending := fun key => if key = intent.key then none else state.pending key }
  else .ok state

/- D13. `consume` 需要同一 Project、当前仍核对的身份、签名与匹配正文。
   `(Project, holder, request)` 只入账一次。已入账且锚点、读者、正文完全相同的请求可查到仅含请求键的回执，
   因为读取已知结果没有新发表作用；成员撤销先于回执判定。作用有任何变化拒绝，不覆盖旧记录。 -/
def consume (state : Authority) (intent : Intent) (holder submittedBody now : Nat)
    (authentic : Bool) : Except Refusal (Outcome × Authority) :=
  if state.project ≠ intent.project then .error .wrongProject
  else if holder ≠ intent.key.holder then .error .wrongHolder
  else if !state.verified holder then .error .unverifiedMember
  else if !authentic then .error .invalidSignature
  else if submittedBody ≠ intent.effect.body then .error .bodyChanged
  else match state.recorded intent.key with
    | some previous =>
        if previous ≠ intent.effect then .error .requestConflict
        else .ok (.replayed intent.key.request, state)
    | none =>
        match checkCurrent state intent now with
        | .error problem => .error problem
        | .ok () =>
            if state.pending intent.key ≠ some intent.generation then .error .inactiveIntent
            else
              let next := { state with
                recorded := fun key => if key = intent.key then some intent.effect else state.recorded key
                pending := fun key => if key = intent.key then none else state.pending key }
              .ok (.recorded intent.key.request, next)

theorem revoked_author_cannot_consume (state : Authority) (intent : Intent)
    (body now : Nat) (project : state.project = intent.project)
    (revoked : state.verified intent.key.holder = false) :
    consume state intent intent.key.holder body now true = .error .unverifiedMember := by
  simp [consume, project, revoked]

theorem stale_unrecorded_intent_cannot_consume (state : Authority) (intent : Intent)
    (now : Nat) (project : state.project = intent.project)
    (verified : state.verified intent.key.holder = true)
    (unrecorded : state.recorded intent.key = none)
    (unexpired : ¬ intent.expiresAt ≤ now)
    (audience : state.currentAudience intent.effect.anchor = some intent.effect.audience)
    (reader : intent.key.holder ∈ intent.effect.audience)
    (stale : state.policyVersion ≠ intent.policyVersion) :
    consume state intent intent.key.holder intent.effect.body now true = .error .stalePolicy := by
  simp [consume, checkCurrent, project, verified, unrecorded, unexpired, audience, reader, stale]

theorem replaced_unrecorded_intent_cannot_consume (state : Authority) (intent : Intent) (now : Nat)
    (project : state.project = intent.project) (verified : state.verified intent.key.holder = true)
    (unrecorded : state.recorded intent.key = none) (current : checkCurrent state intent now = .ok ())
    (replaced : state.pending intent.key ≠ some intent.generation) :
    consume state intent intent.key.holder intent.effect.body now true = .error .inactiveIntent := by
  simp [consume, project, verified, unrecorded, current, replaced]

theorem stale_cancellation_preserves_current_intent (state : Authority) (old : Intent)
    (project : state.project = old.project) (verified : state.verified old.key.holder = true)
    (replaced : state.pending old.key ≠ some old.generation) :
    cancel state old old.key.holder = .ok state := by
  simp [cancel, project, verified, replaced]

theorem recorded_retry_preserves_state (state : Authority) (intent : Intent) (now : Nat)
    (project : state.project = intent.project) (verified : state.verified intent.key.holder = true)
    (recorded : state.recorded intent.key = some intent.effect) :
    consume state intent intent.key.holder intent.effect.body now true =
      .ok (.replayed intent.key.request, state) := by
  simp [consume, project, verified, recorded]

theorem first_commit_then_retry (state : Authority) (intent : Intent) (now later : Nat)
    (project : state.project = intent.project) (verified : state.verified intent.key.holder = true)
    (unrecorded : state.recorded intent.key = none) (current : checkCurrent state intent now = .ok ())
    (pending : state.pending intent.key = some intent.generation) :
    ∃ next,
      consume state intent intent.key.holder intent.effect.body now true =
        .ok (.recorded intent.key.request, next) ∧
      consume next intent intent.key.holder intent.effect.body later true =
        .ok (.replayed intent.key.request, next) := by
  simp [consume, project, verified, unrecorded, current, pending]

theorem conflicting_request_preserves_record (state : Authority) (intent : Intent) (now : Nat)
    (project : state.project = intent.project) (verified : state.verified intent.key.holder = true)
    (original : Effect) (recorded : state.recorded intent.key = some original)
    (conflict : original ≠ intent.effect) :
    consume state intent intent.key.holder intent.effect.body now true = .error .requestConflict := by
  simp [consume, project, verified, recorded, conflict]

/-!
D14. 成员或页更新单调前进，离队也从各页删除该密钥，重加成员时须重新明示页读者。更新、取消及首次入账均由同一
`PublicationAuthority` 的独占可变访问完成。所有拒绝保留已入账状态。Rust 定长版本和确认代次在用尽时拒绝更新；
Lean 的 `Nat` 表示比较规则。待发意图句柄只存在于授权进程内；加密的本地 Project 库事务保存权威和账本。
过期的待发代次可显式取消，策略改变时一并清除。真实跨设备恢复需要独立、可认证、单调的最新检查点，
并接受有效旧签名链的恢复回放检验。

`lake build Kasanagi.spec.Publication` 检验状态命题；`cargo test -p kasanagi publication` 走 Rust 可信服务的公开入口，
检验独立 Project、换机、受众和锚点更新、期限、重试、冲突及回执。安全边界和剩余风险以根 `threat-model.md` 为准。
-/

end Kasanagi.Publication

/-!
D15. 解锁 Project 的可信存储持有唯一写连接并在事务中保存发表权威。内部编码记录 Project、策略版本、页读者、
成员、待发代次和已入账的作用。解码核对 Project 并保留所有版本。该编码只进入解锁库的事务，公开 API 不接受
快照来恢复权威。凭据私钥独立于该编码；防止整库旧副本回滚授权仍依赖独立检查点。
-/
