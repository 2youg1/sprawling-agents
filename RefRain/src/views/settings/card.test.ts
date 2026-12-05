// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { pressable } from "./card";
import { HELD, sent, waited } from "./saving";

describe("a settings card's foot", () => {
  test("lets the save be pressed again only when there is something to send", () => {
    const states = [
      HELD,
      { kind: "draft" } as const,
      sent("v1"),
      waited(sent("v1")),
      { kind: "saved" } as const,
    ];
    expect(states.map(pressable)).toEqual([false, true, false, true, false]);
  });
});
