// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf } from "./path";

const WORDS = { reveal: "show in the file manager", inert: "this build cannot open it" };

describe("path wiring", () => {
  test("the text opens the path only when the page gave it somewhere to open", () => {
    let opened = 0;
    const look = lookOf(
      {
        path: "city/lab/notes.md",
        onOpen: () => {
          opened += 1;
        },
      },
      WORDS,
      () => undefined,
    );
    look.open?.onclick();
    expect([look.open?.type, opened]).toEqual(["button", 1]);
  });
});
