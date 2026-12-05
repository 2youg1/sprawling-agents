// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { WORKBENCH } from "../core/workbench";
import { layoutOf } from "./workspace";

describe("layoutOf", () => {
  test("opening the right side moves talk left the same way in every tier", () => {
    for (const tier of ["zen", "blend", "panorama"] as const) {
      const open = layoutOf(tier, "open", WORKBENCH);
      expect(open.world).toBe("none");
      expect(open.panes).toEqual([]);
      expect(open.talk).toEqual([2, 8]);
      expect(open.right).toEqual([8, 13]);
    }
  });
});
