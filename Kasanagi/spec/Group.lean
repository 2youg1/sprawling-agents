-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Project 读者群和密文交付

§1–7。`threat-model.md` B23–B25、B29 和 V05 要求每个读者组有独立 MLS 群和
后续消息时期。设备的 MLS 凭据中的签名键必须与已核对的 Project 设备键一致。
本地受众、作者和发布授权由 `Publication` 拥有。群组模块持有 MLS 状态并认证群组
变化。中继仅持有不透明的序列化 MLS 密文、Welcome、Commit 和需要传送的路由状态。

§8–10。D32。新增读者必须给出当前经过签名且经本地已核对成员表确认的 KeyPackage。
仅创建该群组时核对的控制设备可推进成员关系。读取保护的群组内容和生成或释放
待送密文核对当前时期。恢复使用可信独立成员直接提供的当前群组状态证明，外部证据
必须由可信适配器验证，不能由归档或中继以未经验证的消息代填。
群组 checkpoint 的问答绑定 Project、群组、请求设备、一次性随机挑战、成员时期和
认证器摘要。可信适配器选择已核对且持有当前状态的不同设备；旧归档只能读取本地
已得缓存，不能签发回答。交接卡使用三分钟和一次使用的本地检查点窗口。
页的实际 MLS 成员必须等于发表时签过的读者和发送时当前授权的读者。
接收界面在同一检查内核对所选页与群组映射、当前读者、MLS 作者和原页段版本归属。
每条草稿可附一个至多 128 KiB 的文件。变更附件增加草稿修订，以拒绝旧的发表预览
和确认。附件使用独立的随机标识、AES-256-GCM 键和 nonce，验证 Project、请求号、
标识、文件名与大小。读者获准的 MLS 负载携带加密对象的描述和解密材料。本地
SQLCipher 保管待发与已得副本，并记录接收边注的本地页面。只有记录原接收页、当前
读者和独立当前检查点一致时才允许下载。明文直接写到用户选择的新文件。线格式
保留读取没有附件的先前消息。
原段文字仅在作者明确选入后随边注加密送出。选入绑定本地实际段落的 Project、页和
两种版本，出站时读取该版本的正文。重新定位不会选择新段落。改变选入状态使旧发表
预览失效。接收者保留经认证的来源锚点与明确选入的单段文本。
-/

/-! D45. New groups and joining devices request the OpenMLS private-message padding
block of 1024 bytes. A private message can add at most 1023 bytes of padding.
A relay still observes the outer group header, approximate length and delivery timing.
Reading the Project has no scheduled transport traffic. A page receipt records its local receiving page
and group in the same commit as the verified note. The desktop reads up to the latest 100
such receipts when the page is reopened. -/

/-! D46. The mailbox client accepts only private MLS application messages from
the shared log. An application for another reader group advances the scan without exposing it to the
selected page. The explicit membership exchange separately parses private MLS
Commit messages for the selected group and verifies the authorized owner before
merging. The format check precedes group mutation in both paths. -/

namespace Kasanagi.Group

structure State where
  scope : Nat
  epoch : Nat
  authenticator : Nat
  active : Bool
  deriving DecidableEq

structure Checkpoint where
  scope : Nat
  epoch : Nat
  authenticator : Nat
  independentlyVerified : Bool
  deriving DecidableEq

def canDisclose (state : State) (checkpoint : Option Checkpoint) : Bool :=
  match checkpoint with
  | none => false
  | some proof => state.active && proof.independentlyVerified &&
      decide (state.scope = proof.scope ∧ state.epoch = proof.epoch ∧
        state.authenticator = proof.authenticator)

theorem absent_checkpoint_holds_disclosure (state : State) :
    canDisclose state none = false := rfl

theorem an_earlier_epoch_holds_disclosure (state : State) (proof : Checkpoint)
    (earlier : state.epoch < proof.epoch) : canDisclose state (some proof) = false := by
  simp [canDisclose, Nat.ne_of_lt earlier]

theorem a_verified_current_reader_can_disclose (scope epoch authenticator : Nat) :
    canDisclose ⟨scope, epoch, authenticator, true⟩
      (some ⟨scope, epoch, authenticator, true⟩) = true := by
  simp [canDisclose]

/-!
§11–14。拒绝群组或 Project 不符、未授权变更、重复或超界的线消息以及缺独立证据
的恢复披露。消息、待发状态、成员变化和上游 OpenMLS provider 的不透明状态在
同一个受 LocalProjectTrust 保护的 SQLCipher 事务持久化。重复发送使用同一个
请求键和密文，实际 transport 对该请求键和完全相同的密文做幂等处理。OpenMLS
实现 RFC 9420 及签名内容验证，使用 libcrux 提供原语。群组和 Project 的随机标识
用于作用域，密文、成员键和恢复证据遵循各自权限。锁文件记录依赖版本。

§15–17。`cargo test --locked -p kasanagi --lib group::` 检查序列化密文的出入、
成员变更、幂等、再打开及拒绝。Lean 建模检查点与群组状态相等的拒绝条件；具体
密码学、独立检查点的认证及网络时序由对应实现与端到端验收验证。
-/

end Kasanagi.Group
