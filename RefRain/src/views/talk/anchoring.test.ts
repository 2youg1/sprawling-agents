// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { anchorAt } from "./anchoring";
import type { Foot, Moment } from "./anchoring";

function foot(distance: number): Moment {
  const measured: Foot = { scrollTop: 0, clientHeight: 240, scrollHeight: 240 + distance };
  return { kind: "scrolled", foot: measured };
}

describe("where the conversation view is anchored", () => {
  test("a stretch past the foot follows", () => {
    expect(anchorAt(foot(-24))).toBe("follow");
  });
});
