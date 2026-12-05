// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf } from "./monitor";
import type { Following, Hands, MonitorState, Pane } from "./monitor";

interface Asked {
  readonly follows: Following[];
  readonly folds: Pane[];
  readonly jumps: string[];
  readonly hands: Hands;
}

function asked(): Asked {
  const follows: Following[] = [];
  const folds: Pane[] = [];
  const jumps: string[] = [];
  return {
    follows,
    folds,
    jumps,
    hands: {
      follow: (next) => follows.push(next),
      fold: (next) => folds.push(next),
      jump: (path) => jumps.push(path),
    },
  };
}

const OPEN: MonitorState = {
  following: "following",
  terminal: "open",
  paths: ["src/a.rs", "src/b.rs"],
};
const FOLDED: MonitorState = {
  following: "paused",
  terminal: "folded",
  paths: ["src/a.rs", "src/b.rs"],
};

describe("the toggles", () => {
  test("the fold toggle says whether the terminal is open and asks for the other state", () => {
    const open = asked();
    const opened = lookOf(OPEN, "en", open.hands);
    expect(opened.fold.wire["aria-expanded"]).toBe(true);
    opened.fold.wire.onclick();
    const folded = asked();
    const closed = lookOf(FOLDED, "en", folded.hands);
    expect(closed.fold.wire["aria-expanded"]).toBe(false);
    closed.fold.wire.onclick();
    expect([...open.folds, ...folded.folds]).toEqual(["folded", "open"]);
  });
});

describe("the panes", () => {
  test("a wheel turn, a touch drag or a scrolling key in a pane pauses; another key does not", () => {
    const { follows, hands } = asked();
    const { code } = lookOf(OPEN, "en", hands);
    code.onwheel();
    code.ontouchmove();
    code.onkeydown({ key: "PageDown" });
    code.onkeydown({ key: " " });
    code.onkeydown({ key: "a" });
    expect(follows).toEqual(["paused", "paused", "paused", "paused"]);
    expect([code.role, code.tabindex]).toEqual(["region", 0]);
  });
});
