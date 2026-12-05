// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, RunId, Seq, TimeMs } from "../wire";
import type { SessionLine, SessionRef } from "../wire";
import { sessionTree } from "./session_tree";
import type { Stretch } from "./stretches";

const MOTHER = RunId.make("00000000-0000-4000-8000-000000000001");

function line(began: number, parent: SessionRef | undefined): SessionLine {
  return {
    began: Seq.make(began),
    start: {
      opened: {
        carry: "nothing",
        from: parent === undefined ? null : { run: MOTHER, at_seq: Seq.make(1) },
      },
    },
    runs: 1,
    last: Seq.make(began + 1),
    at: TimeMs.make(began),
    parent,
    branched_from: parent === undefined ? null : { run: MOTHER, at_seq: Seq.make(1) },
    tail: { run: MOTHER, at_seq: Seq.make(began + 1) },
  };
}

function stretch(room: string, began: number, parent?: SessionRef): Stretch {
  return { room: Address.make(room), line: line(began, parent), current: false, runs: [] };
}

describe("one session tree", () => {
  test("a missing parent is a root and a cycle cannot recurse forever", () => {
    const missing = stretch("lab/missing", 4, {
      room: Address.make("lab/unknown"),
      began: Seq.make(9),
    });
    const left = stretch("lab/left", 5);
    const right = stretch("lab/right", 6, { room: left.room, began: left.line.began });
    const cyclic: Stretch = {
      ...left,
      line: { ...left.line, parent: { room: right.room, began: right.line.began } },
    };
    const nodes = sessionTree([missing, right, cyclic], new Set());
    expect(nodes.map((node) => node.key)).toHaveLength(3);
    expect(nodes[0]?.depth).toBe(0);
  });
});
