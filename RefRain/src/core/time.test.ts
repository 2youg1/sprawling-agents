// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { hhmmssms, ymd } from "./time";

describe("a ledger instant", () => {
  test("the screen writes the reader's own day and time of day, padded", () => {
    const at = new Date(2026, 9, 2, 3, 4, 5, 7).getTime();
    expect([ymd(at), hhmmssms(at)]).toEqual(["2026-10-02", "03:04:05.007"]);
  });
});
