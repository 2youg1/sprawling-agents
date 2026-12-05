// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { sectionsLookOf } from "./sections";

const SECTIONS = [
  { key: "plan", label: "Plan" },
  { key: "commits", label: "Commits" },
  { key: "skills", label: "Skills" },
] as const;

describe("the building index", () => {
  test("while the tree's pick fills the middle column no entry is current", () => {
    const look = sectionsLookOf(SECTIONS, null, () => undefined);
    expect(
      look.entries.some((entry) => entry.current || entry.wire["aria-current"] !== undefined),
    ).toBe(false);
  });
});
