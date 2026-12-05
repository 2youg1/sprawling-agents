// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { TIERS } from "../core/prefs";
import { layersKey } from "./edge";
import type { LayersHands } from "./edge";

const HANDS: LayersHands = {
  press: () => undefined,
  release: () => undefined,
  click: () => undefined,
};

const chord = (name: string): string => `${name} [chord]`;

describe("the layers key", () => {
  test("names the tier it is in and holds that tick alone", () => {
    for (const tier of TIERS) {
      const look = layersKey(tier, "en", chord, HANDS);
      const name = look.key.as === "button" ? look.key.wire["aria-label"] : undefined;
      expect(name).toBe(`layers · ${tier}`);
      expect(look.hint).toBe(`layers · ${tier} [chord]`);
      expect(look.foot).toEqual({
        kind: "tiers",
        ticks: TIERS.map((each) => ({ key: each, held: each === tier })),
      });
    }
  });
});
