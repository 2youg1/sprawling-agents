// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { Schema } from "effect";

import { Turn } from "../../wire";
import { traceOf } from "./trace";

const turn = (number: number, calls: readonly object[]): Turn =>
  Schema.decodeUnknownSync(Turn)({
    number,
    calls: calls.map((call) => ({ called: number * 1000, timing: "measured", ...call })),
    notes: [],
    opened: number * 10,
    t: number * 1000,
    timing: "measured",
  });

describe("a run's turns read as a terminal record and a code column", () => {
  test("unfinished commands stop running when the run closes and keep their result unknown", () => {
    const calls = turn(3, [
      { at: 31, tool: "exec", outcome: "waiting" },
      { at: 32, tool: "exec", outcome: "answered", exit_code: 0 },
      { at: 33, tool: "edit", outcome: "waiting" },
    ]);
    expect(traceOf([calls]).entries[0]).toMatchObject({ ending: { kind: "running" } });
    const { entries } = traceOf([calls], true);
    expect(entries[0]).toMatchObject({ ending: { kind: "unknown" }, took: null });
    expect(entries[1]).toMatchObject({ ending: { kind: "code", code: 0 } });
    expect(entries[2]).toMatchObject({ outcome: "unknown" });
  });

  test("a no-newline marker is neither a line nor a step of either counter", () => {
    const diff =
      "@@ -1,1 +1,2 @@\n-end\n\\ No newline at end of file\n+end\n+tail\n\\ No newline at end of file\n";
    const output = { cut: 0, head: JSON.stringify({ path: "a.txt", diff }) };
    const marked = turn(3, [
      { at: 31, tool: "edit", outcome: "answered", arguments: { cut: 0, head: "{}" }, output },
    ]);
    expect(traceOf([marked]).files.flatMap((file) => file.hunks)).toEqual([
      {
        lines: [
          { sign: "removed", old: 1, new: null, text: "end" },
          { sign: "added", old: null, new: 1, text: "end" },
          { sign: "added", old: null, new: 2, text: "tail" },
        ],
      },
    ]);
  });
});
