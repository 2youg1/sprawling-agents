// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";

import { GitOid, RunId, Seq, TimeMs, type Turn } from "../wire";
import { bracketOf, lastCheckpointIn } from "./checkpoints";

test("a checkpoint before the first model call does not hide a later one in that turn", () => {
  const base = GitOid.make("a".repeat(40));
  const head = GitOid.make("b".repeat(40));
  const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
  const first: Turn = {
    number: 1,
    opened: Seq.make(2),
    t: TimeMs.make(2),
    timing: "measured",
    calls: [],
    notes: [
      { checkpointed: { at: Seq.make(1), oid: base } },
      { checkpointed: { at: Seq.make(4), oid: head } },
    ],
  };
  const turns = [first, { ...first, number: 2, opened: Seq.make(5), notes: [] }];
  expect(lastCheckpointIn([first])).toBe(head);
  expect(lastCheckpointIn(turns)).toBe(head);
  expect(bracketOf({ run, turns, opened_at: base }, Seq.make(3))).toEqual({ base, head });
  expect(lastCheckpointIn([])).toBeNull();
});
