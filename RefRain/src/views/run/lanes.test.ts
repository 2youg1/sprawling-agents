// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Seq, TimeMs, type Call, type Note, type Turn } from "../../wire";
import { OVERSCAN, callsOf, windowOf } from "./lanes";

function call(n: number, called = 0, answered: number | null = null): Call {
  return {
    tool: "read",
    subject: `f${String(n)}`,
    arguments: null,
    outcome: answered === null ? "waiting" : "answered",
    at: Seq.make(n),
    output: null,
    called: TimeMs.make(called),
    answered: answered === null ? null : TimeMs.make(answered),
    timing: "measured",
  };
}

function turn(
  number: number,
  t: number,
  calls: readonly Call[],
  notes: readonly Note[] = [],
): Turn {
  return { calls, notes, number, opened: Seq.make(number), t: TimeMs.make(t), timing: "measured" };
}

describe("the time lens", () => {
  test("a call list of ten thousand rows draws only the rows in view", () => {
    const turns = Array.from({ length: 100 }, (_, n) =>
      turn(
        n + 1,
        n,
        Array.from({ length: 100 }, (_, c) => call(c)),
      ),
    );
    const total = callsOf(turns).length;
    expect(total).toBe(10_000);
    const rows = windowOf(total, 28, 5_000 * 28, 560);
    expect(rows).toEqual({ first: 5_000 - OVERSCAN, end: 5_020 + OVERSCAN });
    expect(windowOf(total, 28, 0, 560)).toEqual({ first: 0, end: 20 + OVERSCAN });
  });
});
