// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { WORKBENCH, readWorkbench, resized } from "./workbench";
import type { Workbench } from "./workbench";

const spans = (bench: Workbench): readonly number[] => bench.map((column) => column.span);

describe("a divider moves one pane's edge and no other", () => {
  test("the pane after the divider takes what the pane before it gave up", () => {
    expect(spans(resized(WORKBENCH, 0, 5))).toEqual([5, 4, 3]);
    expect(spans(resized(WORKBENCH, 1, 7))).toEqual([3, 7, 2]);
  });
});

describe("the row a browser keeps", () => {
  test("a row this build cannot read is the arrangement it ships with", () => {
    for (const raw of [
      null,
      "",
      "sessions:3 session:5",
      "sessions:3 sessions:5 commits:4",
      "sessions:1 session:7 commits:4",
      "sessions:3 session:5 commits:5",
      "sessions:3.5 session:4.5 commits:4",
      "sessions:x session:5 commits:4",
    ]) {
      expect(readWorkbench(raw)).toEqual(WORKBENCH);
    }
  });
});
