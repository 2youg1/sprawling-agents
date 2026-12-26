// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { QUERIES } from "../../core/asking";
import { get, writable } from "../../core/store";
import type { Answer, Command, GuideProgress, Query } from "../../wire";
import { left, opened, putOff, skipAll } from "./guide";
import { guideProgress } from "./progress";

function fixture() {
  const answer = writable<Answer | undefined>(undefined);
  const commands: (GuideProgress | Query)[] = [];
  const asking = {
    ask: () => answer,
    refresh: (query: Query) => {
      commands.push(query);
    },
  };
  const send = (command: Command): boolean => {
    if ("put_guide" in command) commands.push(command.put_guide.progress);
    return true;
  };
  function visit() {
    const guide = guideProgress(asking, send);
    const leave = guide.read.subscribe(() => undefined);
    return { ...guide, leave };
  }
  return { answer, commands, visit };
}

test("leaving before the first answer skips only steps the city has not seen", () => {
  const { answer, commands, visit } = fixture();
  const guide = visit();
  guide.write(skipAll);
  guide.leave();
  expect(commands).toEqual([]);
  answer.set({ guide: { at: "skills", skills: "seen", dependencies: "skipped" } });
  const next = {
    at: "skills",
    skills: "seen",
    dependencies: "skipped",
    texts: "skipped",
    mcp: "skipped",
    state: "left",
  } as const;
  answer.set({ guide: next });
  expect(commands).toEqual([next, QUERIES.guide]);
});

test("changes made across visits before the first answer apply to one saved copy", () => {
  const { answer, commands, visit } = fixture();
  const first = visit();
  first.write((progress) => opened(progress, "skills"));
  first.leave();
  const second = visit();
  second.write((progress) => putOff(progress, "texts"));
  answer.set({ guide: { dependencies: "seen", skills: "skipped", texts: "seen" } });
  const next = { dependencies: "seen", skills: "skipped", texts: "skipped", at: "skills" } as const;
  expect(get(second.read)).toEqual({ kind: "held", value: next });
  second.write(left);
  second.leave();
  expect(commands).toEqual([next, QUERIES.guide, { ...next, state: "left" }, QUERIES.guide]);
});

test("an unreadable guide cannot be overwritten by an early choice", () => {
  const { answer, commands, visit } = fixture();
  const guide = visit();
  guide.write(skipAll);
  answer.set({ unavailable: { query: QUERIES.guide, reason: "missing" } });
  guide.leave();
  answer.set({ guide: {} });
  expect(commands).toEqual([]);
});

test("an older read-back cannot unsee the step just opened or change how skip applies", () => {
  const { answer, commands, visit } = fixture();
  const guide = visit();
  answer.set({ guide: {} });
  guide.write((progress) => opened(progress, "skills"));
  guide.write((progress) => opened(progress, "texts"));
  answer.set({ guide: { at: "skills", skills: "seen" } });
  const latest = { at: "texts", skills: "seen", texts: "seen" } as const;
  expect(get(guide.read)).toEqual({ kind: "held", value: latest });
  guide.write(skipAll);
  guide.leave();
  expect(commands.at(-2)).toEqual({
    ...latest,
    dependencies: "skipped",
    mcp: "skipped",
    state: "left",
  });
});
