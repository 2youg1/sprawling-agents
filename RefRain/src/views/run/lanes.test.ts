// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Seq, TimeMs, type Call, type Note, type Turn } from "../../wire";
import { OVERSCAN, callsOf, stretchesOf, windowOf } from "./lanes";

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

function waiting(at: number, answered?: number): Note {
  return {
    waiting: {
      at: Seq.make(at),
      t: TimeMs.make(at),
      answered: answered === undefined ? null : TimeMs.make(answered),
    },
  };
}

describe("the time lens", () => {
  test("a city answer ends a measured wait even before the next event in the run", () => {
    const old = turn(1, 1, [call(2, 2, 3)], [waiting(4)]);
    const timeline = [
      { share: "model", turn: 1, from: 1, to: 2 },
      { share: "tool", turn: 1, from: 2, to: 3 },
      { share: "model", turn: 1, from: 3, to: 4 },
    ] as const;
    expect(stretchesOf([old], 9, "person")).toEqual([
      ...timeline,
      { share: "person", turn: 1, from: 4, to: 9 },
    ]);
    const paired = { ...old, notes: [waiting(4, 6)] };
    expect(stretchesOf([paired], 9, "person")).toEqual([
      ...timeline,
      { share: "person", turn: 1, from: 4, to: 6 },
      { share: "model", turn: 1, from: 6, to: 9 },
    ]);
  });

  test("work between approvals survives and overlapping waits count once", () => {
    const tasks = turn(
      1,
      1,
      [call(5, 5, 7), call(14, 14, 16)],
      [waiting(2, 4), waiting(8, 11), waiting(10, 12), waiting(12, 12)],
    );
    expect(stretchesOf([tasks], 15, null)).toEqual([
      { share: "model", turn: 1, from: 1, to: 2 },
      { share: "person", turn: 1, from: 2, to: 4 },
      { share: "model", turn: 1, from: 4, to: 5 },
      { share: "tool", turn: 1, from: 5, to: 7 },
      { share: "model", turn: 1, from: 7, to: 8 },
      { share: "person", turn: 1, from: 8, to: 12 },
      { share: "model", turn: 1, from: 12, to: 14 },
      { share: "tool", turn: 1, from: 14, to: 15 },
    ]);
  });

  test("the live tail fills an unmeasured turn without erasing a recorded call", () => {
    expect(stretchesOf([turn(1, 2, [])], 8, "tool")).toEqual([
      { share: "tool", turn: 1, from: 2, to: 8 },
    ]);
    expect(stretchesOf([turn(1, 2, [call(4, 4)])], 8, "tool")).toEqual([
      { share: "model", turn: 1, from: 2, to: 4 },
      { share: "tool", turn: 1, from: 4, to: 8 },
    ]);
  });

  test("clock skew cannot make a completed turn longer than the available time", () => {
    expect(stretchesOf([turn(1, 2, [call(3, 12, 13)])], 8, null)).toEqual([
      { share: "model", turn: 1, from: 2, to: 8 },
    ]);
  });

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
