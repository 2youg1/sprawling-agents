// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { noticeTitle } from "./notice_title";

describe("the heading of a timeout", () => {
  test("of a request the city cut keeps the code's own sentence", () => {
    expect(noticeTitle("en", "E_TIMEOUT", "api.example.test")).toBe(
      "this took too long and was cut",
    );
  });
});
