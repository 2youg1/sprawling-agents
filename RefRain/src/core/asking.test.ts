// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { afterEach, describe, expect, test } from "bun:test";
import { get } from "./store";

import { QUERIES, createAsking } from "./asking";
import type { Reported } from "./asking";
import type { Key } from "./lang";
import { AskId, B3Hash, CITY_RUN, RunId, Seq, TimeMs } from "../wire";
import type { Answer, AskOutcome, Query } from "../wire";

interface Driven {
  readonly ask: ReturnType<typeof createAsking>;
  readonly reports: [Key, Reported][];
  readonly ids: AskId[];
  readonly pass: (ms: number) => void;
}

const real = globalThis.setTimeout;

afterEach(() => {
  Object.assign(globalThis, { setTimeout: real });
});

function driven(send: (query: Query) => boolean = () => true): Driven {
  let at = 1_000;
  const booked: { run: () => void; due: number }[] = [];
  Object.assign(globalThis, {
    setTimeout: (run: () => void, ms: number): number => {
      booked.push({ run, due: at + ms });
      return booked.length - 1;
    },
  });
  const reports: [Key, Reported][] = [];
  const ids: AskId[] = [];
  const ask = createAsking(
    (query) => {
      if (!send(query)) return null;
      const askId = AskId.make(ids.length + 1);
      ids.push(askId);
      return askId;
    },
    () => at,
    (phrase, error) => reports.push([phrase, error]),
  );
  return {
    ask,
    reports,
    ids,
    pass: (ms: number) => {
      at += ms;
      const due = booked.filter((timer) => timer.due <= at);
      for (const timer of due) {
        booked.splice(booked.indexOf(timer), 1);
        timer.run();
      }
    },
  };
}

const answer = (value: Answer): AskOutcome => ({ answer: value });

function nth(driver: Driven, at: number): AskId {
  return driver.ids[at] ?? AskId.make(0);
}

describe("asking", () => {
  test("a question stays unanswered until its own answer lands", () => {
    const driver = driven();
    const doctor = driver.ask.ask(QUERIES.doctor);
    const city = driver.ask.ask(QUERIES.city);

    driver.ask.answered(
      nth(driver, 1),
      Seq.make(1),
      answer({
        city: { active: 0, buildings: [], frozen: 0, halted: [], pursuits: [], runs: [] },
      }),
    );
    expect(get(doctor)).toBeUndefined();
    expect(get(city)).toBeDefined();
  });
});

const ruling = {
  kind: "approval_resolved",
  seq: Seq.make(8),
  t: TimeMs.make(8),
  run: RunId.make(CITY_RUN),
  who: "city",
  prev: B3Hash.make("0".repeat(64)),
  data: { id: "ask-1", verdict: "allow", cluster: { class: "question", detail: "release" } },
  v: 1,
} as const;

const waiting = (run: RunId, answered: number | null) =>
  answer({
    rounds: {
      run,
      turns: [
        {
          opened: Seq.make(1),
          number: 1,
          t: TimeMs.make(1),
          timing: "measured",
          calls: [],
          notes: [
            {
              waiting: {
                at: Seq.make(2),
                t: TimeMs.make(2),
                answered: answered === null ? null : TimeMs.make(answered),
              },
            },
          ],
        },
      ],
    },
  });

test("the city ruling refreshes only unresolved waits once for both readers", () => {
  const asked: Query[] = [];
  const driver = driven((query) => {
    asked.push(query);
    return true;
  });
  const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
  const other = RunId.make("0199c0de-0000-4000-8000-000000000002");
  const idle = RunId.make("0199c0de-0000-4000-8000-000000000003");
  const query = { rounds: { run } };
  const watchers = [query, query, { rounds: { run: other } }, { rounds: { run: idle } }].map((q) =>
    driver.ask.ask(q).subscribe(() => undefined),
  );
  driver.ask.answered(nth(driver, 0), Seq.make(7), waiting(run, null));
  driver.ask.answered(nth(driver, 1), Seq.make(7), waiting(other, 5));
  driver.ask.answered(nth(driver, 2), Seq.make(7), answer({ rounds: { run: idle, turns: [] } }));
  driver.ask.invalidate(ruling);
  driver.ask.invalidate(ruling);
  driver.pass(500);
  expect(asked.slice(3)).toEqual([query]);
  driver.ask.answered(nth(driver, 3), Seq.make(9), waiting(run, 8));
  driver.ask.invalidate({ ...ruling, seq: Seq.make(10) });
  driver.pass(500);
  expect(asked.slice(3)).toEqual([query]);
  for (const stop of watchers) stop();
});

test.each([7, 9])("a ruling racing rounds read at %i only renews an older answer", (asOf) => {
  const driver = driven();
  const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
  const release = driver.ask.ask({ rounds: { run } }).subscribe(() => undefined);
  driver.ask.invalidate(ruling);
  driver.ask.answered(nth(driver, 0), Seq.make(asOf), waiting(run, asOf < 8 ? null : 8));
  driver.pass(500);
  expect(driver.ids).toHaveLength(asOf < 8 ? 2 : 1);
  release();
});
