// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { contextOf, usedPercent } from "./gauge";

describe("contextOf with a building lock", () => {
  test("measures against min(model window, lock)", () => {
    const endpoints = [
      {
        models: [{ id: "ordinary", context_tokens: 200_000 }],
      },
    ];
    const turns = [{ model: "ordinary", used: { input: 50_000 } }];
    const reminders = { first: 30, second: 65 };
    const unlocked = contextOf(turns, endpoints, reminders, null);
    expect(unlocked).not.toBeNull();
    if (unlocked === null) return;
    expect(unlocked.window).toBe(200_000);
    expect(usedPercent(unlocked)).toBe(25);
    const locked = contextOf(turns, endpoints, reminders, 100_000);
    expect(locked).not.toBeNull();
    if (locked === null) return;
    expect(locked.window).toBe(100_000);
    expect(usedPercent(locked)).toBe(50);
  });
});
