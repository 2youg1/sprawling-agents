// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { RunBelief } from "../../core/belief";
import type { Doing } from "../../core/doing";
import { Address, RunId, Seq, TimeMs, Tokens, UsdMicros } from "../../wire";
import type { BuildingProgress, CityAnswer } from "../../wire";
import { lookOf } from "./skyline";
import type { SkylineSeat } from "./skyline";

const IDLE = {
  unplanned: { budget: { tokens: Tokens.make(0), usd: UsdMicros.make(0) }, steps: 0 },
};

function building(addr: string): BuildingProgress {
  return {
    addr: Address.make(addr),
    adoptable: false,
    blocked: [],
    problems: [],
    progress: IDLE,
    ready: 0,
  };
}

function cityOf(...addrs: readonly string[]): CityAnswer {
  return {
    active: 0,
    frozen: 0,
    halted: [],
    pursuits: [],
    runs: [],
    buildings: addrs.map(building),
  };
}

function run(index: number, addr: string, doing: Doing): RunBelief {
  return {
    run: RunId.make(`00000000-0000-4000-8000-${index.toString(16).padStart(12, "0")}`),
    addr: Address.make(addr),
    started: TimeMs.make(index),
    task: null,
    goal: null,
    lastSeq: Seq.make(1),
    doing,
    model: null,
    pr: null,
    ask: null,
    local: false,
    saying: "",
    thinking: "",
  };
}

function seatOf(
  city: CityAnswer,
  runs: Readonly<Record<string, readonly RunBelief[]>> = {},
): SkylineSeat {
  return { city, picked: null, runsIn: (addr) => runs[addr] ?? [], lang: "en", power: 2 };
}

describe("the skyline", () => {
  test("each window says what the run behind it is doing, newest first", () => {
    const runs = {
      docs: [
        run(1, "docs", { kind: "frozen", completion: "done" }),
        run(2, "docs", { kind: "thinking" }),
        run(3, "docs", { kind: "waiting" }),
        run(4, "docs", { kind: "calling", tool: "read", subject: null }),
      ],
    };
    const look = lookOf(seatOf(cityOf("docs"), runs), () => undefined);
    const docs = look.towers[0];
    expect(docs?.cells.map((cell) => cell.pane)).toEqual([
      "calling",
      "waiting",
      "lit",
      "ended",
      "dark",
      "dark",
      "dark",
      "dark",
      "dark",
      "dark",
      "dark",
      "dark",
    ]);
    expect(docs?.lit).toBe(true);
    expect(docs?.marks.map((mark) => mark.kind === "figure" && mark.posture)).toEqual([
      "thinking",
      "waiting",
      "calling",
    ]);
    expect(docs?.wire["aria-label"]).toBe("docs · 3 at work");
  });
});
