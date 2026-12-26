// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "../store";

import { bandsOf, FIRST, resultsOf } from "../results";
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

const NOW = 7_200_000;

describe("the result that survives a reconnect", () => {
  test("a lost process has one result at freeze time, even after a later note", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    const end = {
      ...event(ONE, 4, "run_frozen", { completion: "cancelled", cause: "process_died" }),
      t: TimeMs.make(NOW - 1_000),
    };
    store.apply(end);
    store.apply(end);
    store.apply(event(ONE, 9, "pr_opened", { branch: "review" }));
    const fresh = createBelief(() => 0);
    const city = {
      active: 0,
      buildings: [],
      frozen: 1,
      halted: [],
      pursuits: [],
      runs: [
        {
          run: ONE,
          who: "hall/mayor",
          frozen: true,
          started: TimeMs.make(1),
          last_seq: Seq.make(9),
          last_kind: "pr_opened",
          completion: "cancelled",
          outcome: { at: end.t, seq: end.seq, cause: "process_died", failed: false },
        },
      ],
    } as const;
    fresh.adoptCity(Seq.make(9), city);
    function result(of: typeof store) {
      const groups = resultsOf(Object.values(get(of.belief).runs), FIRST);
      const rows = groups.flatMap((group) => group.first);
      return [
        groups.filter((group) => group.total > 0).map((group) => group.outcome),
        rows.length,
        bandsOf(rows, NOW)[0]?.recency,
        rows[0]?.outcome?.seq,
      ];
    }
    expect(result(store)).toEqual([["interrupted"], 1, "minutes", end.seq]);
    expect(result(fresh)).toEqual(result(store));
    const missed = createBelief(() => 0);
    missed.apply(event(ONE, 9, "pr_opened", { branch: "review" }));
    missed.adoptCity(Seq.make(9), city);
    expect(result(missed)).toEqual(result(fresh));
    expect(get(missed.belief).live).toEqual([]);
    expect(get(missed.belief).cancelled).toBe(0);
    store.adoptCity(Seq.make(9), city);
    expect(result(store)).toEqual(result(fresh));
  });

  test("a cancellation with no cause stays quiet and an explicit failure is visible", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    store.apply(event(ONE, 2, "run_frozen", { completion: "cancelled" }));
    const outcomes = () =>
      resultsOf(Object.values(get(store.belief).runs), FIRST)
        .filter((group) => group.total > 0)
        .map((group) => group.outcome);
    expect(outcomes()).toEqual([]);
    const two = RunId.make("22222222-2222-4222-8222-222222222222");
    store.apply(started(two, 3));
    store.apply(
      event(two, 4, "run_frozen", { completion: "cancelled", failure: { code: "E_TIMEOUT" } }),
    );
    expect(outcomes()).toEqual(["failed"]);
  });

  test("pending approval is dated from the question and leaves when it is resolved", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    store.apply({
      ...event(ONE, 2, "approval_requested", { action_desc: "write" }),
      t: TimeMs.make(NOW - 1000),
    });
    const visible = () =>
      resultsOf(Object.values(get(store.belief).runs), FIRST).flatMap((group) => group.first);
    expect(bandsOf(visible(), NOW)[0]?.recency).toBe("minutes");
    store.apply(event(ONE, 3, "approval_resolved", {}));
    expect(visible()).toEqual([]);
  });
});
