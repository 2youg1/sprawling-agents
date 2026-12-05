// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Action, Chord } from "../../core/keys";
import { chordOf } from "./chord";
import type { ChordHands, ChordPress } from "./chord";

const ACTION: Action = "palette";

interface Heard {
  readonly listen: (Action | null)[];
  readonly bound: [Action, Chord][];
  prevented: number;
}

function record(): { readonly hands: ChordHands; readonly heard: Heard } {
  const heard: Heard = { listen: [], bound: [], prevented: 0 };
  return {
    heard,
    hands: {
      listen: (action) => heard.listen.push(action),
      bind: (action, chord) => heard.bound.push([action, chord]),
    },
  };
}

function press(
  heard: Heard,
  key: string,
  held: Partial<Omit<ChordPress, "key" | "preventDefault">> = {},
): ChordPress {
  return {
    key,
    ctrlKey: held.ctrlKey ?? false,
    metaKey: held.metaKey ?? false,
    shiftKey: held.shiftKey ?? false,
    preventDefault: () => {
      heard.prevented += 1;
    },
  };
}

const PROPS = {
  action: ACTION,
  spelled: "accel+k",
  prompt: "press a chord",
  unbound: "no shortcut",
  tip: "change",
} as const;

describe("chordOf", () => {
  test("while it does not listen, every key is the page's", () => {
    const { hands, heard } = record();
    chordOf({ ...PROPS, listening: false }, hands).wire.onkeydown(
      press(heard, "k", { ctrlKey: true }),
    );
    expect(heard).toEqual({ listen: [], bound: [], prevented: 0 });
  });
});
