// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { RunBelief } from "./belief/shape";
import type { FileChange, TimeMs } from "../wire";

export type Showing = "whole" | "results";
export const SHOWINGS: readonly Showing[] = ["whole", "results"];

export type Outcome = "waiting" | "interrupted" | "failed" | "done" | "ended";
export const OUTCOMES: readonly Outcome[] = ["waiting", "interrupted", "failed", "done", "ended"];

export const FIRST = 5;

export interface Group {
  readonly outcome: Outcome;
  readonly first: readonly RunBelief[];
  readonly total: number;
}

export function drawsCalls(showing: Showing): boolean {
  return showing === "whole";
}

export function outcomeOf(run: RunBelief): Outcome | null {
  const doing = run.doing;
  switch (doing.kind) {
    case "waiting":
      return "waiting";
    case "frozen":
      switch (doing.completion) {
        case "done":
          return "done";
        case "cancelled":
          if (run.outcome?.cause === "process_died") return "interrupted";
          return run.outcome?.failed === true ? "failed" : null;
        case null:
          return "ended";
        default:
          return "failed";
      }
    case "unknown":
    case "thinking":
    case "calling":
    case "awaiting_reply":
      return null;
  }
}

export function resultsOf(runs: Iterable<RunBelief>, first: number): readonly Group[] {
  const held: Record<Outcome, RunBelief[]> = {
    waiting: [],
    interrupted: [],
    failed: [],
    done: [],
    ended: [],
  };
  for (const run of runs) {
    const outcome = outcomeOf(run);
    if (outcome !== null) held[outcome].push(run);
  }
  return OUTCOMES.map((outcome) => ({
    outcome,
    first: held[outcome].sort(newestFirst).slice(0, first),
    total: held[outcome].length,
  }));
}

export type ResultTab = "all" | Outcome;

interface ResultPage {
  readonly runs: readonly RunBelief[];
  readonly total: number;
  readonly more: number;
}

export function resultPage(groups: readonly Group[], tab: ResultTab): ResultPage {
  const selected = groups.filter((group) => tab === "all" || group.outcome === tab);
  return {
    runs: selected.flatMap((group) => group.first),
    total: selected.reduce((sum, group) => sum + group.total, 0),
    more: selected.reduce(
      (sum, group) => sum + Math.min(FIRST, group.total - group.first.length),
      0,
    ),
  };
}

export function resultTime(run: RunBelief): TimeMs | null {
  return run.outcome?.at ?? run.started;
}

function newestFirst(a: RunBelief, b: RunBelief): number {
  return (
    (resultTime(b) ?? -1) - (resultTime(a) ?? -1) ||
    (b.outcome?.seq ?? b.lastSeq) - (a.outcome?.seq ?? a.lastSeq) ||
    a.run.localeCompare(b.run)
  );
}

export interface Produced {
  readonly files: number;
  readonly binary: number;
  readonly added: number;
  readonly removed: number;
}

export function producedOf(files: readonly FileChange[]): Produced {
  let binary = 0;
  let added = 0;
  let removed = 0;
  for (const file of files) {
    if (file.lines === "binary") {
      binary++;
      continue;
    }
    added += file.lines.counted.added;
    removed += file.lines.counted.removed;
  }
  return { files: files.length, binary, added, removed };
}

export type Recency = "minutes" | "hour" | "earlier";
export const RECENCIES: readonly Recency[] = ["minutes", "hour", "earlier"];

export interface Band {
  readonly recency: Recency;
  readonly runs: readonly RunBelief[];
}

const MINUTES_MS = 10 * 60_000;
const HOUR_MS = 60 * 60_000;

export function bandsOf(runs: readonly RunBelief[], now: number): readonly Band[] {
  const held: Record<Recency, RunBelief[]> = { minutes: [], hour: [], earlier: [] };
  for (const run of [...runs].sort(newestFirst)) held[recencyOf(resultTime(run), now)].push(run);
  return RECENCIES.filter((recency) => held[recency].length > 0).map((recency) => ({
    recency,
    runs: held[recency],
  }));
}

function recencyOf(at: number | null, now: number): Recency {
  if (at === null) return "earlier";
  const age = now - at;
  if (age < MINUTES_MS) return "minutes";
  return age < HOUR_MS ? "hour" : "earlier";
}
