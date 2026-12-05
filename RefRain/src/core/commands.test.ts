// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, Seq } from "../wire";
import { nameSession } from "./commands";

describe("the session menu's two verbs", () => {
  const room = Address.make("lab/bench");

  test("a name is sent trimmed, and an empty one takes the name back", () => {
    const frame = nameSession(room, Seq.make(41), "  wire audit ");
    expect("name_session" in frame ? { ...frame.name_session, idem: null } : null).toEqual({
      room,
      began: Seq.make(41),
      name: "wire audit",
      idem: null,
    });
    const cleared = nameSession(room, Seq.make(41), "   ");
    expect("name_session" in cleared ? cleared.name_session.name : null).toBe("");
  });
});
