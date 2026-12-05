// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { BoxHands, BoxState } from "./palette";
import { boxOf, carryPlaces, sessionPlaces } from "./palette";
import { Address, Seq, TimeMs } from "../wire";
import type { SessionLine } from "../wire";

interface Asked {
  readonly wrote: string[];
  readonly pointed: number[];
  picked: number;
}

function hands(): { readonly asked: Asked; readonly hands: BoxHands } {
  const asked: Asked = { wrote: [], pointed: [], picked: 0 };
  return {
    asked,
    hands: {
      write: (line) => asked.wrote.push(line),
      point: (at) => asked.pointed.push(at),
      pick: () => {
        asked.picked += 1;
      },
    },
  };
}

type Typing = "settled" | "composing";

function press(
  key: string,
  typing: Typing = "settled",
): {
  readonly key: string;
  readonly isComposing: boolean;
  prevented: boolean;
  readonly preventDefault: () => void;
} {
  const event = {
    key,
    isComposing: typing === "composing",
    prevented: false,
    preventDefault: () => {
      event.prevented = true;
    },
  };
  return event;
}

const AT: BoxState = {
  asking: "places",
  query: "",
  cursor: 1,
  count: 3,
  list: "p-list",
  lang: "en",
};

describe("the palette's box", () => {
  test("a key pressed while an input method composes is the input method's: Enter picks no row, Tab completes no verb", () => {
    const composing = hands();
    const keys = [
      press("Enter", "composing"),
      press("ArrowDown", "composing"),
      press("Tab", "composing"),
    ];
    for (const each of keys) boxOf({ ...AT, query: "/hal" }, composing.hands).onkeydown(each);
    expect(composing.asked).toEqual({ wrote: [], pointed: [], picked: 0 });
    expect(keys.map((each) => each.prevented)).toEqual([false, false, false]);
  });
});

describe("the sessions of the room main stands in", () => {
  const ROOM = Address.make("atlas/payments");
  const line = (began: number, name: string | null, preview: string | null): SessionLine => ({
    at: TimeMs.make(1_000),
    began: Seq.make(began),
    last: Seq.make(began + 5),
    runs: 1,
    name,
    preview,
    start: { opened: { carry: "nothing" } },
  });

  test("the current session goes to the room and an earlier one to its read-only view, each led by its number, the one shown saying so", () => {
    const places = sessionPlaces(
      { room: ROOM, viewing: Seq.make(23) },
      [line(40, "reconcile", null), line(23, null, "the ledger is short"), line(9, null, null)],
      "en",
      61_000,
    );
    expect(places).toEqual([
      {
        label: "#40 · reconcile",
        hint: "current session",
        to: { kind: "talk", address: ROOM },
        origin: null,
      },
      {
        label: "#23 · the ledger is short",
        hint: "shown now · 1 min ago",
        to: { kind: "talk", address: ROOM, session: Seq.make(23) },
        origin: null,
      },
      {
        label: "#9",
        hint: "session · 1 min ago",
        to: { kind: "talk", address: ROOM, session: Seq.make(9) },
        origin: null,
      },
    ]);
  });
});

describe("carrying this conversation to another room", () => {
  const at = (room: string): Address => Address.make(room);

  test("each room the city knows, and a new one typed in the box, says before it is pressed why it cannot take the conversation", () => {
    const places = carryPlaces({
      here: at("lab/parser"),
      rooms: [at("lab/parser"), at("lab"), at("lab/review"), at("docs/notes")],
      typed: at("lab/lexer"),
      working: (room) => room === at("lab/review"),
    });
    expect(places).toEqual([
      { to: at("lab/parser"), why: "palette_carry_here" },
      { to: at("lab"), why: "palette_carry_building" },
      { to: at("lab/review"), why: "palette_carry_busy" },
      { to: at("docs/notes"), why: undefined },
      { to: at("lab/lexer"), why: undefined },
    ]);
  });
});
