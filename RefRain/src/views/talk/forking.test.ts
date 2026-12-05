// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { RoundsAnswer, Turn } from "../../wire";
import { RunId, Seq, TimeMs } from "../../wire";
import { motherName, roundsThrough } from "./forking";

describe("how the divider names the mother run", () => {
  test("by the first sentence of its task, in either script", () => {
    expect(motherName("Measure the latency. Then write it down.")).toBe("Measure the latency.");
    expect(motherName("测五次延迟。然后记下来。")).toBe("测五次延迟。");
    expect(motherName("  fix the parser\nand its tests")).toBe("fix the parser");
  });
});

test("a branch exposes only inherited turns, calls and notes without changing the mother", () => {
  const turn: Turn = {
    calls: [12, 18].map((at) => ({
      at: Seq.make(at),
      called: TimeMs.make(at),
      tool: "read",
      outcome: "answered",
      timing: "measured",
    })),
    notes: [14, 19].map((at) => ({ discarded: { at: Seq.make(at), count: 1 } })),
    number: 1,
    opened: Seq.make(10),
    t: TimeMs.make(10),
    timing: "measured",
    said: "inherited",
  };
  const mother: RoundsAnswer = {
    run: RunId.make("0199c0de-1a2b-4c3d-8e4f-5a6b7c8d9e0f"),
    turns: [turn, { ...turn, opened: Seq.make(20), said: "later" }],
  };
  const inherited = roundsThrough(mother, Seq.make(14));
  expect(inherited.turns.map((each) => each.said)).toEqual(["inherited"]);
  expect(inherited.turns[0]?.calls.map((call) => call.at)).toEqual([Seq.make(12)]);
  expect(inherited.turns[0]?.notes).toEqual([{ discarded: { at: Seq.make(14), count: 1 } }]);
  expect(roundsThrough(mother, Seq.make(9)).turns).toEqual([]);
  expect(roundsThrough(mother, null)).toBe(mother);
  expect(mother.turns).toHaveLength(2);
  expect(mother.turns[0]?.calls).toHaveLength(2);
});
