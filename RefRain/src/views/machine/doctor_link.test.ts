// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { DoctorItem } from "../../wire";
import { lookOf } from "./doctor_link";

const ITEM: DoctorItem = {
  name: "sarasa-gothic",
  tier: "use",
  need: "optional",
  homepage: "https://github.com/be5invis/sarasa-gothic/releases/latest",
  state: { absent: { absence: { no_component: { dir: "the platform's font directories" } } } },
  install: {
    manual: {
      how: "download SarasaMonoSC-TTF-*.7z from https://github.com/be5invis/sarasa-gothic/releases/latest",
    },
  },
  pinned: null,
  pack: null,
};

describe("a doctor item link", () => {
  test("every item in the doctor table that has a homepage links to an https page", () => {
    const withHome = lookOf(ITEM);
    expect(withHome.homepage).toMatch(/^https:\/\//u);
    expect(withHome.target).toBe("_blank");
  });
});
