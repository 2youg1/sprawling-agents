// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { regionBetween } from "./pdf_anchor";

describe("PDF page coordinates", () => {
  test("reverse drag selects the same area on the page", () => {
    const topLeft = { x: 0.25, y: 0.125 };
    const bottomRight = { x: 0.75, y: 0.5 };
    expect(regionBetween(bottomRight, topLeft)).toEqual({
      x: 0.25,
      y: 0.125,
      width: 0.5,
      height: 0.375,
    });
  });
});
