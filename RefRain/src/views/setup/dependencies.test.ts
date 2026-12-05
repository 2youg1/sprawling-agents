// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import type { DoctorItem } from "../../wire";
import { absenceOf, rowOf } from "./dependencies";

const card = (name: string, here: boolean): DoctorItem => ({
  name,
  install: "unknown_platform",
  need: "required",
  tier: "use",
  state: here
    ? { present: { at: name, version: "silent" } }
    : { absent: { absence: "not_on_search_path" } },
});

const drivers = [card("gecko", true), card("webkit", false), card("chromedriver", false)];

describe("absenceOf", () => {
  test("a card the verdict names, and every card of a group still short, are wanted", () => {
    const none = [card("webkit", false), card("git", false)];
    expect(none.map((each) => absenceOf(each, ["git", "browser"], none))).toEqual([
      "wanted",
      "wanted",
    ]);
    expect(absenceOf(card("webkit", false), null, drivers)).toEqual("wanted");
  });
});

const item = (state: DoctorItem["state"], install: DoctorItem["install"]): DoctorItem => ({
  name: "git",
  install,
  need: "required",
  tier: "use",
  state,
});

const winget = { command: { spelled: "winget install Git.Git" } } as const;

describe("rowOf", () => {
  test("a broken item gives its fault and the command that gets it again", () => {
    const rows = [
      { will_not_start: { said: "exit 3" } },
      "half_written" as const,
      { unreadable: { said: "denied" } },
    ].map((fault) => rowOf(item({ broken: { at: "git", fault } }, winget)));
    expect(rows.map((row) => [row.state, row.reason, row.install, row.offer])).toEqual([
      [
        "machine_broken",
        { key: "machine_fault_will_not_start", said: "exit 3" },
        "winget install Git.Git",
        "press",
      ],
      [
        "machine_broken",
        { key: "machine_fault_half_written", said: null },
        "winget install Git.Git",
        "press",
      ],
      [
        "machine_broken",
        { key: "machine_fault_unreadable", said: "denied" },
        "winget install Git.Git",
        "press",
      ],
    ]);
  });
});
