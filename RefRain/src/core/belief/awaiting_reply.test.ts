// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "../store";

import { createBelief } from "../belief";
import type { EventKind, EventRecord } from "../../wire";
import { B3Hash, RunId, Seq, TimeMs } from "../../wire";

const ONE = RunId.make("11111111-1111-4111-8111-111111111111");

function event(
  run: RunId,
  at: number,
  kind: EventKind,
  data: Record<string, unknown>,
): EventRecord {
  return {
    run,
    seq: Seq.make(at),
    kind,
    t: TimeMs.make(at),
    who: "hall/mayor",
    prev: B3Hash.make("0".repeat(64)),
    v: 1,
    data,
  };
}

function started(run: RunId, at: number): EventRecord {
  return event(run, at, "run_started", { task: "write the report" });
}

describe("a run waiting for a reply", () => {
  test("a start this build cannot read names the field and states no wait", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    expect(
      store.apply(event(ONE, 2, "signal_wait_started", { on: "lab/west", signal: "r-s1" })),
    ).toBe("signal_wait_started.deadline_ms");
    expect(get(store.belief).runs[ONE]?.doing).toEqual({ kind: "thinking" });
  });
});
