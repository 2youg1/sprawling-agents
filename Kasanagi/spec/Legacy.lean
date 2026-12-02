-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

namespace Kasanagi.Legacy

/-! A9. The standalone tagged build `v0.0.1-Pre-alpha-260913` writes authenticated
`KSNB` version 4 archives of endpoint keys and verified stream heads. The
separate relay directory contains message bodies. A read-only import matches
a full verified inbound lane to the owner-selected archive head. The old
genesis ML-DSA-87 proof binds a stream commitment. Its payload and subsequent
deniable proofs are represented as a legacy copy, without a Project author.
The local Project stages selected records and never creates a publication.
D1. The archive alone and the old command's JSON report both lack a complete
verified body. Their use as standalone import sources would lose the evidence
that binds each body to the preserved stream. -/

structure Destination where
  project : Nat
  page : Nat
  deriving DecidableEq

structure Receipt where
  project : Nat
  sourceVersion : Nat
  deriving DecidableEq

def stage (authorized verified : Bool) (receipt : Receipt) (prior : List Receipt) : List Receipt :=
  if authorized && verified && !prior.contains receipt then receipt :: prior else prior

theorem refuses_unverified (authorized : Bool) (receipt : Receipt) (prior : List Receipt) :
    stage authorized false receipt prior = prior := by simp [stage]

theorem refuses_unauthorized (verified : Bool) (receipt : Receipt) (prior : List Receipt) :
    stage false verified receipt prior = prior := by simp [stage]

theorem retry_is_idempotent (receipt : Receipt) (prior : List Receipt) :
    stage true true receipt (stage true true receipt prior) = stage true true receipt prior := by
  by_cases already : receipt ∈ prior
  · simp [stage, already]
  · simp [stage, already]

end Kasanagi.Legacy
