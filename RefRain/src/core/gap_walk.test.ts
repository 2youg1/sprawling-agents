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
