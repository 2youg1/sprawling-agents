// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf, type TipState } from "./tip";

const AT_REST: TipState = { uid: "s7", dismissed: false, reengage: () => undefined };

describe("the hint node", () => {
  test("takes the id a caller's wiring already wrote into aria-describedby", () => {
    const look = lookOf({ text: "halted", id: "s3-why" }, AT_REST);
    expect(look.hint.id).toBe("s3-why");
    expect(look.id).toBe("s3-why");
    expect(look.anchor).toBe("--tip-s3-why");
  });
});
