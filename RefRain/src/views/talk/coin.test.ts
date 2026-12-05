// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf } from "./coin";

describe("the coin key's wiring", () => {
  test("every acting face names the command a press would send", () => {
    const looks = (["send", "stop", "idle"] as const).map((face) =>
      lookOf(face, "steer", "en", () => undefined),
    );
    expect(looks.map((look) => [look.wire.type, look.wire["aria-disabled"], look.command])).toEqual(
      [
        ["submit", undefined, "/steer"],
        ["button", undefined, "/stop"],
        ["submit", "true", undefined],
      ],
    );
  });
});
