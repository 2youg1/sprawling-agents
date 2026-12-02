-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

namespace Sprawling.Outside.Mailbox

/-! A native WebTransport CONNECT to `/kasanagi/mailbox/v1` needs an enabled
local mailbox configuration and no Origin header. The regular city remote
routes keep their existing authorization. A raw 32-byte capability in the
first data frame selects one mailbox for one subsequent put or get. No
identity or mailbox label is part of the URL, response, or logs.

D1. The durable queue stores opaque MLS ciphertext, expiry, request key,
and monotonically allocated server sequence. A single locked writer uses the
city's durable atomic replacement. Expiry excludes data from the delivery
view even if clean-up fails. A deadline-driven task prunes the stored copy
while the listener is open, including after a restart. Encrypted Project
authorization stays at the endpoints. The relay sees queue and traffic metadata.
-/

structure Record where
  sequence : Nat
  expires : Nat

def after (cursor now : Nat) (records : List Record) : Option Record :=
  records.find? (fun record => decide (cursor < record.sequence ∧ now < record.expires))

theorem after_is_greater_and_live (cursor now : Nat) (records : List Record) (record : Record)
    (found : after cursor now records = some record) : cursor < record.sequence ∧ now < record.expires := by
  have checked := List.find?_some found
  exact of_decide_eq_true checked

end Sprawling.Outside.Mailbox
