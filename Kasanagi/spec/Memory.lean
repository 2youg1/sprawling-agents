-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Personal memory import

A member copies one passage from a source they control. On the chosen Plan the
desktop holds the passage and the member's source label in a local preview. The
member confirms the exact passage and its initial audience, their Project device.
The encrypted Project stores a versioned paragraph and its import provenance in
one transaction. The original stays under the member's control.

The scenario covers private inputs in A3 and the source boundary B28 in
`threat-model.md`. `Kasanagi/src/project_store/memory.rs` validates and commits the
preview. The source label is a human attribution, and the importing device is the
verified Project identity. Import performs no network access. The source label
and passage are data and grant no authority. A confirmed paragraph follows the
normal Project authorization and source-provenance checks, including release,
reader changes, capability expiry and revocation.

`Kasanagi/src/stdio/tests.rs` checks that an Agent given the exact imported source
can read it through MCP and that another Project and a revoked grant cannot.
A discussion with an additional reader cannot receive a derived result from
the private passage. The production worker probe also refuses a second paragraph
in the same Project, even though the parent device can read it.
-/

namespace Kasanagi.Memory

structure Target where
  project : String
  plan : String
  owner : String
  deriving DecidableEq, Repr

structure Passage where
  sourceLabel : String
  text : String
  deriving DecidableEq, Repr

structure Preview where
  target : Target
  passage : Passage
  deriving DecidableEq, Repr

structure Record where
  target : Target
  passage : Passage
  readers : List String
  deriving DecidableEq, Repr

/- D1. A preview is local and holds only the selected text. The first committed
version is private to the approving Project device. Importing a file implicitly or
preserving its full path would give the Project data outside the reviewed passage. -/
def confirm (current : Target) (preview : Preview) (approved : Bool) : Option Record :=
  if approved && current == preview.target then
    some ⟨current, preview.passage, [current.owner]⟩
  else none

theorem cancel_leaves_no_import (current : Target) (preview : Preview) :
    confirm current preview false = none := by simp [confirm]

theorem different_target_cannot_import (current : Target) (preview : Preview)
    (different : current ≠ preview.target) : confirm current preview true = none := by
  simp [confirm, different]

theorem only_the_reviewed_passage_is_imported (current : Target) (preview : Preview)
    (approved : Bool) (record : Record) (saved : confirm current preview approved = some record) :
    record.passage = preview.passage ∧ record.readers = [current.owner] := by
  unfold confirm at saved
  split at saved
  · cases saved; exact ⟨rfl, rfl⟩
  · contradiction

end Kasanagi.Memory
