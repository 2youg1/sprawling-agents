// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf } from "./progress";

describe("a progress bar", () => {
  test("without an end states neither value and is busy", () => {
    for (const total of [0, -1]) {
      expect(lookOf({ label: "files walked", done: 3, total })).toEqual({
        bar: {
          role: "progressbar",
          "aria-label": "files walked",
          "aria-valuemin": 0,
          "aria-busy": "true",
        },
        reached: undefined,
      });
    }
  });
});
