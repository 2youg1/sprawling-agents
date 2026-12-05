// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { RunBelief } from "../../core/belief";
import { unseen } from "../../core/belief/fold";
import type { Stretch } from "../../core/stretches";
import { Address, RunId, Seq, Tag, TimeMs } from "../../wire";
import type { SessionLine } from "../../wire";
import { filterOf, rowOf } from "./sessions";
import type { RowContext } from "./sessions";

const LAB = Address.make("lab/room1");
const run = (doing: RunBelief["doing"]): RunBelief => ({
  ...unseen(RunId.make("00000000-0000-4000-8000-000000000001"), Seq.make(4)),
  addr: LAB,
  started: TimeMs.make(1_000),
  doing,
});
const line = (began: number): SessionLine => ({
  began: Seq.make(began),
  last: Seq.make(began + 1),
  at: TimeMs.make(5_000),
  runs: 1,
  start: { opened: { carry: "nothing", from: null } },
});
const stretch = (room: Address, current: boolean, runs: readonly RunBelief[]): Stretch => ({
  room,
  line: line(3),
  current,
  runs,
});

const at = (over: Partial<RowContext>): RowContext => ({
  lang: "en",
  now: 61_000,
  chosen: false,
  tags: [],
  pinning: "none",
  named: null,
  depth: 0,
  children: false,
  collapsed: false,
  onToggle: () => undefined,
  branch: { kind: "none" },
  stop: null,
  ...over,
});

describe("a row as the look draws it", () => {
  test("the row in main keeps its name and a running session's time, and leaves the rest to the screen beside it", () => {
    const held = run({ kind: "thinking" });
    const said = (row: ReturnType<typeof rowOf>) => ({
      dot: row.dot,
      title: row.title,
      when: row.when,
      about: row.about,
      context: row.context,
      tags: row.tags,
    });
    const tags = [Tag.make("parser")];
    expect({
      running: said(rowOf(stretch(LAB, true, [held]), at({ chosen: true, tags }))),
      done: said(rowOf(stretch(LAB, false, [held]), at({ chosen: true }))),
      beside: said(rowOf(stretch(LAB, true, [held]), at({ tags }))),
    }).toEqual({
      running: {
        dot: undefined,
        title: "room1",
        when: "1m 00s",
        about: undefined,
        context: undefined,
        tags,
      },
      done: {
        dot: undefined,
        title: "room1",
        when: undefined,
        about: undefined,
        context: undefined,
        tags: [],
      },
      beside: {
        dot: "run",
        title: "room1",
        when: "1m 00s",
        about: "new",
        context: { room: LAB, run: held.run },
        tags,
      },
    });
  });
});

describe("the tag filter", () => {
  const words = { label: "Filter by tag", all: "all" };

  test("all comes first; the held toggle is pressed, and pressing it again goes back to all", () => {
    const picked: (Tag | null)[] = [];
    const parser = Tag.make("parser");
    const filter = filterOf([parser, Tag.make("later")], parser, words, (tag) => picked.push(tag));
    filter?.toggles[1]?.wire.onclick();
    filter?.toggles[2]?.wire.onclick();
    expect({
      group: filter?.wire,
      toggles: filter?.toggles.map((toggle) => [toggle.word, toggle.wire["aria-pressed"]]),
      picked,
    }).toEqual({
      group: { role: "group", "aria-label": "Filter by tag" },
      toggles: [
        ["all", false],
        ["parser", true],
        ["later", false],
      ],
      picked: [null, Tag.make("later")],
    });
  });
});
