// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { answered, sent } from "./saving";

describe("a settings card's save", () => {
  test("is saved only when the city answers with another version", () => {
    const saving = sent("v1");
    expect(answered(saving, "v1")).toEqual(saving);
    expect(answered(saving, "v2")).toEqual({ kind: "saved" });
  });
});
