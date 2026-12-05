// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { say } from "../../core/lang";
import { bodyId, stepLookOf } from "./step";

describe("a step's head", () => {
  test("it controls its body, says whether it is open, and says where the step stands", () => {
    let pressed = 0;
    const look = stepLookOf(
      {
        step: "dependencies",
        at: 1,
        standing: "skipped",
        open: true,
        id: "w-dependencies",
        lang: "en",
      },
      () => {
        pressed += 1;
      },
    );
    look.wire.onclick();
    expect({ ...look, wire: { ...look.wire, onclick: undefined } }).toEqual({
      number: "02",
      title: say("en", "guide_step_dependencies"),
      standing: "skipped",
      word: say("en", "guide_standing_skipped"),
      wire: {
        id: "w-dependencies",
        type: "button",
        "aria-expanded": true,
        "aria-controls": bodyId("w-dependencies"),
        onclick: undefined,
      },
    });
    expect(pressed).toBe(1);
  });
});
