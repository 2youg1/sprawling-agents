// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { answer, claims, lookOf, rowId } from "./combobox";
import type { Answer, Choice, ComboboxLook, ComboboxView, Hands, Layer, Pressed } from "./combobox";

const CHOICES: readonly Choice[] = [
  { value: "deepseek-v4", label: "deepseek-v4", note: "128k" },
  { value: "glm-5", label: "glm-5", note: "200k" },
  { value: "kimi-k3", label: "kimi-k3", note: "256k" },
];

const settled = (key: string): Pressed => ({ key, isComposing: false });

interface Record {
  readonly acted: Answer[];
  readonly typed: string[];
  readonly pointed: number[];
  readonly taken: string[];
}

function wired(
  layer: Layer,
  cursor: number,
  value: string | null = null,
): { look: ComboboxLook; record: Record } {
  const record: Record = { acted: [], typed: [], pointed: [], taken: [] };
  const hands: Hands = {
    toggle: () => undefined,
    act: (answered) => record.acted.push(answered),
    type: (query) => record.typed.push(query),
    point: (at) => record.pointed.push(at),
    take: (choice) => record.taken.push(choice.value),
    leave: () => undefined,
  };
  const view: ComboboxView = {
    props: {
      label: "Model",
      placeholder: "Search",
      empty: "No match",
      choices: CHOICES,
      value,
      onPick: () => undefined,
    },
    uid: "c1",
    layer,
    query: "",
    cursor,
    rows: CHOICES,
    side: "below",
  };
  return { look: lookOf(view, hands), record };
}

type Typing = "settled" | "composing";

function pressing(
  key: string,
  typing: Typing = "settled",
): {
  readonly key: string;
  readonly isComposing: boolean;
  readonly prevented: () => boolean;
  preventDefault(): void;
} {
  let prevented = false;
  return {
    key,
    isComposing: typing === "composing",
    prevented: () => prevented,
    preventDefault: () => {
      prevented = true;
    },
  };
}

describe("the key table", () => {
  test("Enter takes the cursor row and Escape closes back to the trigger (enter_adopts_the_cursor, escape_closes_and_keeps_the_value)", () => {
    expect(answer(settled("Enter"), "field", 1, 3)).toEqual({ kind: "take" });
    expect(answer(settled("Escape"), "field", 1, 3)).toEqual({ kind: "close", focus: "opener" });
    expect(claims(answer(settled("Escape"), "field", 1, 3))).toBe(true);
  });
});

describe("the value a look is given", () => {
  test("a key pressed while an input method composes is the input method's, so the confirming Enter takes no row (only_settled_keys_act)", () => {
    const { look, record } = wired("open", 1);
    const presses = ["Enter", "ArrowDown", "Escape"].map((key) => pressing(key, "composing"));
    for (const each of presses) look.search.onkeydown(each);
    expect(record.acted.map((each) => each.kind)).toEqual(["pass", "pass", "pass"]);
    expect(presses.map((each) => each.prevented())).toEqual([false, false, false]);
  });

  test("aria-selected marks the value in force and the search box names the cursor", () => {
    const { look } = wired("open", 2, "glm-5");
    expect(
      look.options.map((each) => [each.wire["aria-selected"], each.chosen, each.cursor]),
    ).toEqual([
      [false, false, false],
      [true, true, false],
      [false, false, true],
    ]);
    expect(look.search["aria-activedescendant"]).toBe(rowId("c1", 2));
    expect(look.options.at(2)?.wire.id).toBe(rowId("c1", 2));
    expect(look.search["aria-controls"]).toBe(look.list.id);
    expect(look.search["aria-expanded"]).toBe(true);
    expect([look.face, look.unset, look.faceStyle]).toEqual(["glm-5", false, undefined]);
  });

  test("a closed popup names no cursor, takes no focus, and is not built before it first opens", () => {
    const shut = wired("shut", 1).look;
    expect([
      shut.search["aria-activedescendant"],
      shut.search["aria-expanded"],
      shut.layer?.inert,
    ]).toEqual([undefined, false, true]);
    expect(shut.options.some((each) => each.cursor)).toBe(false);
    expect(wired("unopened", 0).look.layer).toBeUndefined();
    expect([wired("unopened", 0).look.face, wired("unopened", 0).look.unset]).toEqual([
      "Search",
      true,
    ]);
  });
});
