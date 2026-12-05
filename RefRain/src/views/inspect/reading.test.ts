// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { GitOid, RunId, Seq, TimeMs } from "../../wire";
import type { RoundsAnswer } from "../../wire";
import { bracketOf } from "../checkpoints";

const RUN = RunId.make("0199c0de-0000-4000-8000-000000000001");

describe("the checkpoints around a call", () => {
  const OPENED = GitOid.make("0".repeat(40));
  const FIRST = GitOid.make("1".repeat(40));
  const SECOND = GitOid.make("2".repeat(40));
  const rounds: RoundsAnswer = {
    run: RUN,
    opened_at: OPENED,
    turns: [
      {
        calls: [],
        notes: [{ checkpointed: { at: Seq.make(10), oid: FIRST } }],
        number: 1,
        opened: Seq.make(0),
        t: TimeMs.make(0),
        timing: "measured",
      },
      {
        calls: [],
        notes: [{ checkpointed: { at: Seq.make(20), oid: SECOND } }],
        number: 2,
        opened: Seq.make(11),
        t: TimeMs.make(0),
        timing: "measured",
      },
    ],
  };

  test("are the newest one before it, or the opening tree, and the first one after it", () => {
    expect([
      bracketOf(rounds, Seq.make(5)),
      bracketOf(rounds, Seq.make(15)),
      bracketOf(rounds, Seq.make(25)),
    ]).toEqual([
      { base: OPENED, head: FIRST },
      { base: FIRST, head: SECOND },
      { base: SECOND, head: null },
    ]);
  });
});
