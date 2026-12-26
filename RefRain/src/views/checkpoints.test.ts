// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { producedOf } from "../core/results";
import { GitOid, RunId, Seq, TimeMs, type RoundsAnswer, type Turn } from "../wire";
import { bracketOf, checkpointGap, pinnedRange, recordedFiles, runRange } from "./checkpoints";

const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
const base = GitOid.make("a".repeat(40));
const middle = GitOid.make("b".repeat(40));
const head = GitOid.make("c".repeat(40));

function turn(...checkpoints: readonly [number, GitOid][]): Turn {
  return {
    opened: Seq.make(1),
    number: 1,
    t: TimeMs.make(1),
    timing: "measured",
    notes: checkpoints.map(([at, oid]) => ({ checkpointed: { at: Seq.make(at), oid } })),
    calls: [],
  };
}

describe("the changes between recorded checkpoints", () => {
  test("the last of multiple commits in a turn closes the range", () => {
    const range = (turns: readonly Turn[]) => pinnedRange({ run, opened_at: base, turns });
    expect(range([turn([1, base], [3, middle], [5, head])])).toEqual({ base, head });
    expect(range([turn([1, base], [5, head]), turn([3, middle])])).toEqual({ base, head });
    expect(range([turn([5, head]), turn([1, base], [3, middle])])).toEqual({ base, head });
    expect(range([])).toBeNull();
  });

  test("a complete opening before the first turn and a truncated window stay distinct", () => {
    const first = { ...turn([1, base], [4, head]), opened: Seq.make(2) };
    const rounds = { run, opened_at: base, turns: [first] };
    expect(pinnedRange(rounds)).toEqual({ base, head });
    expect(runRange(rounds, true)).toEqual({ base, head });
    expect(bracketOf(rounds, Seq.make(3))).toEqual({ base, head });
    const empty = { ...turn(), number: 2, opened: Seq.make(5) };
    const later = { ...rounds, turns: [first, empty] };
    expect(pinnedRange(later)).toEqual({ base, head });
    expect(bracketOf(later, Seq.make(3))).toEqual({ base, head });
    const window = { run, turns: [first] };
    expect(pinnedRange(window)).toBeNull();
    expect(checkpointGap(window)).toBe("results_opening_unknown");
    expect(checkpointGap({ ...window, opened_at: null })).toBe("results_opening_unknown");
    expect(checkpointGap({ run, turns: [] })).toBe("results_unpinned");
    expect(runRange(window, true)).toBeNull();
    expect(runRange({ ...window, opened_at: null }, false)).toBeNull();
  });

  test.each([
    ["a single different commit", turn([3, head])],
    ["an unrelated opening", turn([3, middle], [7, head])],
    ["a base recorded only at the end", turn([3, middle], [7, base])],
    ["two commits at the opening position", turn([3, head], [3, base])],
    ["two commits at the last position", turn([3, base], [7, head], [7, middle])],
  ] as const)("refuses to compare %s", (_label, entry) => {
    const rounds = { run, opened_at: base, turns: [entry] };
    expect(pinnedRange(rounds)).toBeNull();
    expect(runRange(rounds, true)).toBeNull();
  });

  test("one checkpoint alone is not a comparison, two at the same commit have no changes", () => {
    const rounds: RoundsAnswer = { run, opened_at: base, turns: [turn([2, base])] };
    expect(pinnedRange(rounds)).toBeNull();
    expect(pinnedRange({ ...rounds, turns: [turn([2, base], [2, base])] })).toBeNull();
    expect(pinnedRange({ ...rounds, turns: [] })).toBeNull();
    expect(
      pinnedRange({ ...rounds, opened_at: null, turns: [turn([2, base], [8, head])] }),
    ).toBeNull();
    expect(pinnedRange({ ...rounds, turns: [turn([2, base], [8, base])] })).toEqual({
      base,
      head: base,
    });
    expect(recordedFiles({ base, head: base }, undefined)).toEqual([]);
    expect(pinnedRange({ ...rounds, turns: [turn([2, base], [8, head])] })).toEqual({ base, head });
  });

  test("the opening alone does not compare the project before a model call", () => {
    const rounds = { run, opened_at: base, turns: [] };
    expect(pinnedRange(rounds)).toBeNull();
    expect(checkpointGap(rounds)).toBe("results_unpinned");
    expect(runRange(rounds, true)).toBeNull();
    expect(
      runRange({ ...rounds, closing: { at: TimeMs.make(9), completion: "done" } }, true),
    ).toBeNull();
  });

  test("a pre-turn opening alone does not attribute the project worktree to this run", () => {
    const early = { ...turn([1, base]), opened: Seq.make(3) };
    const rounds = { run, opened_at: base, worktree: "private", turns: [early] };
    expect(runRange(rounds, true)).toBeNull();
    expect(
      runRange({ ...rounds, turns: [early, { ...turn(), opened: Seq.make(7) }] }, true),
    ).toBeNull();
    const later = { ...turn([1, base], [5, base]), opened: Seq.make(3) };
    expect(runRange({ ...rounds, turns: [later] }, true)).toEqual({ base, head: null });
    const sameBefore = { ...turn([1, base], [2, base]), opened: Seq.make(3) };
    expect(runRange({ ...rounds, turns: [sameBefore] }, true)).toEqual({ base, head: base });
  });

  test("only live runs without a different checkpoint keep comparing the worktree", () => {
    const one = { run, opened_at: base, turns: [turn([2, base])] };
    const same = { ...one, turns: [turn([2, base], [8, base])] };
    const changed = { ...one, turns: [turn([2, base], [8, head])] };
    const closing = { at: TimeMs.make(9), completion: "done" };
    expect(runRange(same, true)).toEqual({ base, head: null });
    expect(runRange(one, true)).toEqual({ base, head: null });
    expect(runRange(changed, true)).toEqual({ base, head });
    expect(runRange(same, false)).toEqual({ base, head: base });
    expect(runRange({ ...same, closing }, true)).toEqual({ base, head: base });
    expect(runRange(one, false)).toBeNull();
    expect(runRange({ ...one, closing }, true)).toBeNull();
    expect(runRange(undefined, true)).toBeNull();
  });

  test("an opening first recorded after a tool call cannot bracket that call", () => {
    const rounds = { run, opened_at: base, turns: [turn([4, base], [7, head])] };
    expect(bracketOf(rounds, Seq.make(3))).toEqual({ base: null, head: base });
    expect(bracketOf(rounds, Seq.make(5))).toEqual({ base, head });
    const conflict = { ...rounds, turns: [turn([4, base], [4, middle], [7, head])] };
    expect(bracketOf(conflict, Seq.make(5))).toEqual({ base: null, head: null });
  });

  test("the current worktree or another pair cannot supply files to a past result", () => {
    const files = [{ path: "guide.md", how: "modified", lines: "binary" }] as const;
    const range = { base, head };
    expect(recordedFiles(range, undefined)).toBeUndefined();
    expect(recordedFiles(range, { changes: { base, head: null, files } })).toBeNull();
    expect(recordedFiles(range, { changes: { base: middle, head, files } })).toBeNull();
    expect(recordedFiles(range, { changes: { base, head: middle, files } })).toBeNull();
    expect(recordedFiles(range, { changes: { base, head, files } })).toEqual(files);
  });

  test("the file count includes binary files without inventing their line counts", () => {
    expect(
      producedOf([
        { path: "report.pdf", how: "added", lines: "binary" },
        { path: "guide.md", how: "modified", lines: { counted: { added: 8, removed: 3 } } },
      ]),
    ).toEqual({ files: 2, binary: 1, added: 8, removed: 3 });
  });
});

test("a frozen run can use its full ledger pair across a short tail without inventing one", () => {
  const seen = { base, first: Seq.make(4), head, last: Seq.make(540) };
  const tail = { run, turns: [turn([530, middle], [540, head])] };
  expect(runRange(tail, false, seen)).toEqual({ base, head });
  expect(runRange({ run, turns: [] }, false, seen)).toEqual({ base, head });
  expect(runRange(null, false, seen)).toEqual({ base, head });
  expect(runRange(tail, false, null)).toBeNull();
  expect(runRange(tail, false, { ...seen, head: middle })).toBeNull();
  expect(runRange(tail, false, { ...seen, first: seen.last })).toBeNull();
  expect(runRange({ ...tail, opened_at: middle }, false, seen)).toBeNull();
  const outside = { run, turns: [turn([2, base], [541, head])] };
  expect(runRange(outside, false, seen)).toBeNull();
  const conflict = { run, turns: [turn([5, middle], [5, head])] };
  expect(runRange(conflict, false, seen)).toBeNull();
  const complete = { run, opened_at: base, turns: [turn([4, base], [540, head])] };
  expect(runRange(complete, false, null)).toBeNull();
  expect(runRange(complete, false)).toEqual({ base, head });
});
