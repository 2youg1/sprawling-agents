// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { offered } from "./skill_libraries";

describe("a skill library a person points at", () => {
  test("a relative path and the bare home marker are refused before the frame leaves", () => {
    expect([offered("skills"), offered("."), offered("~"), offered("~/")]).toEqual([
      { kind: "refused", why: "skill_mount_relative" },
      { kind: "refused", why: "skill_mount_relative" },
      { kind: "refused", why: "skill_mount_home" },
      { kind: "refused", why: "skill_mount_home" },
    ]);
  });
});
