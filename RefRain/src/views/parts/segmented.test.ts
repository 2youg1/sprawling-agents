// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import {
  landing,
  lookOf,
  type CellLook,
  type Choice,
  type Group,
  type Hands,
  type HoldCell,
  type SegmentedLook,
  type SegmentedProps,
} from "./segmented";

type Api = "chat" | "responses" | "messages";

const OPEN_AI: Group = { label: "OpenAI", tone: "plain" };
const ANTHROPIC: Group = { label: "Anthropic", tone: "alert" };

const CHAT: Choice<Api> = { value: "chat", label: "chat", group: OPEN_AI };
const RESPONSES: Choice<Api> = {
  value: "responses",
  label: "responses",
  group: OPEN_AI,
  why: "next version",
};
const MESSAGES: Choice<Api> = { value: "messages", label: "messages", group: ANTHROPIC };
const DIALECTS: readonly Choice<Api>[] = [CHAT, RESPONSES, MESSAGES];

const PLAIN: readonly Choice<Api>[] = [
  { value: "chat", label: "chat" },
  { value: "responses", label: "responses" },
  { value: "messages", label: "messages" },
];

const REFUSED: readonly Choice<Api>[] = PLAIN.map((choice) => ({ ...choice, why: "next version" }));

describe("a key lands where the APG Radio Group table says", () => {
  test("space selects the focused cell, and enter is left to the button's own click", () => {
    expect([landing(PLAIN, 1, " "), landing(PLAIN, 1, "Enter"), landing(PLAIN, 1, "Home")]).toEqual(
      [1, undefined, undefined],
    );
  });
});

interface Seat {
  readonly picked: Api[];
  readonly focused: Api[];
  readonly hands: Hands<Api>;
}

function seat(): Seat {
  const picked: Api[] = [];
  const focused: Api[] = [];
  const holds = new Map<Api, HoldCell>();
  return {
    picked,
    focused,
    hands: {
      focus: (value) => {
        focused.push(value);
      },
      hold: (value) => {
        const kept = holds.get(value);
        if (kept !== undefined) return kept;
        const made: HoldCell = () => undefined;
        holds.set(value, made);
        return made;
      },
    },
  };
}

function drawn(
  at: Seat,
  held: Api | null,
  options: readonly Choice<Api>[] = DIALECTS,
): SegmentedLook {
  const props: SegmentedProps<Api> = {
    label: "dialect",
    options,
    held,
    onPick: (value) => {
      at.picked.push(value);
    },
  };
  return lookOf(props, "s1", at.hands);
}

function cells(look: SegmentedLook): readonly CellLook[] {
  return look.bands.flatMap((band) => band.cells);
}

function press(key: string): {
  readonly event: { key: string; preventDefault: () => void };
  taken: () => boolean;
} {
  let prevented = false;
  return {
    event: {
      key,
      preventDefault: () => {
        prevented = true;
      },
    },
    taken: () => prevented,
  };
}

describe("the wire bags carry the key table to any look", () => {
  test("the track is one named radiogroup, and every cell a radio", () => {
    const look = drawn(seat(), "chat");
    expect(look.group).toEqual({ role: "radiogroup", "aria-label": "dialect" });
    expect(cells(look).map((cell) => cell.wire.role)).toEqual(["radio", "radio", "radio"]);
  });

  test("an arrow selects the next choosable cell, asks for focus there, and takes the key", () => {
    const at = seat();
    const key = press("ArrowRight");
    cells(drawn(at, "chat"))[0]?.wire.onKeyDown(key.event);
    expect({ picked: at.picked, focused: at.focused, taken: key.taken() }).toEqual({
      picked: ["messages"],
      focused: ["messages"],
      taken: true,
    });
  });

  test("the held cell is checked, and a refused cell is disabled and described by its reason", () => {
    const look = drawn(seat(), "messages");
    expect(
      cells(look).map((cell) => ({
        state: cell.state,
        checked: cell.wire["aria-checked"],
        disabled: cell.wire["aria-disabled"],
        described: cell.wire["aria-describedby"],
        why: cell.why,
      })),
    ).toEqual([
      { state: "free", checked: "false", disabled: "false", described: undefined, why: undefined },
      {
        state: "refused",
        checked: "false",
        disabled: "true",
        described: "s1-why-1",
        why: { id: "s1-why-1", text: "next version" },
      },
      { state: "held", checked: "true", disabled: "false", described: undefined, why: undefined },
    ]);
  });

  test("exactly one cell is a tab stop, the one tabStop names", () => {
    const stops = (held: Api | null, options: readonly Choice<Api>[]): readonly number[] =>
      cells(drawn(seat(), held, options)).map((cell) => cell.wire.tabindex);
    expect([stops("messages", DIALECTS), stops(null, DIALECTS), stops("chat", REFUSED)]).toEqual([
      [-1, -1, 0],
      [0, -1, -1],
      [0, -1, -1],
    ]);
  });
});
