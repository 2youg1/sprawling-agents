// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, Seq, TimeMs, Tokens, UsdMicros } from "../../wire";
import type { Turn } from "../../wire";
import { lookOf } from "./head";
import type { HeadProps } from "./head";

const TURN: Turn = {
  calls: [],
  notes: [],
  number: 1,
  opened: Seq.make(1),
  t: TimeMs.make(1_000),
  timing: "measured",
  model: "large-1",
  used: { input: Tokens.make(1_200), output: Tokens.make(80), cached: null },
  spent: UsdMicros.make(40_000),
};

const KNOWN: HeadProps = {
  turns: [TURN],
  doing: { kind: "frozen", completion: "done" },
  closing: { at: TimeMs.make(61_000), completion: "done" },
  room: Address.make("shop/checkout"),
  dispatchedBy: "person",
  from: 1_000,
  to: 61_000,
};

describe("the run page's sheet", () => {
  test("an interrupted run is not labelled as a deliberate stop", () => {
    const closing = {
      at: TimeMs.make(7000),
      completion: "cancelled",
      cause: "process_died",
    } as const;
    expect(lookOf({ ...KNOWN, closing }, "en").cells[0]?.lines).toContainEqual({
      kind: "text",
      key: "completion",
      rank: "more",
      face: "words",
      text: "interrupted",
    });
  });

  test("one measured turn uses the singular label", () => {
    const spent = lookOf(KNOWN, "en").cells.find((cell) => cell.key === "spent");
    expect(spent?.lines.at(-1)?.key).toBe("turns");
    expect(spent?.lines.at(-1)).toMatchObject({ text: "1 turn" });
  });

  test("missing rounds cannot report zero turns, tokens or cost", () => {
    const held = lookOf({ ...KNOWN, turns: undefined }, "en");
    expect(held.cells.map((cell) => cell.key)).toEqual(["outcome", "took", "origin", "dispatched"]);
  });

  test("a fact the page does not know is left off rather than drawn empty", () => {
    const look = lookOf({ ...KNOWN, turns: [], room: null, dispatchedBy: null, from: null }, "en");
    expect(look.cells.map((cell) => cell.key)).toEqual(["outcome", "tokens", "spent"]);
  });
});
