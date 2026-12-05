// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Entry } from "./entry";
import { rowsLookOf } from "./rows";

function entry(label: string, more: Partial<Entry> = {}): Entry {
  return { label, hint: `${label} hint`, act: () => undefined, ...more };
}

describe("the palette's list", () => {
  const halt = entry("/halt");
  const stop = entry("/stop", { why: "no_run_in_front" });
  const fresh = entry("/new");
  const shown = [halt, stop, fresh];
  const verbs = rowsLookOf(
    {
      listing: {
        kind: "verbs",
        groups: [
          { section: "actions", entries: [halt, stop] },
          { section: "sessions", entries: [fresh] },
        ],
      },
      shown,
      cursor: 1,
      id: "l",
      lang: "en",
    },
    { hover: () => undefined, pick: () => undefined },
  );

  test("a row's id is its place in the flat list, and the cursor may stand on a refused verb", () => {
    const rows = verbs.sections.flatMap((section) => section.rows);
    expect(
      rows.map((row) => [
        row.wire.id,
        row.wire["aria-selected"],
        row.wire["aria-disabled"],
        row.active,
        row.refused,
      ]),
    ).toEqual([
      ["l-0", false, false, false, false],
      ["l-1", true, true, true, true],
      ["l-2", false, false, false, false],
    ]);
  });
});
