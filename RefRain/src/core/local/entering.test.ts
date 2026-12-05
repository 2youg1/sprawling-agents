// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { mayHaveDoor, openCodeIn } from "./entering";

describe("the open code", () => {
  test("is read from the fragment /web writes, and from nothing else", () => {
    expect(
      ["#open=c0de", "#open=", "#/talk/hall%2Fmayor", "", "#token=c0de"].map(openCodeIn),
    ).toEqual(["c0de", null, null, null, null]);
  });

  test("is looked for only where this machine's door can be", () => {
    expect(["http:", "https:", "file:"].map(mayHaveDoor)).toEqual([true, false, false]);
  });
});
