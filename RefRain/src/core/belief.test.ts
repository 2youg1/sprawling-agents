// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "./store";

import { createBelief } from "./belief";
import type {
  AxError,
  CityAnswer,
  EventKind,
  EventRecord,
  Mode,
  RunPolicy,
  RunSummary,
} from "../wire";
import { Address, B3Hash, CITY_RUN, RunId, Seq, TimeMs } from "../wire";

const ONE = RunId.make("11111111-1111-4111-8111-111111111111");
const TWO = RunId.make("22222222-2222-4222-8222-222222222222");
const NIL = RunId.make(CITY_RUN);

function summary(run: RunId, at: number, kind: EventKind = "run_started"): RunSummary {
  return {
    run,
    addr: null,
    started: null,
    last_seq: Seq.make(at),
    last_kind: kind,
    frozen: false,
    who: "hall/mayor",
  };
}

function city(runs: readonly RunSummary[]): CityAnswer {
  return { active: runs.length, buildings: [], frozen: 0, halted: [], pursuits: [], runs };
}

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

function halt(at: number, data: Record<string, unknown>): EventRecord {
  return event(NIL, at, "city_halted", data);
}

describe("the runs a page believes in", () => {
  test("same-position records fill snapshot details once and retain the streamed text", () => {
    const store = createBelief(() => 0);
    store.adoptCity(
      Seq.make(7),
      city([summary(ONE, 5, "model_called"), summary(TWO, 6, "tool_called")]),
    );
    store.say({ run: ONE, increment: { said: "spoken since the snapshot" } });
    const call = event(ONE, 5, "model_called", { model: "actual-model" });
    expect(store.apply(call)).toBeNull();
    expect(
      store.apply(event(TWO, 6, "tool_called", { name: "exec", subject: "a file" })),
    ).toBeNull();
    expect(get(store.belief).runs[ONE]).toMatchObject({
      model: "actual-model",
      saying: "spoken since the snapshot",
    });
    expect(get(store.belief).runs[TWO]?.doing).toEqual({
      kind: "calling",
      tool: "exec",
      subject: "a file",
    });

    store.say({ run: ONE, increment: { said: " and beyond" } });
    const visible = get(store.belief);
    expect(store.apply(call)).toBeNull();
    expect(get(store.belief)).toBe(visible);
    expect(get(store.belief).runs[ONE]?.saying).toBe("spoken since the snapshot and beyond");

    expect(store.apply(event(ONE, 8, "model_called", { model: "next-model" }))).toBeNull();
    expect(get(store.belief).runs[ONE]).toMatchObject({ model: "next-model", saying: "" });
  });
});

describe("the scopes a person shut", () => {
  test("a halt older than the answer that answered it changes nothing", () => {
    const store = createBelief(() => 0);
    store.apply(halt(10, { scope: "building:hall", state: "halted" }));
    expect(get(store.belief).halted).toEqual([{ building: Address.make("hall") }]);

    store.adoptCity(Seq.make(21), city([summary(ONE, 20)]));
    expect(get(store.belief).halted).toEqual([]);

    store.apply(halt(10, { scope: "building:hall", state: "halted" }));
    expect(get(store.belief).halted).toEqual([]);

    store.apply(halt(21, { scope: "city", state: "halted" }));
    expect(get(store.belief).halted).toEqual(["city"]);
  });
});

describe("one refusal, however often it arrived", () => {
  const BUSY: AxError = {
    code: "E_BUSY",
    action: "dispatch the task",
    subject: "hall/mayor",
    nearby: [],
    retry: "no",
    recovery: "",
  };

  test("a repeat clears the read mark, and another subject is another notice", () => {
    const store = createBelief(() => 0);
    store.refused(BUSY);
    store.noticesSeen();
    store.refused(BUSY);
    store.refused({ ...BUSY, subject: "hall/clerk" });

    expect(get(store.belief).notices).toEqual([
      {
        error: BUSY,
        seen: false,
        at: TimeMs.make(0),
        key: "E_BUSY\u0000hall/mayor",
        count: 2,
        about: Address.make("hall/mayor"),
      },
      {
        error: { ...BUSY, subject: "hall/clerk" },
        seen: false,
        at: TimeMs.make(0),
        key: "E_BUSY\u0000hall/clerk",
        count: 1,
        about: Address.make("hall/clerk"),
      },
    ]);
  });
});

describe("batch", () => {
  test("a fold that fails inside a batch leaves later writes published", () => {
    const store = createBelief(() => 0);
    expect(() => {
      store.batch(() => {
        JSON.parse("{");
      });
    }).toThrow();
    store.named("city");

    expect(get(store.belief).city).toBe("city");
  });
});

describe("the run policy a room holds", () => {
  test("the newest readable change holds per room, in any arrival order", () => {
    const store = createBelief(() => 0);
    const room = Address.make("lab/policy");
    const policy = (mode: Mode): RunPolicy => ({
      admit: "standing",
      landing: "ordinary",
      mode,
      write: "create",
    });
    const change = (at: number, data: Record<string, unknown>): EventRecord => ({
      ...event(ONE, at, "run_policy_changed", data),
      addr: room,
    });
    store.apply(change(9, { policy: policy("work"), by: "person" }));
    store.apply(change(5, { policy: policy("chat"), by: "person" }));
    store.apply(change(12, { policy: { mode: 3 }, by: "person" }));
    expect(get(store.belief).policies).toEqual({
      [room]: { addr: room, seq: Seq.make(9), at: TimeMs.make(9), policy: policy("work") },
    });
  });
});
