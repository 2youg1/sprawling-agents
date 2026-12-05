// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { opensOn, reveal } from "./layer";

const SPAN = 9;
const range = (to: number): readonly number[] => Array.from({ length: to }, (_, at) => at);

describe("reveal", () => {
  test("a row that fits the viewport is wholly visible after the scroll (a_fitting_row_is_visible)", () => {
    const missed: string[] = [];
    for (const top of range(SPAN))
      for (const bottom of range(SPAN))
        for (const scroll of range(SPAN))
          for (const height of range(SPAN)) {
            if (bottom < top || bottom > top + height) continue;
            const at = reveal(top, bottom, scroll, height);
            if (!(at <= top && bottom <= at + height))
              missed.push(`${String([top, bottom, scroll, height])} -> ${String(at)}`);
          }
    expect(missed).toEqual([]);
  });
});

describe("opensOn", () => {
  test("a layer moves only to a side with more room, when its own side is too short (a_flip_gains_room)", () => {
    const wrong: string[] = [];
    for (const seen of [true, false])
      for (const here of range(SPAN))
        for (const there of range(SPAN))
          for (const height of range(SPAN)) {
            if (opensOn(seen, here, there, height) !== "other") continue;
            if (!(here < height && here < there)) wrong.push(String([seen, here, there, height]));
          }
    expect(wrong).toEqual([]);
  });
});
