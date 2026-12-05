// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { landing, panelStop } from "./tab_navigation";

const SIZES = [1, 2, 3, 4, 5, 6, 7, 8];
const positions = (total: number): readonly number[] =>
  Array.from({ length: total }, (_, at) => at);

describe("a key lands inside the set, as the model walks it", () => {
  test("every arrow, Home and End lands on a tab of the set", () => {
    for (const total of SIZES) {
      for (const at of positions(total)) {
        for (const key of ["ArrowRight", "ArrowLeft", "Home", "End"]) {
          const to = landing(total, at, key);
          expect(to ?? -1).toBeGreaterThanOrEqual(0);
          expect(to ?? total).toBeLessThan(total);
        }
      }
    }
  });
});

describe("the browser's tab stops and labels", () => {
  test("the shown panel is a tab stop while nothing inside can hold focus", () => {
    expect([panelStop(true, false), panelStop(true, true), panelStop(false, false)]).toEqual([
      0,
      undefined,
      undefined,
    ]);
  });
});
