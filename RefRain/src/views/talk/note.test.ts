// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { named, replyWaitLook } from "./note";

const ROOM = named("tests", "#/talk/shop/tests");

describe("a note's row", () => {
  test("an open wait says the time left, and once it is due says so in the alert ink", () => {
    expect(replyWaitLook("en", ROOM, 90_000, null)).toEqual({
      role: undefined,
      pieces: [
        { kind: "words", text: "waiting for a reply from", ink: "faint" },
        ROOM,
        { kind: "words", text: "· 1m 30s left", ink: "quiet" },
      ],
    });
    expect(replyWaitLook("en", ROOM, 0, undefined).pieces[2]).toEqual({
      kind: "words",
      text: "· past the deadline",
      ink: "alert",
    });
  });
});
