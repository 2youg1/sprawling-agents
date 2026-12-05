// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import assert from "node:assert/strict";
import { get } from "./store";

import { keptRows, memory, type Rows } from "./rows";

function unkeptIn(door: Rows): readonly string[] {
  return [...get(door.unkept)];
}

describe("a row the browser would not keep", () => {
  test("keeps readable old values and lets a rejected update take precedence in the tab", () => {
    const durable = memory();
    durable.setItem("option", "old");
    let blocked = true;
    const door = keptRows(() => ({
      getItem: durable.getItem,
      setItem: (key, value) => {
        assert(!blocked, "read only");
        durable.setItem(key, value);
      },
      removeItem: durable.removeItem,
    }));
    expect(door.getItem("option")).toBe("old");
    door.setItem("option", "draft");
    expect(door.getItem("option")).toBe("draft");
    expect(door.storedItem("option")).toBe("old");
    durable.setItem("option", "from another tab");
    expect(door.storedItem("option")).toBe("from another tab");
    expect(unkeptIn(door)).toEqual(["option"]);
    blocked = false;
    door.setItem("option", "draft");
    expect(durable.getItem("option")).toBe("draft");
    expect(unkeptIn(door)).toEqual([]);
  });

  test("undo can uncover the last stored draft without replacing another tab's update", () => {
    const durable = memory();
    const key = "sprawling.draft.lab";
    durable.setItem(key, "saved draft");
    let writes = 0;
    const door = keptRows(() => ({
      ...durable,
      setItem: () => {
        writes += 1;
        JSON.parse("");
      },
      removeItem: () => {
        writes += 1;
        JSON.parse("");
      },
    }));
    door.setItem(key, "rejected edit");
    expect([door.getItem(key), unkeptIn(door)]).toEqual(["rejected edit", [key]]);
    durable.setItem(key, "new draft from another tab");
    door.forgetPending(key);
    expect([door.getItem(key), unkeptIn(door), writes]).toEqual([
      "new draft from another tab",
      [],
      1,
    ]);
  });
});
