// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { reachOf } from "./staleness";

describe("a write reaches the answer that reads it back", () => {
  test("a record that writes none of them leaves them held", () => {
    expect(reachOf("identity", "model_returned")).toBe("none");
    expect(reachOf("config", "model_returned")).toBe("none");
    expect(reachOf("automation", "rules_changed")).toBe("none");
  });
});
