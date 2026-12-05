// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get, readable } from "./store";

import { Address, Seq, Tag } from "../wire";
import type { Answer, Command } from "../wire";
import type { Asking } from "./asking";
import { keepTags } from "./tags";

const CITY = Address.make("harbour");
const MAYOR_ROOM = Address.make("hall/mayor");
const at = (began: number): { city: Address; room: Address; began: Seq } => ({
  city: CITY,
  room: MAYOR_ROOM,
  began: Seq.make(began),
});
const tags = (...words: string[]): Tag[] => words.map((word) => Tag.make(word));

describe("the tags a person gives sessions", () => {
  test("the city's answer is what the page holds, and a change is drawn once it is sent", () => {
    const sent: Command[] = [];
    let live = true;
    const answer: Answer = { preferences: { tags: [{ ...at(3), tags: tags("bug") }] } };
    const asking: Asking = {
      ask: () => readable<Answer | undefined>(answer),
      refresh: () => undefined,
      answered: () => undefined,
      invalidate: () => undefined,
      reconnected: () => undefined,
      resumed: () => undefined,
    };
    const kept = keepTags({
      asking,
      command: (command) => {
        if (live) sent.push(command);
        return live;
      },
    });
    expect(get(kept.held)).toEqual([{ ...at(3), tags: tags("bug") }]);
    expect(kept.retag({ ...at(3), tags: tags("bug", "pin") })).toBe(true);
    expect(get(kept.held)).toEqual([{ ...at(3), tags: tags("bug", "pin") }]);
    expect(
      sent.map((frame) => ("put_preferences" in frame ? frame.put_preferences.patch : null)),
    ).toEqual([{ tags: { ...at(3), tags: tags("bug", "pin") } }]);
    live = false;
    expect(kept.retag({ ...at(3), tags: [] })).toBe(false);
    expect(get(kept.held)).toEqual([{ ...at(3), tags: tags("bug", "pin") }]);
  });
});
