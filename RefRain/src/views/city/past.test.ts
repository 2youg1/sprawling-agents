// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { Schema } from "effect";
import { createAsking } from "../../core/asking";
import { outcomeOf } from "../../core/results";
import { AskId, EventRecord, RunId, Seq, TimeMs, type Answer, type RunSummary } from "../../wire";
import { PAST_PAGE, pastStart, readPast } from "./past";

const seq = (at: number) => Seq.make(at);
const before = seq(90);
function frozen(at: number, last = at): RunSummary {
  return {
    run: RunId.make(`00000000-0000-4000-8000-${at.toString(16).padStart(12, "0")}`),
    last_kind: at === last ? "run_frozen" : "checkpoint_committed",
    last_seq: seq(last),
    who: "city",
    frozen: true,
    completion: "done",
    outcome: { seq: seq(at), at: TimeMs.make(100), failed: false },
  };
}

function reply(runs: RunSummary[], earlier: Seq | null = null): Answer {
  return { past_runs: { runs, before, earlier } };
}

describe("earlier results", () => {
  test("the first cursor follows retention by last record, including post-freeze updates", () => {
    const retained = frozen(1, 99);
    const runs = [retained, { ...frozen(2), frozen: false }, frozen(90), frozen(95)];
    expect(pastStart(undefined)).toBeNull();
    expect(pastStart({ runs, frozen: 3 })).toBeNull();
    expect(pastStart({ runs, frozen: 24 })).toEqual({ before, count: 21 });
    const got = readPast(reply([frozen(80), frozen(72), retained]), before, runs);
    expect(got.kind).toBe("held");
    if (got.kind !== "held") return;
    expect(got.value.runs.map((r) => r.run)).toEqual([frozen(80).run, frozen(72).run]);
  });

  test("an interrupted run keeps its reason and an ordinary cancellation stays quiet", () => {
    const lost = {
      ...frozen(71, 95),
      completion: "cancelled",
      outcome: { seq: seq(71), at: TimeMs.make(10), cause: "process_died", failed: false },
    } as const;
    const stopped = { ...frozen(68), completion: "cancelled" };
    const got = readPast(reply([lost, stopped], seq(68)), before, []);
    expect(got.kind).toBe("held");
    if (got.kind !== "held") return;
    expect(got.value.runs.map(outcomeOf)).toEqual(["interrupted", null]);
    expect(got.value.earlier).toBe(seq(68));
    expect(readPast(reply([stopped], seq(68)), before, [stopped])).toEqual({
      kind: "held",
      value: { runs: [], earlier: seq(68) },
    });
  });

  test("rejects mismatched cursors, stale runs, repetitions and overlong pages", () => {
    const a = frozen(55);
    const b = frozen(47);
    const many = Array.from({ length: PAST_PAGE + 1 }, (_, i) => frozen(80 - i));
    for (const value of [
      reply([a], before),
      reply([], seq(1)),
      reply([a], seq(54)),
      reply([b, a]),
      reply([a, a]),
      reply([a, { ...b, run: a.run }]),
      reply([frozen(90)]),
      reply([frozen(89, 88)]),
      reply([{ ...a, frozen: false }]),
      reply([{ ...a, outcome: null }]),
      reply(many),
    ])
      expect(readPast(value, before, []).kind).toBe("unavailable");
    expect(readPast(reply([a]), seq(91), []).kind).toBe("unavailable");
  });

  test("loading, an empty page, and an unreadable page are distinct", () => {
    expect(readPast(undefined, before, [])).toEqual({ kind: "asking" });
    expect(readPast(reply([]), before, [])).toEqual({
      kind: "held",
      value: { runs: [], earlier: null },
    });
    expect(
      readPast({ unavailable: { query: "PastRuns", reason: "records moved" } }, before, []),
    ).toEqual({ kind: "unavailable", query: "PastRuns", reason: "records moved" });
  });
});

function late(at: number, member: number, kind = "checkpoint_committed") {
  return Schema.decodeUnknownSync(EventRecord)({
    seq: at,
    v: 1,
    prev: "0".repeat(64),
    who: "city",
    run: frozen(member).run,
    t: at,
    kind,
    data: {},
  });
}

const answerUnavailable = { answer: { unavailable: { query: "PastRuns" } } };

function reader() {
  let sent = 0;
  const asking = createAsking(
    () => AskId.make(++sent),
    () => 1,
    () => undefined,
  );
  return {
    invalidate: asking.invalidate,
    read: () => {
      asking.ask({ past_runs: { before, limit: PAST_PAGE } });
      return sent;
    },
    respond: (at: number, rows: RunSummary[]) =>
      asking.answered(AskId.make(sent), seq(at), { answer: reply(rows) }),
    fail: (at: number) => asking.answered(AskId.make(sent), seq(at), answerUnavailable),
    close: asking.resumed,
  };
}

test("a later checkpoint refreshes only pages that named its run", () => {
  const held = reader();
  expect(held.read()).toBe(1);
  held.respond(100, [frozen(80)]);
  held.invalidate(late(99, 80));
  held.invalidate(late(100, 79));
  held.invalidate(late(101, 101, "run_frozen"));
  expect(held.read()).toBe(1);
  held.invalidate(late(102, 80));
  expect(held.read()).toBe(2);
  held.respond(103, [frozen(80, 102)]);
  expect(held.read()).toBe(2);
  held.close();
});

test("a late checkpoint during first read and a new ending below a future cursor both reload", () => {
  const held = reader();
  expect(held.read()).toBe(1);
  held.invalidate(late(50, 40));
  held.respond(50, [frozen(40)]);
  expect(held.read()).toBe(2);
  held.respond(51, [frozen(40, 50)]);
  held.invalidate(late(52, 52, "run_frozen"));
  expect(held.read()).toBe(3);
  held.respond(53, [frozen(52), frozen(40, 50)]);
  held.close();
});

test("an unrelated event does not retry an unavailable history page", () => {
  const held = reader();
  held.read();
  held.fail(40);
  held.invalidate(late(41, 13));
  expect(held.read()).toBe(1);
  held.close();
});

test("a checkpoint can follow a new ending before the replacement page arrives", () => {
  const held = reader();
  held.read();
  held.respond(50, []);
  held.invalidate(late(51, 51, "run_frozen"));
  expect(held.read()).toBe(2);
  held.invalidate(late(52, 51));
  held.respond(52, [frozen(51)]);
  expect(held.read()).toBe(3);
  held.respond(53, [frozen(51, 52)]);
  held.close();
});
