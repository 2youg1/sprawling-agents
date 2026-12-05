// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { behind } from "./versions";

describe("behind", () => {
  test("never calls a version behind when either side has no number", () => {
    expect([behind(null, "1.0.0"), behind("1.0.0", null), behind("nightly", "1.0.0")]).toEqual([
      false,
      false,
      false,
    ]);
  });
});
