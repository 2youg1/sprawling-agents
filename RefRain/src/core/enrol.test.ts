// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { keyField, secretFor } from "./enrol";

describe("what a form keeps after an enrolment", () => {
  test("the stored reference is used only with the provider it was filed under", () => {
    const held = { provider: "example", reference: "secret:providers/example" };
    expect(secretFor(held, "example")).toBe("secret:providers/example");
    expect(secretFor(held, "openai")).toBeNull();
    expect(keyField(held, "openai")).toEqual({ kind: "empty" });
  });
});
