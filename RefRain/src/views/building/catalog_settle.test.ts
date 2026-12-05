// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Exposure } from "../../wire";
import { settleSave } from "./catalog";
import type { Selection } from "./catalog";

function selection(
  reading: readonly string[],
  skills: Readonly<Record<string, Exposure>> = {},
): Selection {
  return {
    catalog: { tools: {}, namespaces: {}, skills },
    references: [],
    skillPins: {},
    readingRoom: reading,
  };
}

describe("settleSave", () => {
  test("a landed save acknowledges only a draft the person has not moved on from", () => {
    const sent = selection([]);
    expect(settleSave(sent, sent, sent, "building")).toEqual({
      landed: true,
      edited: false,
      saved: true,
    });
    const edited = selection(["guide"]);
    expect(settleSave(sent, edited, sent, "building")).toEqual({
      landed: true,
      edited: true,
      saved: false,
    });
    const earlier = selection(["other"]);
    expect(settleSave(earlier, sent, sent, "building").landed).toBe(false);
  });
});
