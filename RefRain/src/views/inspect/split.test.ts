// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf, type Grip, type SplitLook, type SplitProps } from "./split";

interface Heard {
  readonly lines: number[];
  resets: number;
  readonly captured: number[];
}

function drawn(
  lines: number,
  grip: { from: Grip | null } = { from: null },
): { readonly look: SplitLook; readonly heard: Heard } {
  const heard: Heard = { lines: [], resets: 0, captured: [] };
  const props: SplitProps = {
    lines,
    least: 6,
    most: 20,
    controls: "inspector-editor",
    step: 24,
    onLines: (next) => heard.lines.push(next),
    onReset: () => {
      heard.resets += 1;
    },
  };
  const look = lookOf(props, "move the line", {
    capture: (pointer) => heard.captured.push(pointer),
    hold: () => undefined,
    grip,
  });
  return { look, heard };
}

function press(look: SplitLook, key: string): boolean {
  let prevented = false;
  look.wire.onkeydown({
    key,
    preventDefault: () => {
      prevented = true;
    },
  });
  return prevented;
}

describe("the keys move the line a whole line at a time, inside its bounds", () => {
  test("arrows step, Home and End go to the bounds, Enter gives the proportions back", () => {
    const { look, heard } = drawn(10);
    for (const key of ["ArrowUp", "ArrowDown", "Home", "End", "Enter"])
      expect(press(look, key)).toBe(true);
    expect(heard.lines).toEqual([9, 11, 6, 20]);
    expect(heard.resets).toBe(1);
  });
});
