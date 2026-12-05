// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { barLookOf } from "./bar";

const QUIET = {
  approvals_waiting: 0,
  buildings: 3,
  discards_outstanding: 0,
  events: 1_204,
  runs_active: 2,
  runs_frozen: 5,
  signals_waiting: 0,
};

describe("the city's row of figures", () => {
  test("a queue the person owns turns alert only above zero", () => {
    const tones = (metrics: typeof QUIET) =>
      barLookOf(metrics, null, "en")?.readings.map((reading) => [reading.key, reading.tone]);
    expect(tones(QUIET)).toEqual([
      ["metric_events", "plain"],
      ["metric_runs_active", "plain"],
      ["metric_runs_frozen", "plain"],
      ["metric_approvals", "plain"],
      ["metric_signals", "plain"],
      ["metric_discards", "plain"],
    ]);
    expect(tones({ ...QUIET, approvals_waiting: 1, signals_waiting: 2 })).toEqual([
      ["metric_events", "plain"],
      ["metric_runs_active", "plain"],
      ["metric_runs_frozen", "plain"],
      ["metric_approvals", "alert"],
      ["metric_signals", "alert"],
      ["metric_discards", "plain"],
    ]);
  });
});
