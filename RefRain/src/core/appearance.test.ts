// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { get } from "./store";

import { FACES, FEATURES, featuresOffered } from "./appearance";
import { loadPreferences } from "./prefs";
import { memory } from "./rows";

describe("the fallback chain", () => {
  const FIRST = "sprawling.appearance.fallback1";
  const SECOND = "sprawling.appearance.fallback2";

  test("keeps the order it was given, drops nothing between, and has no row for an empty slot", () => {
    const rows = memory();
    const door = loadPreferences(rows, "en");
    const look = get(door.held).appearance;
    door.setAppearance({ ...look, fallbacks: ["Maple Mono NF CN", "Noto Sans SC"] });
    expect(get(loadPreferences(rows, "en").held).appearance.fallbacks).toEqual([
      "Maple Mono NF CN",
      "Noto Sans SC",
    ]);
    rows.removeItem(FIRST);
    expect(get(loadPreferences(rows, "en").held).appearance.fallbacks).toEqual(["Noto Sans SC"]);
    rows.removeItem(SECOND);
    expect(rows.getItem(FIRST)).toBeNull();
    expect(get(loadPreferences(rows, "en").held).appearance.fallbacks).toEqual([]);
  });
});

describe("the type features", () => {
  test("are the faces' own declarations, and every one of them reaches the stylesheet", () => {
    const paper = featuresOffered(["paper"]);
    const maple = featuresOffered(["maple"]);
    expect([paper.size, maple.size]).toEqual([FEATURES.length, 3]);
    expect([featuresOffered(["system"]).size, featuresOffered(["custom"]).size]).toEqual([0, 0]);
    const css = readFileSync(
      fileURLToPath(new URL("../theme/preference.css", import.meta.url)),
      "utf8",
    );
    for (const feature of [...paper, ...maple]) {
      expect(css).toContain(`data-features~="${feature}"`);
    }
    for (const face of FACES.filter((each) => each !== "custom")) {
      expect(css).toContain(`data-sans="${face}"`);
      expect(css).toContain(`data-mono="${face}"`);
    }
  });
});

describe("the ratios that set a line", () => {
  const LEADING = "sprawling.appearance.line_height";
  const TRACKING = "sprawling.appearance.tracking";
  const WEIGHT = "sprawling.appearance.weight";

  test("are drawn at the theme's own posture until the person states one, and read back inside their floors", () => {
    const rows = memory();
    expect(get(loadPreferences(rows, "en").held).appearance).toMatchObject({
      lineHeight: null,
      tracking: null,
      weight: "regular",
    });
    rows.setItem(LEADING, "1750");
    rows.setItem(TRACKING, "-10");
    rows.setItem(WEIGHT, "medium");
    expect(get(loadPreferences(rows, "en").held).appearance).toMatchObject({
      lineHeight: 1750,
      tracking: -10,
      weight: "medium",
    });
    rows.setItem(LEADING, "900");
    rows.setItem(TRACKING, "-500");
    rows.setItem(WEIGHT, "bold");
    expect(get(loadPreferences(rows, "en").held).appearance).toMatchObject({
      lineHeight: null,
      tracking: null,
      weight: "regular",
    });
  });
});
