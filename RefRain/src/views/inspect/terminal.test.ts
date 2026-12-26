// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Tail } from "../../core/live_output";
import { Seq, TimeMs } from "../../wire";
import type { Call } from "../../wire";
import { printedOf } from "./terminal";

const TAIL: Tail = { out: "Compiling city\n", err: "warning: unused\n", cut: 3 };

function exec(outcome: Call["outcome"], output: Call["output"], answered: number | null): Call {
  return {
    tool: "exec",
    subject: null,
    arguments: { head: JSON.stringify({ command: "cargo nextest -p city" }), cut: 0 },
    outcome,
    at: Seq.make(41),
    output,
    called: TimeMs.make(1_000),
    answered: answered === null ? null : TimeMs.make(answered),
    timing: "measured",
    effect: "egress",
    render: "terminal",
  };
}

describe("the inspector's terminal", () => {
  test("a frozen command has no live output, invented finish time or exit status", () => {
    const waiting = exec("waiting", null, null);
    for (const render of ["terminal", "generic"] as const) {
      expect(printedOf({ ...waiting, render }, TAIL, true)).toMatchObject({
        ending: { kind: "unknown" },
        took: null,
        finished: null,
        live: false,
        out: "",
        err: "",
        cut: 0,
      });
    }
  });

  test("prints the live tail while the command runs", () => {
    expect(printedOf(exec("waiting", null, null), TAIL)).toEqual({
      line: "cargo nextest -p city",
      out: "Compiling city\n",
      err: "warning: unused\n",
      cut: 3,
      ending: { kind: "running" },
      took: null,
      finished: null,
      pinned: null,
      live: true,
      ceilings: [],
    });
  });
});
