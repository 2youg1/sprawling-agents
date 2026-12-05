// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, Seq, TimeMs, type Call } from "../../wire";
import { failureOf } from "./call_kind";

function call(render: Call["render"], args: object, said: object | null, cut = 0): Call {
  return {
    tool: "anything",
    subject: "send",
    arguments: { head: JSON.stringify(args, null, 2), cut },
    output: said === null ? null : { head: JSON.stringify(said), cut: 0 },
    outcome: said === null ? "waiting" : "answered",
    at: Seq.make(9),
    called: TimeMs.make(1000),
    answered: said === null ? null : TimeMs.make(1200),
    timing: "measured",
    effect: render === "delegate" ? "spawn" : { write: { domain: Address.make("lab/potter") } },
    render,
  };
}

describe("why a failed call failed", () => {
  const failed = (head: string | null, cut = 0): Call => ({
    ...call("generic", { path: "crates/nowhere" }, {}),
    outcome: "failed",
    output: head === null ? null : { head, cut },
  });

  test("a tool's own words give their first line that says anything, and silence gives nothing", () => {
    expect(failureOf(failed("\n  upstream answered 503\nretry later"))).toEqual({
      kind: "said",
      text: "upstream answered 503",
    });
    expect(failureOf(failed(`${"x".repeat(159)}  ${"y".repeat(400)}`))).toEqual({
      kind: "said",
      text: `${"x".repeat(159)}\u2026`,
    });
    expect(failureOf(failed(""))).toEqual({ kind: "silent" });
    expect(failureOf(failed(null))).toEqual({ kind: "silent" });
  });
});
