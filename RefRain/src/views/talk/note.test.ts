// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { handbackLook, named, replyWaitLook } from "./note";

const ROOM = named("tests", "#/talk/shop/tests");

describe("a note's row", () => {
  test("a handback names who confirmed the run ended without claiming a project check", () => {
    const finished = { finished: { verified_by: "city" } };
    expect(handbackLook("en", ROOM, finished, "12:00").pieces[2]?.text).toBe(
      "run finished (confirmed by city)",
    );
    expect(handbackLook("zh", ROOM, finished, "12:00").pieces[2]?.text).toBe(
      "运行结束（由 city 确认）",
    );
    const because = "The plan was refused.\nshop/release waits for shop/docs (owner: shop/main).";
    const stopped = handbackLook("zh", ROOM, { stopped: { because } }, "12:00");
    expect(stopped.pieces[0]).toEqual(ROOM);
    expect(stopped.pieces[2]).toEqual({
      kind: "words",
      ink: "alert",
      text: `停下，因为 ${because}`,
    });
  });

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
