// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { afterEach, describe, expect, test } from "bun:test";
import { get } from "./store";

import { QUERIES, createAsking } from "./asking";
import type { Reported } from "./asking";
import type { Key } from "./lang";
import { AskId, Seq } from "../wire";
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
