// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { RunBelief } from "./belief/shape";
import type { Doing } from "./doing";
import { FIRST, bandsOf, resultPage, resultsOf } from "./results";
import { RunId, Seq, TimeMs } from "../wire";

const RUNS = 200;
const POSTURES: readonly Doing[] = [
  { kind: "waiting" },
  { kind: "frozen", completion: "limit" },
  { kind: "frozen", completion: "done" },
  { kind: "thinking" },
  { kind: "frozen", completion: "cancelled" },
];
const BUDGET_US = 1600;

function runAt(index: number): RunBelief {
  return {
    run: RunId.make(`00000000-0000-4000-8000-${index.toString(16).padStart(12, "0")}`),
    addr: null,
    started: TimeMs.make(index),
    task: `task ${String(index)}`,
    goal: null,
    lastSeq: Seq.make(1),
    doing: POSTURES[index % POSTURES.length] ?? { kind: "unknown" },
    model: null,
    pr: null,
    ask: null,
    local: false,
    saying: "",
    thinking: "",
  };
}

const CITY = Array.from({ length: RUNS }, (_, index) => runAt(index));

describe("results-only mode", () => {
  test("each filter counts what can be reached and expands each group by at most five", () => {
    const runs = CITY.slice(0, 38);
    const groups = resultsOf(runs, FIRST);
    const first = resultPage(groups, "all");
    expect([first.runs.length, first.total, first.more]).toEqual([15, 24, 9]);
    const done = resultPage(groups, "done");
    expect([done.runs.length, done.total, done.more]).toEqual([5, 8, 3]);
    const expanded = resultPage(resultsOf(runs, FIRST * 2), "all");
    expect(new Set(expanded.runs.map((run) => run.run)).size).toBe(first.total);
    expect(expanded.more).toBe(0);
    expect(resultPage(groups, "ended")).toEqual({ runs: [], total: 0, more: 0 });
    expect(resultPage(resultsOf(CITY, FIRST), "done").more).toBe(FIRST);
  });

  test("triaging the two-hundred-run city stays inside a tenth of a frame", () => {
    const rounds = 200;
    const start = performance.now();
    for (let each = 0; each < rounds; each += 1) resultsOf(CITY, FIRST);
    const perCityUs = ((performance.now() - start) * 1000) / rounds;
    console.log(
      `city_results runs=${String(RUNS)} first=${String(FIRST)} per_city_us=${perCityUs.toFixed(1)}`,
    );
    expect(perCityUs).toBeLessThanOrEqual(BUDGET_US);
  });
});

describe("the results city's recency bands", () => {
  test("the first page uses the result line, even for a long run with a later note", () => {
    const at = TimeMs.make(90_000);
    const old = { ...runAt(2), outcome: { at, seq: Seq.make(20), failed: false } };
    const recent = {
      ...runAt(7),
      lastSeq: Seq.make(30),
      outcome: { at, seq: Seq.make(10), failed: false },
    };
    const done = resultPage(resultsOf([recent, old], 1), "done");
    expect(done.runs.map((run) => run.run)).toEqual([old.run]);
    expect(bandsOf([recent, old], at)[0]?.runs.map((run) => run.run)).toEqual([
      old.run,
      recent.run,
    ]);
  });

  test("cuts the rows at ten minutes and at an hour, newest first, and leaves an empty band out", () => {
    const now = 100 * 60_000;
    const aged = (index: number, minutes: number | null): RunBelief => ({
      ...runAt(index),
      started: minutes === null ? null : TimeMs.make(now - minutes * 60_000),
    });
    const bands = bandsOf([aged(1, 90), aged(2, 3), aged(3, null), aged(4, 9), aged(5, 61)], now);
    expect(bands.map((band) => [band.recency, band.runs.map((run) => run.task)])).toEqual([
      ["minutes", ["task 2", "task 4"]],
      ["earlier", ["task 5", "task 1", "task 3"]],
    ]);
  });
});
