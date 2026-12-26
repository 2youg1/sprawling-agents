// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Seq, TimeMs, type Note, type Turn } from "../../wire";
import { silentRun, silentTurn } from "./silence";

function turn(stopped: string | null, notes: readonly Note[] = []): Turn {
  return {
    calls: [],
    notes,
    number: 1,
    opened: Seq.make(1),
    t: TimeMs.make(1),
    timing: "measured",
    said: null,
    stopped,
  };
}

describe("when the thread says the model said nothing", () => {
  test("a wordless run that already called a tool is not an empty message to send again", () => {
    const called = {
      at: Seq.make(2),
      called: TimeMs.make(2),
      tool: "exec",
      timing: "measured",
    } as const;
    for (const outcome of ["waiting", "answered", "failed"] as const) {
      const spoke = { ...turn(null), calls: [{ ...called, outcome }] };
      expect(silentRun([spoke, turn(null)], "frozen")).toBe(false);
    }
    expect(silentRun([turn(null)], "frozen")).toBe(true);
  });

  test("not while the first token is awaited or the reply is streaming", () => {
    expect(silentTurn(turn(null), "live")).toBe(false);
    expect(silentRun([turn(null)], "live")).toBe(false);
  });
});
