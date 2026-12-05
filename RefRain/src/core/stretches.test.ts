// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, RunId, Seq, TimeMs } from "../wire";
import type { SessionLine, SessionsAnswer } from "../wire";
import type { RunBelief } from "./belief";
import { unseen } from "./belief/fold";
import { MAYOR } from "./route";
import { stretchesOf } from "./stretches";

const LAB = Address.make("lab/room1");
const run = (n: number, room: Address, last: number): RunBelief => ({
  ...unseen(
    RunId.make(`00000000-0000-4000-8000-${n.toString(16).padStart(12, "0")}`),
    Seq.make(last),
  ),
  addr: room,
});
const line = (began: number, at: number): SessionLine => ({
  began: Seq.make(began),
  last: Seq.make(began + 1),
  at: TimeMs.make(at),
  runs: 1,
  start: { dispatched: { by: null } },
});
const answer = (room: Address, ...lines: SessionLine[]): SessionsAnswer => ({
  room,
  sessions: lines,
  earlier: 0,
});

describe("the sessions the pane lists", () => {
  const second = run(2, LAB, 12);
  const runs = [run(1, LAB, 4), second, run(3, LAB, 25), run(4, MAYOR, 31)];
  const all = stretchesOf(
    [answer(LAB, line(20, 300), line(10, 200), line(1, 100)), answer(MAYOR, line(30, 250))],
    (room) => runs.filter((each) => each.addr === room),
  );

  test("each stretch holds the runs whose last line falls in it, and only the newest is current", () => {
    expect(
      all.map((each) => [
        each.room,
        each.line.began,
        each.current,
        each.runs.map((held) => held.lastSeq),
      ]),
    ).toEqual([
      [LAB, Seq.make(20), true, [Seq.make(25)]],
      [MAYOR, Seq.make(30), true, [Seq.make(31)]],
      [LAB, Seq.make(10), false, [Seq.make(12)]],
      [LAB, Seq.make(1), false, [Seq.make(4)]],
    ]);
  });
});
