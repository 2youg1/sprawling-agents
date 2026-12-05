// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Clock } from "./refusal";
import { held, released } from "./refusal";

const FRESH: Clock = { left: 8_000, since: 0, holders: [] };

describe("a toast's clock", () => {
  test("a holder that is not holding changes nothing", () => {
    expect(released(FRESH, "focus", 5_000)).toEqual({ clock: FRESH, runs: false });
    const pointed = held(FRESH, "pointer", 2_000);
    expect(held(pointed, "pointer", 5_000)).toEqual(pointed);
  });
});
