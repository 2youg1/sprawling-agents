// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { BoardRun } from "./lineage";

import { rowsOf } from "./lineage";

function run(id: string, addr: string, started: number, doing: BoardRun["doing"]): BoardRun {
  return { run: id, addr, task: null, goal: null, started, ended: null, doing };
}

const THINKING = { kind: "thinking" } as const;
const WAITING = { kind: "waiting" } as const;

describe("lineage", () => {
  test("a run waiting for the person leads at every level", () => {
    const runs = [
      run("r1", "alpha/a", 300, THINKING),
      run("r2", "zeta/b", 100, THINKING),
      run("r3", "zeta/z", 200, THINKING),
      run("r4", "zeta/z", 100, WAITING),
    ];
    expect(rowsOf(runs, new Set()).map((row) => row.key)).toEqual([
      "zeta",
      "zeta/z",
      "r4",
      "r3",
      "zeta/b",
      "r2",
      "alpha",
      "alpha/a",
      "r1",
    ]);
  });
});
