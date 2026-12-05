// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { runSpend } from "./pricing";

describe("the facts row reads a run's spend only when a run is moving", () => {
  test("no run moving says nothing, even when the cost answer is unavailable", () => {
    expect(runSpend({ kind: "unavailable", query: "cost", reason: null }, null)).toEqual({
      kind: "none",
    });
  });
});
