// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { treeRowWire, type TreeMark } from "./tree_row";

describe("a row of the building's tree", () => {
  test("a folder says whether it stands open", () => {
    const open: TreeMark = { kind: "directory", open: true };
    const shut: TreeMark = { kind: "directory", open: false };
    expect(treeRowWire(open, () => undefined)["aria-expanded"]).toBe(true);
    expect(treeRowWire(shut, () => undefined)["aria-expanded"]).toBe(false);
  });
});
