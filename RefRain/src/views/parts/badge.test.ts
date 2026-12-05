// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { badgeOf, CAP } from "./badge";

describe("a count badge", () => {
  test("draws nothing at zero, the number up to its cap, and cap+ past it", () => {
    expect(badgeOf({ count: 0 })).toBeUndefined();
    expect(badgeOf({ count: 7 })).toEqual({
      form: "count",
      text: "7",
      tier: "alert",
      quiet: { "aria-hidden": "true" },
    });
    expect(badgeOf({ count: CAP + 1 })).toMatchObject({ text: `${String(CAP)}+` });
    expect(badgeOf({ count: 10, cap: 9, weight: "live" })).toMatchObject({
      text: "9+",
      tier: "live",
    });
  });
});
