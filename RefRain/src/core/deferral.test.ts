// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { IDLE_MS, momentOf, wakeAt } from "./deferral";
import type { Attention, Box } from "./deferral";

const AT = 100_000;

function seen(box: Box, returnedAt: number | null = null): Attention {
  return { box, visible: true, returnedAt };
}

const WRITING = seen({ kind: "holding" });

describe("momentOf", () => {
  test("a box emptied by a send is a moment at once, and stays one while it stays empty", () => {
    const sent = seen({ kind: "emptied", at: AT, by: "send" });
    expect([momentOf(sent, AT), momentOf(sent, AT + 60_000)]).toEqual(["sent", "sent"]);
  });
});

describe("wakeAt", () => {
  test("names the instant a hand-cleared box will have been empty long enough, and nothing otherwise", () => {
    expect([
      wakeAt(seen({ kind: "emptied", at: AT, by: "hand" }), AT + 1_000),
      wakeAt(seen({ kind: "emptied", at: AT, by: "hand" }), AT + IDLE_MS),
      wakeAt(WRITING, AT),
      wakeAt(
        { box: { kind: "emptied", at: AT, by: "hand" }, visible: false, returnedAt: null },
        AT,
      ),
    ]).toEqual([AT + IDLE_MS, null, null, null]);
  });
});
