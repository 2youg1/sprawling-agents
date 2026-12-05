// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "./store";

import { loadPreferences } from "./prefs";
import { memory } from "./rows";
import type { PreferencePatch } from "../wire";

describe("the preferences the city keeps", () => {
  test("each named change but the tier is told to the city as its own patch", () => {
    const door = loadPreferences(memory(), "en");
    const told: PreferencePatch[] = [];
    door.tell((patch) => told.push(patch));
    const appearance = {
      ...get(door.held).appearance,
      body: 15,
      lighting: "dark" as const,
      neutralPalette: false,
      palette: "aurora_night" as const,
    };
    door.setLang("zh");
    door.setWelcomed(true);
    door.setPanel(false);
    door.setAppearance(appearance);
    door.setProxying("never");
    door.setChord("go.city", "accel+2");
    door.setTier("zen");
    door.setTheme({ tokens: { "--color-accent": "#3366ff" }, css: ".x {}" });

    expect(told).toEqual([
      { lang: "zh" },
      { welcomed: true },
      { panel: false },
      {
        appearance: {
          lighting: appearance.lighting,
          neutral_palette: false,
          palette: "aurora_night",
          sans: appearance.sans,
          mono: appearance.mono,
          sans_stack: appearance.sansStack,
          mono_stack: appearance.monoStack,
          reading: appearance.reading,
          fallbacks: appearance.fallbacks,
          features: appearance.features,
          body_px: 15,
          line_height: appearance.lineHeight,
          letter_spacing: appearance.tracking,
          weight: appearance.weight,
          density: appearance.density,
          chroma: appearance.chroma,
          motion: appearance.motion,
          glass: appearance.glass,
          blend_percent: appearance.blend,
        },
      },
      { proxying: "never" },
      { chord: { action: "go.city", spelled: "accel+2" } },
      { theme: { tokens: { "--color-accent": "#3366ff" }, css: ".x {}" } },
    ]);
  });
});
