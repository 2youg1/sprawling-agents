// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, B3Hash } from "../../wire";
import type { LayerDocument } from "../../wire";
import { actionsOf } from "./prompts";

const SHOP = Address.make("shop");
const VERSION = B3Hash.make("af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262");

function doc(
  at: string,
  part: Pick<LayerDocument, "kind" | "layer" | "state"> & Partial<LayerDocument>,
): LayerDocument {
  return { at: Address.make(at), version: VERSION, slot: "city", shipped: null, ...part };
}

describe("a prompt card's steps", () => {
  test("a project's conventions and a withheld one only open, and a withheld one does not", () => {
    const sent = doc("shop/AGENTS.md", {
      kind: "conventions",
      layer: "building",
      state: { sent: { bytes: 3 } },
    });
    const withheld = doc("shop/AGENTS.md", {
      kind: "conventions",
      layer: "building",
      state: { withheld: { why: "a directory" } },
    });
    expect([actionsOf(sent, SHOP), actionsOf(withheld, SHOP)]).toEqual([
      [{ kind: "open", path: "AGENTS.md" }],
      [],
    ]);
  });
});
