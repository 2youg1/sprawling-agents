-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-! # Project ciphertext mailbox

D41. Opening a local Project has no transport side effect. An explicit delivery or receive
opens the configured HTTPS origin's WebTransport route `/kasanagi/mailbox/v1`. A Project
mailbox capability authenticates inside TLS. It is supplied separately from the origin.
The server sees connection times, client addresses, volume and its mailbox activity.
Only an independently current endpoint may stage and dispatch a signed publication.

D42. Each stream uses the city's data framing (kind 0, four-byte network-order length).
After a 32-byte secret and one-byte acceptance, a submit (1) carries the 16-byte local
request key and one private MLS message. Reusing a request for different bytes conflicts.
A fetch (2) carries an eight-byte exclusive cursor. A successful fetch returns status
zero, a strictly greater cursor, a request key and a bounded ciphertext. Status 3 ends the
current listing. Invalid frames, transport failure, denial and unknown results are errors.
The endpoint commits a received cursor only after local processing of an eligible note.
Retries use the saved ciphertext and request key. A relay acknowledgement records
ciphertext custody.

D43. A receive action may advance over up to eight bounded, syntactically valid MLS
private application messages addressed to other reader groups. They are neither
decrypted nor recorded as received notes. Invalid encoding, framing, cursor and record
kind always fail. Cursor progress is local to the selected reader group, HTTPS origin,
mailbox capability and certificate trust selection. The fresh checkpoint remains a
precondition for any eligible note to enter the Project store.

D44. After checking the current page, group and independently authenticated checkpoint,
an unread private application with an earlier epoch advances the desktop cursor without
opening or storing its contents. A future epoch waits for its membership update and keeps
the cursor. An eligible current record is authenticated and committed before advancing.

The TLS peer uses the platform's trust roots or a configured certificate digest. The local
application can read a cached page and write a draft while an endpoint is unavailable.
Starting a desktop transfer consumes its pending checkpoint exchange even if the operation
fails. The desktop reports the failed action and a fresh exchange needed for retry in a
coded TOML diagnostic. Network diagnostics identify only the validated HTTPS origin.
Mailbox credentials, certificate digests and checkpoint card contents stay out of diagnostics.
-/

namespace Kasanagi.Relay

def resume (sameMailbox sameGroup : Bool) (cursor : Nat) : Nat :=
  if sameMailbox && sameGroup then cursor else 0

theorem different_mailbox_restarts (sameGroup : Bool) (cursor : Nat) :
    resume false sameGroup cursor = 0 := rfl

theorem different_group_restarts (sameMailbox : Bool) (cursor : Nat) :
    resume sameMailbox false cursor = 0 := by simp [resume]

def skipObsolete (currentProof : Bool) (currentEpoch recordEpoch : Nat) : Bool :=
  currentProof && decide (recordEpoch < currentEpoch)

theorem obsolete_requires_current_proof (currentEpoch recordEpoch : Nat) :
    skipObsolete false currentEpoch recordEpoch = false := rfl

theorem cannot_skip_a_current_or_future_record {currentEpoch recordEpoch : Nat}
    (ordered : currentEpoch ≤ recordEpoch) :
    skipObsolete true currentEpoch recordEpoch = false := by
  simp [skipObsolete, Nat.not_lt.mpr ordered]

def advance (after received : Nat) : Option Nat :=
  if after < received then some received else none

theorem next_cursor_is_later {after received next : Nat}
    (h : advance after received = some next) : after < next := by
  unfold advance at h
  split at h <;> simp_all

end Kasanagi.Relay
