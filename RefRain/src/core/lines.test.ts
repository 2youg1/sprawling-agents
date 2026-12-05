// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { SEQUENCE_MS, initialTyped, lineWalker } from "./lines";
import type { Pressed } from "./press";

function press(key: string, held: Partial<Pressed> = {}): Pressed {
  return {
    key,
    ctrlKey: false,
    metaKey: false,
    shiftKey: false,
    altKey: false,
    target: "page",
    ...held,
  };
}

describe("walking the lines of a list", () => {
  test("gg is two g inside the sequence time, and only then", () => {
    const walk = lineWalker();
    expect([walk(press("g"), 0), walk(press("g"), SEQUENCE_MS)]).toEqual([null, "line.first"]);
    expect([walk(press("g"), 5000), walk(press("g"), 5000 + SEQUENCE_MS + 1)]).toEqual([
      null,
      null,
    ]);
  });
});

describe("first letters", () => {
  test("are asked for by one letter or digit typed on the page with no modifier", () => {
    expect(initialTyped(press("K", { shiftKey: true }))).toBe("k");
    expect(initialTyped(press("3"))).toBe("3");
    expect(initialTyped(press("k", { target: "field" }))).toBeNull();
    expect(initialTyped(press("k", { ctrlKey: true }))).toBeNull();
    expect(initialTyped(press("Enter"))).toBeNull();
  });
});
