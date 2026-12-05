// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "./store";

import { loadPreferences } from "./prefs";
import type { Preferences } from "./prefs";
import { memory } from "./rows";

const STATED: Preferences = {
  lang: "zh",
  welcomed: true,
  panel: false,
  tier: "panorama",
  appearance: {
    lighting: "light",
    neutralPalette: true,
    palette: null,
    sans: "system",
    mono: "custom",
    sansStack: "Iosevka",
    monoStack: "Iosevka Term",
    reading: "libron",
    fallbacks: ["Maple Mono NF CN"],
    features: ["slashed_zero"],
    body: 17,
    lineHeight: 1750,
    tracking: -10,
    weight: "medium",
    density: "compact",
    chroma: "off",
    motion: "on",
    glass: "off",
    blend: 45,
  },
  proxying: "always",
  notifying: "on",
  showing: "results",
  theme: { tokens: { "--color-accent": "#3366ff" }, css: ":root { color-scheme: dark }" },
};

describe("who is keeping these", () => {
  test("a change made after the city answered leaves the city the keeper", () => {
    const door = loadPreferences(memory(), "en");
    door.adopt(STATED, []);
    door.setProxying("never");
    expect(get(door.keeper)).toBe("city");
    expect(get(door.held).proxying).toBe("never");
  });
});

describe("the two families read by name", () => {
  test("a draft is kept per place a person writes", () => {
    const door = loadPreferences(memory(), "en");
    door.setDraft("hall/mayor", "half a sentence");
    door.setDraft("hall/clerk", "another");
    expect(door.draft("hall/mayor")).toBe("half a sentence");
    expect(door.draft("hall/clerk")).toBe("another");
    expect(door.draft("hall/nobody")).toBe("");
  });
});
