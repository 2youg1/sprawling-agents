// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "../store";

import { bandsOf, FIRST, resultsOf } from "../results";
import { createBelief } from "../belief";
import type { EventKind, EventRecord } from "../../wire";
import { B3Hash, GitOid, RunId, Seq, TimeMs } from "../../wire";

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

  test("a malformed ending reports its first unread field while advancing the frozen run", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    let at = 1;
    for (const [fields, bad] of [
      [{}, null],
      [{ cause: null, failure: null }, null],
      [{ cause: 123 }, "run_frozen.cause"],
      [{ cause: "unknown", failure: [] }, "run_frozen.cause"],
      [{ failure: [] }, "run_frozen.failure"],
      [{ failure: "not an error" }, "run_frozen.failure"],
      [{ failure: { code: "E_TIMEOUT" } }, "run_frozen.failure"],
      [{ completion: 0, cause: false }, "run_frozen.completion"],
      [{ cause: "process_died", failure: [] }, "run_frozen.failure"],
    ] as const) {
      at += 1;
      const record = event(ONE, at, "run_frozen", { completion: "cancelled", ...fields });
      expect(store.apply(record)).toBe(bad);
      expect(get(store.belief).runs[ONE]).toMatchObject({
        lastSeq: at,
        doing: { kind: "frozen" },
        outcome: { at, seq: at },
      });
      expect(store.apply(record)).toBeNull();
    }
    expect(get(store.belief).runs[ONE]?.outcome).toMatchObject({
      cause: "process_died",
      failed: false,
    });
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
    const failure = {
      action: "finish",
      code: "E_TIMEOUT",
      subject: "the run",
      retry: "unknown",
      recovery: "read its record",
      nearby: [],
    };
    expect(
      store.apply(event(two, 4, "run_frozen", { completion: "cancelled", failure })),
    ).toBeNull();
    expect(outcomes()).toEqual(["failed"]);
  });

  test("an approval filed after a run closes does not reopen it on stream or snapshot", () => {
    const request = event(ONE, 3, "approval_requested", { action_desc: "write" });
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
          last_seq: request.seq,
          last_kind: request.kind,
          completion: "done",
          ask: "write",
          outcome: { at: TimeMs.make(2), seq: Seq.make(2), failed: false },
        },
      ],
    } as const;
    const fromStream = createBelief(() => 0);
    fromStream.apply(started(ONE, 1));
    fromStream.apply(event(ONE, 2, "run_frozen", { completion: "done" }));
    fromStream.apply(request);
    const fromCity = createBelief(() => 0);
    fromCity.adoptCity(request.seq, city);
    const replayed = createBelief(() => 0);
    replayed.adoptCity(request.seq, city);
    replayed.apply(request);
    for (const source of [fromStream, fromCity, replayed]) {
      expect(get(source.belief).live).toEqual([]);
      expect(get(source.belief).runs[ONE]).toMatchObject({
        doing: { kind: "frozen", completion: "done" },
        lastSeq: request.seq,
        outcome: { at: 2, seq: 2 },
        ask: null,
      });
      expect(source.apply(event(ONE, 4, "approval_requested", {}))).toBe(
        "approval_requested.action_desc",
      );
      source.apply(event(ONE, 5, "signal_wait_started", { on: "lab/west", deadline_ms: 9000 }));
      source.apply(event(ONE, 6, "pr_opened", { branch: "after" }));
      expect(get(source.belief).live).toEqual([]);
      expect(get(source.belief).runs[ONE]).toMatchObject({
        doing: { kind: "frozen", completion: "done" },
        pr: "after",
        outcome: { at: 2, seq: 2 },
        lastSeq: 6,
      });
    }
  });

  test("a late delta and an earlier summary cannot replace the recorded ending", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    store.apply(event(ONE, 4, "run_frozen", { completion: "cancelled", cause: "process_died" }));
    store.say({ run: ONE, increment: { said: "late answer" } });
    store.say({ run: ONE, increment: { thought: "late thought" } });
    expect(get(store.belief).runs[ONE]).toMatchObject({ saying: "", thinking: "" });
    store.adoptCity(Seq.make(2), {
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
          last_seq: Seq.make(2),
          last_kind: "run_frozen",
          completion: "done",
          outcome: { at: TimeMs.make(2), seq: Seq.make(2), failed: false },
        },
      ],
    });
    expect(get(store.belief).runs[ONE]).toMatchObject({
      doing: { kind: "frozen", completion: "cancelled" },
      outcome: { seq: 4, cause: "process_died" },
      lastSeq: 4,
    });
  });

  test("a local steer refusal must not turn a question into a recorded ending", () => {
    const store = createBelief(() => 0);
    store.apply(started(ONE, 1));
    store.apply(event(ONE, 2, "approval_requested", { action_desc: "write" }));
    store.refused({
      action: "steer a run",
      code: "E_INVALID_ARGS",
      subject: ONE,
      retry: "no",
      recovery: "",
      nearby: [],
    });
    expect(get(store.belief).runs[ONE]?.outcome).toBeUndefined();
    expect(get(store.belief).runs[ONE]?.ask).toBeNull();
    store.apply(event(ONE, 3, "run_frozen", { completion: "cancelled", cause: "process_died" }));
    expect(get(store.belief).runs[ONE]?.outcome).toMatchObject({ seq: 3, cause: "process_died" });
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

test("a proof follows the frozen run through either order of the city and the event", () => {
  const freeze = event(ONE, 6, "run_frozen", { completion: "done" });
  const evidence = [{ kind: "tool_result", seq: Seq.make(5) }] as const;
  const proof = {
    evidence,
    check: {
      called: Seq.make(4),
      answered: Seq.make(5),
      target: "work",
      exit_code: 0,
      changed_after: false,
    },
    incomplete: false,
  };
  const snapshot = {
    run: ONE,
    started: TimeMs.make(1),
    who: "lab/room",
    frozen: true,
    last_seq: freeze.seq,
    last_kind: "run_frozen",
    completion: "done",
    outcome: { at: freeze.t, seq: freeze.seq, failed: false },
    proof,
  } as const;
  const city = {
    active: 0,
    buildings: [],
    frozen: 1,
    halted: [],
    pursuits: [],
    runs: [snapshot],
  } as const;
  for (const early of [true, false]) {
    const store = createBelief(() => 0);
    const read = () => get(store.belief).runs[ONE];
    store.apply(started(ONE, 1));
    if (early) store.apply(freeze);
    store.adoptCity(freeze.seq, city);
    if (!early) store.apply(freeze);
    expect(read()).toHaveProperty("proof", proof);
    const head = GitOid.make("b".repeat(40));
    store.apply(event(ONE, 8, "checkpoint_committed", { oid: head, files: ["new"] }));
    store.adoptCity(freeze.seq, city);
    expect(read()).not.toHaveProperty("proof", proof);
    const revised = {
      ...proof,
      check: { ...proof.check, changed_after: true },
      range: { first: Seq.make(2), base: GitOid.make("a".repeat(40)), last: Seq.make(8), head },
    };
    const row = {
      ...snapshot,
      last_seq: Seq.make(8),
      last_kind: "checkpoint_committed",
      proof: revised,
    } as const;
    store.adoptCity(row.last_seq, { ...city, runs: [row] });
    store.adoptCity(freeze.seq, city);
    expect(read()).toHaveProperty("proof", revised);
  }
});
