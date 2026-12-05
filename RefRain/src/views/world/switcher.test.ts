// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, Seq, TimeMs } from "../../wire";
import type { SessionNode } from "../../core/session_tree";
import type { Stretch } from "../../core/stretches";
import { answer } from "./switcher";

const node = (key: string, children: boolean): SessionNode => {
  const room = Address.make(key);
  const stretch: Stretch = {
    room,
    line: {
      began: Seq.make(1),
      start: { dispatched: { by: null } },
      runs: 0,
      last: Seq.make(1),
      at: TimeMs.make(1),
    },
    current: true,
    runs: [],
  };
  return { stretch, key, depth: 0, children, delegated: false };
};

describe("the session switcher keys", () => {
  const nodes = [node("a", true), node("b", false)];
  test("up and down stay inside, left and right only fold, and Enter alone opens", () => {
    const start = { cursor: 0, collapsed: new Set<string>() };
    expect(answer(nodes, start, "up")[0].cursor).toBe(0);
    expect(answer(nodes, start, "down")[0].cursor).toBe(1);
    expect(answer(nodes, start, "down")[1]).toBe(false);
    const folded = answer(nodes, start, "left");
    expect([...folded[0].collapsed]).toEqual(["a"]);
    expect(folded[1]).toBe(false);
    expect([...answer(nodes, folded[0], "right")[0].collapsed]).toEqual([]);
    expect(answer(nodes, start, "enter")[1]).toBe(true);
    expect(answer([], start, "enter")[1]).toBe(false);
  });
});
