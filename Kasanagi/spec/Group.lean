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
待送密文核对当前时期。见证设备必须通过独立设备状态检查，签名答复经本地验证，
归档和中继不能代签。
群组 checkpoint 的问答绑定 Project、群组、请求设备、一次性随机挑战、成员时期和
认证器摘要。D47。创组或接受 Welcome 时钉住群组唯一的 MLS 拥有者。其他读者只接受
该拥有者的答复，因为只有该设备可以提交成员时期。拥有者用另一位仍活跃的读者验证
它独立持有的当前时期。两台滞后的非拥有者不能相互证明当前授权。拥有者无法联系时，
其他读者保留已有合法缓存，暂缓新密文处理和披露。旧归档不能签发答复。交接卡使用
三分钟和一次使用的本地检查点窗口。尚未过期的答复只证明签名时的时期，本模型不以
该答复代替后续成员更新。
用掉一次性检查点后，传输失败的桌面提示给出稳定错误码、失败操作和重新交换
检查点的步骤。网络操作只显示已校验的中继来源（协议、主机和端口）。邮箱凭据、
检查点卡片和传输正文始终留在诊断之外。
页的实际 MLS 成员必须等于发表时签过的读者和发送时当前授权的读者。
接收界面在同一检查内核对所选页与群组映射、当前读者、MLS 作者和原页段版本归属。
每条草稿可附一个至多 128 KiB 的文件。变更附件增加草稿修订，以拒绝旧的发表预览
和确认。附件使用独立的随机标识、AES-256-GCM 键和 nonce，验证 Project、请求号、
标识、文件名与大小。读者获准的 MLS 负载携带加密对象的描述和解密材料。本地
SQLCipher 保管待发与已得副本，并记录接收边注的本地页面。只有记录原接收页、当前
读者和独立当前检查点一致时才允许下载。桌面在目标目录创建私有临时文件（Unix 权限
0600），写完并同步后才将文件安装到用户选择的空闲路径。失败时保留原有目标，允许
重新核验后再次保存。线格式保留读取没有附件的先前消息。
原段文字仅在作者明确选入后随边注加密送出。选入绑定本地实际段落的 Project、页和
两种版本，出站时读取该版本的正文。重新定位不会选择新段落。改变选入状态使旧发表
预览失效。接收者保留经认证的来源锚点与明确选入的单段文本。
正文须有 1 至 65,486 个 UTF-8 字节，为 64 KiB 扣除 50 字节的边注头。
完整负载计入选入的段落、附件和所有长度字段，并为 MLS 封装和填充保留空间。
发表与编码使用同一布局校验。
-/

/-! D45. New groups and joining devices request the OpenMLS private-message padding
block of 1024 bytes. A private message can add at most 1023 bytes of padding.
A relay still observes the outer group header, approximate length and delivery timing.
Reading the Project has no scheduled transport traffic. A page receipt records its local receiving page
and group in the same commit as the verified note. The desktop reads up to the latest 100
such receipts when the page is reopened. -/

/-! D46. The mailbox client accepts only private MLS application messages from
the shared log. An application for another reader group advances the scan without
exposing it to the selected page. The explicit membership exchange parses private MLS
Commit messages for the selected group and verifies the authorized owner before
merging. The format check precedes group mutation in both paths. -/

/-! D48. The owner stores the already-encrypted Welcome at the same commit as its
MLS state, the consumed KeyPackage and the exact corresponding Commit. Recovery
requires the current trusted local owner and the named verified active reader at
the same group epoch. It returns the original bytes, without a new membership
operation or an owner handle. Requiring an independent witness for this read would
block first admission before the reader receives the Welcome. An epoch advance
ends recovery of the earlier pair. Removal clears the stored Welcome. Cache-only
and stale restored files cannot use this path. -/

namespace Kasanagi.Group

/-! 页面创建本地读者群或接受已验证的 Welcome 时，同一可信事务保留页面的准备路径。
可信重新打开通过该路径继续原来的群组设置。准备路径不能发送、下载或改变页的读者。
当当前页读者集合与 MLS 成员相等并明确附加时，解除准备状态。 -/

structure State where
  scope : Nat
  epoch : Nat
  authenticator : Nat
  active : Bool
  owner : Nat
  requester : Nat
  deriving DecidableEq

structure Checkpoint where
  scope : Nat
  epoch : Nat
  authenticator : Nat
  independentlyVerified : Bool
  witness : Nat
  deriving DecidableEq

def eligibleWitness (owner requester witness : Nat) : Bool :=
  decide (requester ≠ witness ∧ (requester = owner ∨ witness = owner))

def canDisclose (state : State) (checkpoint : Option Checkpoint) : Bool :=
  match checkpoint with
  | none => false
  | some proof => state.active && proof.independentlyVerified &&
      eligibleWitness state.owner state.requester proof.witness &&
      decide (state.scope = proof.scope ∧ state.epoch = proof.epoch ∧
        state.authenticator = proof.authenticator)

theorem absent_checkpoint_holds_disclosure (state : State) :
    canDisclose state none = false := rfl

theorem an_earlier_epoch_holds_disclosure (state : State) (proof : Checkpoint)
    (earlier : state.epoch < proof.epoch) : canDisclose state (some proof) = false := by
  simp [canDisclose, Nat.ne_of_lt earlier]

theorem two_non_owners_cannot_attest (state : State) (proof : Checkpoint)
    (requester : state.requester ≠ state.owner) (witness : proof.witness ≠ state.owner) :
    canDisclose state (some proof) = false := by
  simp [canDisclose, eligibleWitness, requester, witness]

theorem a_verified_current_reader_can_disclose (scope epoch authenticator : Nat) :
    canDisclose ⟨scope, epoch, authenticator, true, 0, 1⟩
      (some ⟨scope, epoch, authenticator, true, 0⟩) = true := by
  simp [canDisclose, eligibleWitness]

/-! 恢复创建时的本地管理权要求当前可信本地锚点、当前设备是活跃群组的拥有者和
唯一叶节点、且时期仍为零。该恢复不产生群组检查点，也不授权披露。 -/
def canResumeInitialOwner (state : State) (currentLocalAnchor soleReader : Bool) : Bool :=
  state.active && currentLocalAnchor && soleReader &&
    decide (state.requester = state.owner ∧ state.epoch = 0)

theorem a_trusted_initial_owner_can_resume (scope authenticator device : Nat) :
    canResumeInitialOwner ⟨scope, 0, authenticator, true, device, device⟩ true true = true := by
  simp [canResumeInitialOwner]

theorem an_advanced_epoch_requires_the_peer_path (state : State) (advanced : state.epoch ≠ 0) :
    canResumeInitialOwner state true true = false := by
  simp [canResumeInitialOwner, advanced]

theorem absent_local_trust_holds_owner_recovery (state : State) :
    canResumeInitialOwner state false true = false := by
  simp [canResumeInitialOwner]

def canRecoverAdmission (state : State) (recordedEpoch : Nat) (trusted activeRecipient : Bool) : Bool :=
  state.active && trusted && activeRecipient &&
    decide (state.requester = state.owner ∧ state.epoch = recordedEpoch)

theorem an_obsolete_admission_cannot_be_recovered (state : State) (recordedEpoch : Nat)
    (obsolete : recordedEpoch < state.epoch) : canRecoverAdmission state recordedEpoch true true = false := by
  simp [canRecoverAdmission, Ne.symm (Nat.ne_of_lt obsolete)]

/-! 读者被移出后可通过新的 KeyPackage 加回同一群组。替换旧 MLS 状态前，OpenMLS
先验证 Welcome，可信 Project 核对接收设备的身份和此前确认的群组拥有者，且新时期必须严格晚于已存时期。
更新与 KeyPackage 消费在同一事务中完成。页面绑定和已合法缓存的边注保留。Welcome
不会成为用于新密文的当前检查点，恢复的旧副本也不带来现时权限。 -/
def canReplaceFromWelcome (stored : State) (welcomeScope welcomeOwner welcomeEpoch : Nat)
    (verifiedWelcome currentProject sameDevice : Bool) : Bool :=
  verifiedWelcome && currentProject && sameDevice &&
    decide (welcomeScope = stored.scope ∧ welcomeOwner = stored.owner ∧ stored.epoch < welcomeEpoch)

theorem an_earlier_or_equal_welcome_cannot_replace (stored : State) (incoming : Nat)
    (old : incoming ≤ stored.epoch) :
    canReplaceFromWelcome stored stored.scope stored.owner incoming true true true = false := by
  simp [canReplaceFromWelcome, Nat.not_lt_of_ge old]

theorem a_different_owner_cannot_replace (stored : State) (other epoch : Nat)
    (wrong : other ≠ stored.owner) :
    canReplaceFromWelcome stored stored.scope other epoch true true true = false := by
  simp [canReplaceFromWelcome, wrong]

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
