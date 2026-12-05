// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { sliderOf } from "./slider";

const RANGE = { min: 0, max: 60, step: 5 };
const figure = (at: number): string => `${String(at)}%`;

describe("sliderOf", () => {
  test("with no figure the thumb rests at the start and nothing is said", () => {
    const look = sliderOf({
      label: "blend",
      range: RANGE,
      at: null,
      figure,
      onMove: () => undefined,
    });
    expect([look.shown, look.wire.value, look.wire["aria-valuetext"]]).toEqual(["", 0, undefined]);
  });
});
