// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, Seq, TimeMs } from "../../wire";
import type { AxError, SessionLine } from "../../wire";
import { rowOf } from "./recent_row";
import type { RowHands } from "./recent_row";

const LINE: SessionLine = {
  at: TimeMs.make(0),
  began: Seq.make(1),
  last: Seq.make(4),
  runs: 2,
  start: { dispatched: { by: null } },
};
const HANDS: RowHands = {
  href: "#/talk/lab/east",
  follow: () => undefined,
  fork: () => undefined,
  stop: null,
};
const ROOM = Address.make("lab/east");
const STOP = (): void => undefined;

function refused(code: AxError["code"]): AxError {
  return {
    code,
    action: "start a new session",
    subject: "lab/east: a run is running there",
    recovery: "",
    nearby: [],
    retry: "no",
  };
}

describe("a recent session's row", () => {
  test("offers no /stop once the room has no run working, nor for another refusal", () => {
    const busy = rowOf(
      {
        room: ROOM,
        line: LINE,
        forkable: true,
        branch: { kind: "refused", of: "branch", error: refused("E_BUSY") },
      },
      "en",
      "",
      HANDS,
    );
    const other = rowOf(
      {
        room: ROOM,
        line: LINE,
        forkable: true,
        branch: { kind: "refused", of: "branch", error: refused("E_INVALID_ARGS") },
      },
      "en",
      "",
      { ...HANDS, stop: STOP },
    );
    expect([busy.stop, other.stop]).toEqual([null, null]);
    expect(other.began.startsWith("not branched: ")).toBe(true);
  });
});
