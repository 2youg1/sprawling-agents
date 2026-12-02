-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Kasanagi capability

`Kasanagi/src/capability.rs` 在可信解锁 Project 内决定 Agent 操作，`Kasanagi/src/stdio.rs` 只适配机器调用。
根威胁模型 B23–B28、B31 约束草稿、讨论、子任务和返还。Agent 凭具只识别授权持有人，解锁材料由 Project 持有者掌管。
-/

namespace Kasanagi.Capability

inductive Action where
  | planList | paragraphGet | draftCreate | discussionPost | taskDelegate | resultReturn
  deriving DecidableEq

structure Resource where
  page : Nat
  pageVersion : Nat
  paragraph : Nat
  paragraphVersion : Nat
  deriving DecidableEq

structure Grant where
  project : Nat
  holder : Nat
  task : Nat
  reviewer : Nat
  policy : Nat
  expires : Nat
  sources : List Resource
  actions : List Action
  discussion : Option Resource

/- D21. 人选定 Project、Agent、精确来源、允许动作、期限、讨论锚点与返还审阅人。
   机器参数表示资源选择和提出的文字。身份、来源约束及出站目的地来自可信的已签发记录。
   签发时固定当前策略版本；每次消费都复核它与整条父链，防止完整旧能力在撤权后继续使用。
   此处的目的地为 Project 内部，外部模型工具和网络由各自出口控制。 -/
def active (grant : Grant) (project policy now : Nat) (revoked : Bool) : Prop :=
  grant.project = project ∧ grant.policy = policy ∧ now < grant.expires ∧ revoked = false

/- D22. 子任务保持同一 Project 与审阅人，收小动作、资源和时间，持有人必须是预设的其他 Agent。
   内部角色下派由可信权威取预设子范围，以免模型文字自报来源或把权限授给任意进程。
   消费者保守继承父链允许看见的全部来源。能读取更少来源的子 Agent 仍受其父上下文约束。 -/
def narrows (parent child : Grant) : Prop :=
  parent.project = child.project ∧ parent.holder ≠ child.holder ∧ parent.task = child.task ∧
  parent.reviewer = child.reviewer ∧ parent.policy = child.policy ∧ child.expires ≤ parent.expires ∧
  (∀ source, source ∈ child.sources → source ∈ parent.sources) ∧
  (∀ action, action ∈ child.actions → action ∈ parent.actions) ∧
  (∀ page, child.discussion = some page → parent.discussion = some page) ∧
  (child.expires < parent.expires ∨ child.actions ≠ parent.actions ∨
    child.sources ≠ parent.sources ∨ child.discussion ≠ parent.discussion)

def permitsOutput (provenance : List Resource) (destinationReaders : List Nat)
    (sourceReaders : Resource → List Nat) : Prop :=
  ∀ source, source ∈ provenance → ∀ reader, reader ∈ destinationReaders → reader ∈ sourceReaders source

def permitsReview (provenance : List Resource) (destinationReaders : List Nat)
    (originalReaders currentReaders : Resource → List Nat) : Prop :=
  permitsOutput provenance destinationReaders originalReaders ∧
  permitsOutput provenance destinationReaders currentReaders

theorem adding_a_source_reader_does_not_reopen_prior_output (provenance : List Resource)
    (target : List Nat) (original current : Resource → List Nat)
    (source : Resource) (reader : Nat) (evidence : source ∈ provenance)
    (newReader : reader ∈ target) (absent : reader ∉ original source) :
    ¬ permitsReview provenance target original current := by
  intro review
  exact absent (review.1 source evidence reader newReader)

theorem child_inherits_provenance (parent child : List Resource) (dest : List Nat)
    (readers : Resource → List Nat) (permitted : permitsOutput (parent ++ child) dest readers) :
    permitsOutput parent dest readers := by
  intro source present recipient receiver
  exact permitted source (List.mem_append_left _ present) recipient receiver

theorem expired_ancestor_stops_delegation (parent : Grant) (project policy now : Nat) (revoked : Bool)
    (past : parent.expires ≤ now) : ¬ active parent project policy now revoked := by
  intro activeParent
  exact Nat.not_lt_of_ge past activeParent.2.2.1

inductive WriteResult where
  | recorded (receipt : Nat) | replayed (receipt : Nat) | conflict
  deriving DecidableEq

/- D23. 写入请求作用包括动作、目标和输入正文。索引在 Project 内按持有人和请求键唯一；
   至多一次写入与回执在同一事务。重复返回元数据，冲突不读取已有正文。 -/
def write (fingerprint newReceipt : Nat) : Option (Nat × Nat) → WriteResult × (Nat × Nat)
  | none => (.recorded newReceipt, (fingerprint, newReceipt))
  | some previous =>
      if previous.1 = fingerprint then (.replayed previous.2, previous)
      else (.conflict, previous)

theorem exact_retry_does_not_write (fingerprint receipt : Nat) :
    write fingerprint receipt (some (write fingerprint receipt none).2) =
      (.replayed receipt, (fingerprint, receipt)) := by
  simp [write]

/- D25. 独立检查点约束 SQLCipher 中当前的提交代次。打开缓存库允许读先前内容，
   签发和 Agent 消费由当前独立检查点放行。持有人凭据也绑定本次解锁实例；即使验证了最新文件，
   重新打开后仍需新签发。授权表写入、撤权、幂等效果及子会话交接推进独立检查点。 -/
def canResume (storedGeneration currentGeneration issuedInstance liveInstance : Nat) : Prop :=
  storedGeneration = currentGeneration ∧ issuedInstance = liveInstance

theorem stale_snapshot_cannot_resume (copied current issued live : Nat) (different : copied ≠ current) :
    ¬ canResume copied current issued live := by
  intro admitted
  exact different admitted.1

theorem opening_current_state_still_retires_its_old_bearer (current before after : Nat)
    (freshInstance : before ≠ after) : ¬ canResume current current before after := by
  intro admitted
  exact freshInstance admitted.2

/-!
`lake build Kasanagi.spec.Capability` 检验授权模型。Rust 的 SQLCipher 服务测试运行真实读写路径。
同 Project 人类发表和 Agent 讨论使用不同记录。此授权不提供跨 Project 任意模型路由或系统工具执行。

D24. Agent 草稿与归属、任务、可见来源和回执在同一事务内保存。Project 的本地审阅人能在编辑器取得草稿，
人的发表预览、确认和入账继续校验原有来源的确切版本和当前受众。原始来源的受众也参与检查，避免后来扩张源页读者时
把先前的窄范围文字自动交给新读者。Agent 凭据掌管该 Project 内的一个可信会话；实际外部 Agent 流程须保有这条上下文边界。
讨论和任务结果也通过受众与来源复核向本地审阅人读取。一次下派只创建并交接一份限定的子会话，公开 MCP 回执不含子凭据。

D26. 能力链最多八层，每份授权最多 256 个精确来源，提交正文以 64 KiB UTF-8 字节为限。
这些边界使一次可信签发和重验在有界的来源及父链上工作。`plan_list` 仅列已授予的段落选择器及其 Plan，
结果有来源数上限并一次返回，后续请求可用其中选择器精确读取段落。

D27. 本地启动器按父会话领取下一个已入账的子会话。领取使用可信角色、任务和回执，一次事务移除待启动材料；
该操作只供可信启动器，避免 Agent 自报接手角色。人的结果审阅按当前设备读取受邀结果。移入编辑器时按结果回执
在同事务读取正文并创建关联草稿，保留来源，并按目标锚点复核全部来源和读者。重复采用同一结果保留原草稿。

D28. 工具返还带有进度或完成状态。角色报告的 Git OID 只能与签发时获准的确切仓库快照匹配，
回执说明来源和被核对的版本。进度可读、完成结果才能采用为草稿。父会话仅能读取直接子会话的最新返还，
该返还所继承的每个来源都必须位于父会话当前获准的范围。上一级通过直接子会话的回执返还相同阶段，可附上
子返还和本级授权都匹配的 OID。沿引用链复核每份当前签名授权、阶段及受众，失效的引用不能经上级重放。
每个持有人在任务下最多完成一次。等同重试复用已入账的回执。Git OID 表示经确认的快照，执行结果由对应角色提交。
-/

end Kasanagi.Capability
