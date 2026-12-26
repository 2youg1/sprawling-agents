// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, Seq, TimeMs, type Call, type Timing } from "../../wire";
import { say } from "../../core/lang";
import { kindOf } from "./call_kind";
import { callVerdict, type CallVerdict } from "./call_line";
import { rhythmOf } from "./rhythm";
import { callTime } from "./timing";

function call(
  outcome: Call["outcome"],
  called: number,
  answered: number | null,
  timing: Timing = "measured",
): Call {
  return {
    tool: "exec",
    subject: "just check",
    outcome,
    at: Seq.make(7),
    called: TimeMs.make(called),
    answered: answered === null ? null : TimeMs.make(answered),
    timing,
  };
}

describe("a figure is a difference of two measured moments, or nothing", () => {
  test("a frozen run has no clock for a call with no answer", () => {
    expect(callTime(call("waiting", 10_000, null), 14_700, true)).toEqual({ kind: "unmeasured" });
    expect(callTime(call("answered", 10_000, 11_200), 14_700, true)).toEqual({
      kind: "landed",
      took: { unit: "ms", n: 1_200 },
    });
  });

  test("a delivery record cannot confirm an unanswered signal after closure", () => {
    const signal: Call = {
      ...call("waiting", 10_000, null),
      tool: "signal",
      render: "signal",
      landing: "delivered",
    };
    const delivered: CallVerdict = { tone: "quiet", text: say("zh", "talk_landed_delivered") };
    expect(callVerdict(signal, false, "zh")).toEqual(delivered);
    expect(callVerdict(signal, true, "zh")).toEqual({
      tone: "alert",
      text: say("zh", "talk_call_unknown"),
    });
    expect(callVerdict({ ...signal, outcome: "answered" }, true, "zh")).toEqual(delivered);
    expect(callVerdict({ ...signal, outcome: "failed" }, true, "zh")).toBeNull();
  });

  test("a running call counts from its own moment, and only past a second", () => {
    expect(callTime(call("waiting", 10_000, null), 10_900)).toEqual({ kind: "starting" });
    expect(callTime(call("waiting", 10_000, null), 14_700)).toEqual({ kind: "running", ms: 4_700 });
    expect(callTime(call("waiting", 10_000, null), 9_000)).toEqual({ kind: "starting" });
    expect(callTime(call("waiting", 10_000, null, "unmeasured"), 14_700)).toEqual({
      kind: "starting",
    });
  });
});

describe("a tool line is named by what the tool was registered as", () => {
  const plain = call("answered", 0, 1);

  test("the drawing intent first, then the boundary, then the tool's own name", () => {
    expect(kindOf({ ...plain, render: "terminal", effect: "read" })).toEqual({
      kind: "registered",
      word: "talk_kind_exec",
    });
    expect(kindOf({ ...plain, render: { diff: { locations: [] } } })).toEqual({
      kind: "registered",
      word: "talk_kind_edit",
    });
    expect(
      kindOf({ ...plain, render: "generic", effect: { write: { domain: Address.make("lab") } } }),
    ).toEqual({
      kind: "registered",
      word: "talk_kind_write",
    });
    expect(kindOf({ ...plain, effect: { connector: { label: "github" } } })).toEqual({
      kind: "registered",
      word: "talk_kind_connector",
    });
    expect(kindOf({ ...plain, tool: "plan", effect: null, render: null })).toEqual({
      kind: "unregistered",
      tool: "plan",
    });
  });
});

describe("the rhythm a reply arrived in", () => {
  test("each slice carries its share of the busiest, and a stall is an empty slice", () => {
    const shape = rhythmOf([
      { at: 0, length: 0 },
      { at: 10, length: 40 },
      { at: 20, length: 60 },
      { at: 200, length: 80 },
    ]);
    expect(shape?.length).toBe(20);
    expect(shape?.[1]).toBe(1);
    expect(shape?.[2]).toBe(0.5);
    expect(shape?.slice(3, 19).every((each) => each === 0)).toBe(true);
    expect(shape?.[19]).toBe(0.5);
  });
});
