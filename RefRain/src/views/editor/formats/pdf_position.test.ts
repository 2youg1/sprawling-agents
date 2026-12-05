// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";

import { PdfPageHeights } from "./pdf_position";

test("the first measured page estimates unknown heights without moving an anchor to another page", () => {
  const heights = new PdfPageHeights(2_000);
  const width = 360;
  const gap = 16;
  const page = 1_900;
  heights.measure(page, { width: 400, height: 600 });
  expect(heights.top(page, width, gap)).toBe((page - 1) * (540 + gap));

  heights.measure(1, { width: 600, height: 400 });
  heights.measure(100, { width: 400, height: 800 });
  const top = heights.top(page, width, gap);
  expect(top).toBe((page - 1) * (540 + gap) + (240 - 540) + (720 - 540));
  expect(heights.position(top + 135, width, gap)).toEqual({ page, offset: 0.25 });
  expect(heights.top(2_001, width, gap) - heights.top(2_000, width, gap)).toBe(540 + gap);
});
