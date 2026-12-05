// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { landing, taken, type Step, type Target } from "./row";

const STEPS: readonly Step[] = ["next", "previous", "first", "last"];
const KEYS = ["ArrowDown", "ArrowUp", "Home", "End", "Tab", "Enter", "j"] as const;
const FIELDS: readonly Target[] = ["text", "select", "editable"];

function rows(total: number): readonly number[] {
  return Array.from({ length: total }, (_unused, at) => at);
}

describe("which keys the list takes", () => {
  test("a field keeps every key", () => {
    for (const target of FIELDS) {
      expect(KEYS.map((key) => taken(target, key))).toEqual(KEYS.map(() => null));
    }
  });
});

describe("where a step lands", () => {
  test("a step stays inside the list from every row", () => {
    for (const total of [1, 2, 7]) {
      for (const from of rows(total)) {
        for (const step of STEPS) {
          const at = landing(rows(total), step, from);
          expect(at === undefined || (at >= 0 && at < total)).toBe(true);
        }
      }
    }
  });
});
