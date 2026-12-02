// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { Schema } from "effect";

import { createBelief } from "./belief";
import { createGapWalk } from "./gap_walk";
import { get } from "./store";
import { Address, AskId, AskOutcome, EventRecord, Seq } from "../wire";
import type { Query } from "../wire";

function record(seq: number): EventRecord {
  return Schema.decodeUnknownSync(EventRecord)({
    seq,
    prev: "0".repeat(64),
    t: 1,
    v: 1,
    who: "city",
    run: "00000000-0000-4000-8000-000000000001",
    kind: "log_truncated",
    data: {},
  });
}

function probe(seq: number, name: string, model: string): EventRecord {
  return { ...record(seq), kind: "endpoint_probed", data: { name, models: [model] } };
}

test("recovering old probes leaves a newer live result for the same provider", () => {
  const store = createBelief(() => 0);
  const request = AskId.make(1);
  const walk = createGapWalk(
    () => request,
    store,
    { invalidate: () => undefined, reconnected: () => undefined, resumed: () => undefined },
    "en",
  );
  walk.welcomed("epoch", Seq.make(1));
  walk.lagged(Seq.make(2), Seq.make(3));
  walk.fold(probe(4, "primary", "current-model"));
  const older = probe(2, "primary", "previous-model");
  const other = probe(3, "secondary", "secondary-model");
  const history = Schema.decodeUnknownSync(AskOutcome)({
    answer: { history_range: { from: 2, to: 3, records: [older, other] } },
  });

  expect(walk.answered(request, history)).toBe(true);
  const restored = get(store.belief);
  expect(restored.probes.get("primary")?.result.models).toEqual(["current-model"]);
  expect(restored.probes.get("secondary")?.result.models).toEqual(["secondary-model"]);
  expect(walk.answered(request, history)).toBe(false);
  store.apply(older);
  store.apply(other);
  expect(get(store.belief)).toBe(restored);

  walk.welcomed("a different epoch", Seq.make(0));
  expect(get(store.belief).probes.size).toBe(0);
});

test("a history replay of a live model call leaves subsequent deltas in place", () => {
  const store = createBelief(() => 0);
  const request = AskId.make(1);
  const walk = createGapWalk(
    () => request,
    store,
    { invalidate: () => undefined, reconnected: () => undefined, resumed: () => undefined },
    "en",
  );
  const call: EventRecord = { ...record(2), kind: "model_called", data: { model: "resident" } };
  walk.welcomed("epoch", Seq.make(1));
  walk.lagged(Seq.make(2), Seq.make(2));
  expect(walk.fold(call)).toBeNull();
  store.say({ run: call.run, increment: { said: "live words" } });
  store.say({ run: call.run, increment: { thought: "live thought" } });
  const visible = get(store.belief);
  const history = Schema.decodeUnknownSync(AskOutcome)({
    answer: { history_range: { from: 2, to: 2, records: [call] } },
  });

  expect(walk.answered(request, history)).toBe(true);
  expect(get(store.belief).runs[call.run]).toMatchObject({
    saying: "live words",
    thinking: "live thought",
  });
  expect(get(store.belief)).toBe(visible);
});

test("recovering a halt in one building retains a later halt in another", () => {
  const store = createBelief(() => 0);
  const request = AskId.make(1);
  const walk = createGapWalk(
    () => request,
    store,
    { invalidate: () => undefined, reconnected: () => undefined, resumed: () => undefined },
    "en",
  );
  walk.welcomed("epoch", Seq.make(1));
  walk.lagged(Seq.make(2), Seq.make(2));
  walk.fold({
    ...record(3),
    kind: "city_halted",
    data: { scope: "building:hall", state: "halted" },
  });
  const older = {
    ...record(2),
    kind: "city_halted",
    data: { scope: "building:lab", state: "halted" },
  };
  const history = Schema.decodeUnknownSync(AskOutcome)({
    answer: { history_range: { from: 2, to: 2, records: [older] } },
  });

  expect(walk.answered(request, history)).toBe(true);
  expect(get(store.belief).halted).toHaveLength(2);
  expect(get(store.belief).halted).toContainEqual({ building: Address.make("lab") });
  expect(get(store.belief).halted).toContainEqual({ building: Address.make("hall") });

  store.adoptCity(Seq.make(10), {
    active: 0,
    buildings: [],
    frozen: 0,
    halted: [],
    pursuits: [],
    runs: [],
  });
  walk.welcomed("a different epoch", Seq.make(0));
  walk.fold({ ...record(1), kind: "city_halted", data: { scope: "city", state: "halted" } });
  expect(get(store.belief).halted).toEqual(["city"]);
});

test("a lagged range pending at a reconnect invalidates what its records touch", () => {
  const asked: Query[] = [];
  const invalidated: EventRecord[] = [];
  const walk = createGapWalk(
    (query) => {
      asked.push(query);
      return AskId.make(asked.length);
    },
    { apply: () => null, refused: () => undefined, forget: () => undefined },
    {
      invalidate: (each) => invalidated.push(each),
      reconnected: () => undefined,
      resumed: () => undefined,
    },
    "en",
  );
  walk.welcomed("epoch", null);
  walk.fold(record(10));
  walk.lagged(Seq.make(11), Seq.make(20));
  walk.welcomed("epoch", Seq.make(30));
  const recovered = Array.from({ length: 10 }, (_, at) => record(at + 11));
  const page = Schema.decodeUnknownSync(AskOutcome)({
    answer: { history_range: { from: 11, to: 20, records: recovered } },
  });

  expect(walk.answered(AskId.make(asked.length), page)).toBe(true);
  expect(invalidated).toEqual(recovered);
});

function recovery(canSend: () => boolean = () => true) {
  const sent: Query[] = [];
  const applied: number[] = [];
  const invalidated: number[] = [];
  let fresh = 0;
  const walk = createGapWalk(
    (query) => {
      if (!canSend()) return null;
      sent.push(query);
      return AskId.make(sent.length);
    },
    {
      apply: (each) => {
        applied.push(each.seq);
        return null;
      },
      refused: () => undefined,
      forget: () => undefined,
    },
    {
      invalidate: (each) => invalidated.push(each.seq),
      reconnected: () => {
        fresh += 1;
      },
      resumed: () => undefined,
    },
    "en",
  );
  walk.welcomed("epoch", Seq.make(10));
  return { walk, sent, applied, invalidated, snapshots: () => fresh };
}

function page(from: number, to: number, records: readonly number[], next?: number): AskOutcome {
  return Schema.decodeUnknownSync(AskOutcome)({
    answer: { history_range: { from, to, records: records.map(record), next } },
  });
}

test("a refused history page refreshes the view once and releases the next gap", () => {
  const { walk, sent, applied, invalidated, snapshots } = recovery();
  walk.lagged(Seq.make(11), Seq.make(12));
  const refusal = Schema.decodeUnknownSync(AskOutcome)({
    refusal: {
      code: "E_STORAGE_FATAL",
      action: "read history",
      subject: "the segment",
      recovery: "ask again",
      nearby: [],
      retry: "no",
    },
  });
  expect(walk.answered(AskId.make(1), refusal)).toBe(true);
  expect(snapshots()).toBe(2);
  expect(sent).toHaveLength(1);
  walk.lagged(Seq.make(13), Seq.make(14));
  expect(sent).toHaveLength(2);
  expect(walk.answered(AskId.make(1), page(11, 12, [11, 12]))).toBe(false);
  expect(walk.answered(AskId.make(2), page(13, 14, [13, 14]))).toBe(true);
  expect(applied).toEqual([13, 14]);
  expect(invalidated).toEqual([13, 14]);
});

test("a page that cannot move the cursor cannot fold records or repeat the page", () => {
  const { walk, sent, applied, snapshots } = recovery();
  walk.lagged(Seq.make(11), Seq.make(15));
  expect(walk.answered(AskId.make(1), page(11, 15, [11], 11))).toBe(true);
  expect(snapshots()).toBe(2);
  expect(sent).toHaveLength(1);
  expect(applied).toEqual([]);
});

test("a delayed page cannot keep stacking gaps or reopen a range already covered by the snapshot", () => {
  const { walk, sent, applied, snapshots } = recovery();
  for (const [from, to] of [
    [0, 10],
    [11, 12],
    [15, 16],
    [20, 21],
    [11, 20],
  ] as const) {
    walk.lagged(Seq.make(from), Seq.make(to));
  }
  expect(snapshots()).toBe(2);
  expect(sent).toEqual([{ history_range: { from: Seq.make(11), to: Seq.make(12), limit: 200 } }]);
  expect(walk.answered(AskId.make(1), page(11, 12, [11, 12]))).toBe(false);
  expect(applied).toEqual([]);
});

test("an unsent page can resume and the cursor progresses to the next waiting interval", () => {
  let connected = false;
  const { walk, sent, applied, snapshots } = recovery(() => connected);
  walk.lagged(Seq.make(11), Seq.make(213));
  expect(sent).toHaveLength(0);
  connected = true;
  walk.lagged(Seq.make(215), Seq.make(216));
  const first = Array.from({ length: 200 }, (_, at) => at + 11);
  expect(walk.answered(AskId.make(1), page(11, 213, first, 211))).toBe(true);
  expect(walk.answered(AskId.make(2), page(211, 213, [211, 212, 213]))).toBe(true);
  expect(walk.answered(AskId.make(3), page(215, 216, [215, 216]))).toBe(true);
  expect(sent).toEqual([
    { history_range: { from: Seq.make(11), to: Seq.make(213), limit: 200 } },
    { history_range: { from: Seq.make(211), to: Seq.make(213), limit: 200 } },
    { history_range: { from: Seq.make(215), to: Seq.make(216), limit: 200 } },
  ]);
  expect(applied).toEqual([...first, 211, 212, 213, 215, 216]);
  expect(snapshots()).toBe(1);
});
