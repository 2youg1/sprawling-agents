// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { beforeAll, describe, expect, test } from "bun:test";

import { Locator, TimeMs } from "../../wire";
import type { DiscardLine, Restoration } from "../../wire";
import { clock } from "../../core/time";
import { lookOf } from "./bin";

const AT = TimeMs.make(Date.UTC(2026, 9, 2, 12));

function line(restoration: Restoration, restored: boolean): DiscardLine {
  return { at: AT, path: "shop/notes/draft.md", restoration, restored };
}

const TRACKED: Restoration = { tracked: Locator.make("9c41e07:shop/notes/draft.md") };
const INTERRED: Restoration = { interred: Locator.make("interred/2026-10-02/draft.md") };
const REBUILT: Restoration = { rebuildable: { reason: "rebuilt on the next read" } };

describe("the recycle bin", () => {
  beforeAll(() => {
    clock("en", 0);
  });

  test("offers the press only on a tracked row that is still gone, and the press sends that row's way back", () => {
    const sent: Restoration[] = [];
    const rows = [
      line(TRACKED, false),
      line(TRACKED, true),
      line(INTERRED, false),
      line(REBUILT, false),
    ];
    const look = lookOf(rows, "en", (restoration) => sent.push(restoration));
    expect(look.rows.map((row) => [row.standing, row.standingWord, row.restore?.label])).toEqual([
      ["gone", "gone", "put back"],
      ["restored", "restored", undefined],
      ["gone", "gone", undefined],
      ["gone", "gone", undefined],
    ]);
    look.rows[0]?.restore?.onPress();
    expect(sent).toEqual([TRACKED]);
  });
});
