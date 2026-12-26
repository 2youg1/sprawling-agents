// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import table from "../lang.json";
import { fill, say } from "./lang";

describe("lang", () => {
  test("conditions are literal text in a preview, never replacement patterns or more slots", () => {
    const goal = "preserve $& and $$ and {room}";
    expect(fill(say("en", "talk_criteria_summary"), { goal })).toBe("Done when · " + goal);
    expect(fill(say("zh", "talk_criteria_summary"), { goal })).toBe("完成条件 · " + goal);
    expect(fill("{goal} / {room} / {goal} / {other}", { goal, room: "lab" })).toBe(
      goal + " / lab / " + goal + " / {other}",
    );
  });

  const term = (phrase: string) =>
    phrase.startsWith("/") || phrase.startsWith("{") || (!/\s/.test(phrase) && phrase.length <= 12);

  test("nothing is left untranslated or left as English by accident", () => {
    for (const [key, phrase] of Object.entries(table)) {
      expect(phrase.en.trim(), `${key} has no English`).not.toBe("");
      expect(phrase.zh.trim(), `${key} has no Chinese`).not.toBe("");
      if (!term(phrase.en)) {
        expect(phrase.zh, `${key} was copied rather than translated`).not.toBe(phrase.en);
      }
    }
  });
});
