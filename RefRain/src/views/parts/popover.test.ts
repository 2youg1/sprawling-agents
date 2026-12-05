// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { PopoverColumn, PopoverRow } from "./popover";
import { keysOf, lookOf, pressed } from "./popover_wiring";
import type { Hands, Keyed, Place, PopoverLook, PopoverView } from "./popover_wiring";

const key = (name: string, shiftKey = false): Keyed => ({
  key: name,
  shiftKey,
  preventDefault: () => undefined,
});

function shapes(): readonly (readonly number[])[] {
  const out: number[][] = [];
  for (let lists = 1; lists <= 3; lists += 1) {
    const each = (prefix: number[]): void => {
      if (prefix.length === lists) {
        out.push(prefix);
        return;
      }
      for (let rows = 0; rows <= 4; rows += 1) each([...prefix, rows]);
    };
    each([]);
  }
  return out;
}

function places(rows: readonly number[]): readonly Place[] {
  return rows.flatMap((count, column) =>
    Array.from({ length: Math.max(1, count) }, (_, cursor) => ({ column, cursor })),
  );
}

function check(
  names: readonly string[],
  holds: (rows: readonly number[], from: Place, to: Place, name: string) => boolean,
): string[] {
  const wrong: string[] = [];
  for (const rows of shapes())
    for (const from of places(rows))
      for (const name of names) {
        const answer = pressed(from, key(name), rows);
        if (answer.kind !== "move" || !holds(rows, from, answer.to, name))
          wrong.push(`${name} at ${JSON.stringify(from)} in ${JSON.stringify(rows)}`);
      }
  return wrong;
}

const inside = (rows: readonly number[], to: Place): boolean =>
  to.column >= 0 &&
  to.column < rows.length &&
  to.cursor >= 0 &&
  to.cursor < Math.max(1, rows.at(to.column) ?? 0);

describe("the key table", () => {
  test("Tab changes list and starts at its top (a_new_column_starts_at_its_top)", () => {
    expect(
      check(
        ["Tab"],
        (rows, from, to) =>
          inside(rows, to) && to.cursor === 0 && to.column === (from.column + 1) % rows.length,
      ),
    ).toEqual([]);
    expect(pressed({ column: 0, cursor: 2 }, key("Tab", true), [3, 3, 3])).toEqual({
      kind: "move",
      to: { column: 2, cursor: 0 },
    });
  });
});

const TURNS: PopoverColumn = {
  id: "turns",
  label: "run_turns",
  rows: [
    { id: "turn-3", label: "turn 3", chosen: true },
    { id: "turn-2", label: "turn 2" },
  ],
};
const CALLS: PopoverColumn = {
  id: "calls",
  label: "talk_calls",
  rows: [
    { id: "call-11", label: "exec" },
    { id: "call-10", label: "edit" },
  ],
};

interface Record {
  readonly placed: Place[];
  readonly applied: string[];
  readonly closed: number[];
}

function wired(
  place: Place,
  holder: "list" | "caller",
): { look: PopoverLook; record: Record; keys: (k: Keyed) => boolean } {
  const record: Record = { placed: [], applied: [], closed: [] };
  const hands: Hands = {
    place: (to) => record.placed.push(to),
    apply: (pane: PopoverColumn, row: PopoverRow) => record.applied.push(`${pane.id}/${row.id}`),
    close: () => record.closed.push(1),
    holdDialog: () => undefined,
    holdList: () => () => undefined,
  };
  const view: PopoverView = {
    seat: "p1",
    layout: "content",
    columns: [TURNS, CALLS],
    place,
    holder,
    side: "above",
    room: null,
    title: "fork_pick_title",
    say: (word) => word,
  };
  return {
    look: lookOf(view, hands, { header: undefined, row: undefined }),
    record,
    keys: keysOf(view, hands),
  };
}

describe("the value a look is given", () => {
  test("aria-selected is the applied row and never the cursor", () => {
    const { look } = wired({ column: 0, cursor: 1 }, "list");
    expect(
      look.lists.at(0)?.rows.map((row) => [row.wire["aria-selected"], row.chosen, row.cursor]),
    ).toEqual([
      [true, true, false],
      [false, false, true],
    ]);
  });
});
