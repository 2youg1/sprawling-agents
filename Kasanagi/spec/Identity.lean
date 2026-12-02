-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Project 内的设备身份

§1 需求拆分。两位成员在 Project 中核对各自设备身份。任一成员在另一 Project
或另一设备生成独立密钥。同名、换设备或复制文本都不转移已有发表授权。此处规定
可信服务的项目身份和本地发表意图的签验。

§2 验收。新建两 Project，在其中一个再建第二个设备身份。生成的公钥彼此不同。
同一设备对同一发表意图签名再核验成功。原样重放到另一 Project、替换核验设备、
改动意图正文或换用途均失败。§16 的 Rust 测试使用实际生成的密钥。

§3 假设。生产的生成函数依赖系统供给的随机性。独立随机样本的碰撞概率由所选
算法决定。Lean 对签名完整性作条件证明，并用原意图可核验的构造排除全拒绝模型。

§4 当前范围。`Kasanagi/src/identity.rs` 在进程内持有设备私钥。Project Store
用加密数据库保存并重建当前设备。密钥持有人证明和发表授权分别由身份模块及
Project 服务承担。跨设备邀请、核对和恢复新鲜度由各自的边界处理。

§5 来源。`threat-model.md` 的 A05–A09 和 B23 规定身份的用途与核对边界。
B24–B25 规定发表、成员与授权的新鲜度边界。B31 规定恢复及保留边界。

§6 命名。`ScopedKey` 是 Rust 的 `ProjectPublicKey`。`SignedInput` 表示
密码库收到的待签材料。`Purpose.publishIntent` 对应 `PublishSignature` 的用途。

§7 责任边界。生成和密码运算留在可信端内。受信任的进程内 Rust 调用方可以为已有
Project 生成持有密钥的设备。公钥随 Project 绑定，外部协议没有创建身份的入口。
允许服务为当前 Project 的规范编码读取公钥字节。
-/

namespace Kasanagi.Identity

/-! §8 接口。`ProjectId::generate` 与 `ProjectDeviceKey::generate` 分别从
随机源取样。只有 crate 内的 Project 服务能创建 Project 标识。进程内调用方可创建
`ProjectDeviceKey` 并通过 `public_key` 取得绑定项目的核验键。
`ProjectPublicKey::fingerprint` 为可信本地核对生成可读指纹。人工核对结果由独立的
可信入口采纳。该方法仅提供比较材料。
`sign_publish_intent`、`verify_publish_intent` 只供同 crate 的可信服务使用。
业务层提供按值编码的意图和期望的作者公钥。仓库内部从加密数据库加载固定长度
的 Project 标识和设备种子，创建时新生成种子，任何公开接口都不返回种子。 -/

abbrev ProjectId := BitVec 256
abbrev VerificationKey := BitVec 256

structure ScopedKey where
  project : ProjectId
  key : VerificationKey
  deriving DecidableEq

inductive Purpose where
  | publishIntent
  | other
  deriving DecidableEq

structure SignedInput where
  project : ProjectId
  purpose : Purpose
  body : List UInt8
  deriving DecidableEq

structure Scheme (Signature : Type) where
  sign : VerificationKey → SignedInput → Signature
  verify : VerificationKey → SignedInput → Signature → Bool
  verifiesOnly : ∀ author verifier input claimed,
    verify verifier claimed (sign author input) = true ↔ author = verifier ∧ input = claimed

/-! §9 流程。持有本项目私钥的可信服务对已授权的发表意图签名。核验者先比对
预期 Project 和设备公钥的绑定，再在发表用途下核验加封的意图。 -/

def signPublishIntent {Signature : Type} (scheme : Scheme Signature)
    (author : ScopedKey) (body : List UInt8) : Signature :=
  scheme.sign author.key ⟨author.project, .publishIntent, body⟩

def verifyPublishIntent {Signature : Type} (scheme : Scheme Signature)
    (project : ProjectId) (verifier : ScopedKey) (body : List UInt8)
    (signature : Signature) : Bool :=
  decide (verifier.project = project) &&
    scheme.verify verifier.key ⟨project, .publishIntent, body⟩ signature

/-! §10 实现决策 D1。项目绑定和意图用途都属于待签材料。一个与域无关的签名
会在验签键重新标注时失去项目边界。携带类型化项目公钥并将项目与用途加入签名，
令两层边界各自成立。私钥由每次设备登记独立生成，公共字段中没有从同一设备根
派生的稳定标签。 -/

theorem verify_publish_intent_iff {Signature : Type} (scheme : Scheme Signature)
    (project : ProjectId) (author verifier : ScopedKey) (body claimed : List UInt8) :
    verifyPublishIntent scheme project verifier claimed (signPublishIntent scheme author body) =
      true ↔ verifier.project = project ∧ author.project = project ∧
      author.key = verifier.key ∧ body = claimed := by
  simp only [verifyPublishIntent, signPublishIntent, Bool.and_eq_true, decide_eq_true_eq,
    scheme.verifiesOnly, SignedInput.mk.injEq, true_and]
  constructor
  · rintro ⟨verifierProject, key, authorProject, content⟩
    exact ⟨verifierProject, authorProject, key, content⟩
  · rintro ⟨verifierProject, authorProject, key, content⟩
    exact ⟨verifierProject, key, authorProject, content⟩

def referenceScheme : Scheme (VerificationKey × SignedInput) where
  sign := Prod.mk
  verify := fun key input signed => decide (signed = (key, input))
  verifiesOnly := by intro author verifier input claimed; simp

theorem same_device_can_verify (author : ScopedKey) (body : List UInt8) :
    verifyPublishIntent referenceScheme author.project author body
      (signPublishIntent referenceScheme author body) = true :=
  (verify_publish_intent_iff referenceScheme author.project author author body body).2
    ⟨rfl, rfl, rfl, rfl⟩

/-! §11 边界。即使测试中把同一核验键的字节放到另一 Project，验签仍拒绝。
换用途及其他由前一个定理覆盖的变化在 Rust 中各有实际负例。 -/

theorem relabeled_public_key_rejects {Signature : Type} (scheme : Scheme Signature)
    (author : ScopedKey) (other : ProjectId) (body : List UInt8)
    (changed : author.project ≠ other) :
    verifyPublishIntent scheme other ⟨other, author.key⟩ body
      (signPublishIntent scheme author body) = false := by
  cases result : verifyPublishIntent scheme other ⟨other, author.key⟩ body
    (signPublishIntent scheme author body)
  · rfl
  · exact False.elim (changed ((verify_publish_intent_iff scheme other author _ body body).1 result).2.1)

theorem other_purpose_rejects {Signature : Type} (scheme : Scheme Signature)
    (author : ScopedKey) (body : List UInt8) :
    scheme.verify author.key ⟨author.project, .other, body⟩
      (signPublishIntent scheme author body) = false := by
  cases result : scheme.verify author.key ⟨author.project, .other, body⟩
    (signPublishIntent scheme author body)
  · rfl
  · have same := ((scheme.verifiesOnly _ _ _ _).1 result).2
    cases congrArg SignedInput.purpose same

/-!
§12 失败处理。`IdentityError` 公开报告项目标识生成、设备键生成与签名失败。
失败不生成身份或签名。核验失败按拒绝处理，不改变 Project 状态。

§13 依赖决策 D2。使用锁定的 `aws-lc-rs` 取得随机样本、生成 Ed25519 密钥、签名和
核验。已有密码库能直接产生进程内密钥，减少应用处理中间种子副本及另置签名库的
需要。采用可报告失败的 `try_sign`，供服务保留草稿和回报失败。未来通信协议及密钥
保管由其自身规格决定。

D3。设备核对沿用工作区的 BLAKE3。指纹使用 Project 和设备公钥作为输入，使可信
界面可逐字比较项目内的同一设备。公钥字节单独产生的指纹会丢失 Project 边界。

§14 固定值。Project 标识为 32 字节。Ed25519 公钥和签名分别为 32、64 字节。
发表意图签名字节依次为 `kasanagi:publish-intent:v1` 加一个零字节、32 字节的
Project 标识及完整意图编码。前两段长度恒定，终段由业务层作确定性编码。
本地核验指纹的 BLAKE3 输入依次为 `kasanagi:device-fingerprint:v1` 加一个零字节、
32 字节 Project 标识及 32 字节公钥。显示完整的小写十六进制摘要。

§15 影响面。签名只绑定本地发表意图。成员集合、作者资格及效果由 Project 服务
独立核对。改变签名格式要同时更新签发和验证端及其负例。

§16 验证。`lake build Kasanagi.spec.Identity` 检查模型及签名完整性的条件证明。
`cargo test -p kasanagi identity::` 使用实际随机身份核验正常签名和边界负例。
测试也验证同一 Project 下指纹可重现，换设备、换 Project 后指纹变化。跨设备的
成员核对和密钥存储属于后续实现。

§17 文档关系。`Kasanagi/Spec.lean` 规定该 crate 的调用边界。`threat-model.md`
中 A05、A06 与 B23 规定身份中的资产和信任边界。`Kasanagi/spec/ProjectStore.lean`
规定固定长度设备种子的加密存储与使用范围。
-/

end Kasanagi.Identity
