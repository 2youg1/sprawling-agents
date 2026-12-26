// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { sameEndpoints } from "../core/answered";
import type { Answer, GitOid, RecordedRange, RoundsAnswer, Seq, Turn } from "../wire";

export interface PinnedRange {
  readonly base: GitOid;
  readonly head: GitOid;
}

interface Checkpoint {
  readonly at: Seq;
  readonly oid: GitOid;
}

function endpoints(turns: readonly Turn[], around?: Seq) {
  const seen = new Map<Seq, GitOid>();
  let first: Checkpoint | undefined;
  let last: Checkpoint | undefined;
  let before: Checkpoint | undefined;
  let after: Checkpoint | undefined;
  for (const turn of turns) {
    for (const note of turn.notes) {
      if (!("checkpointed" in note)) continue;
      const mark = note.checkpointed;
      const known = seen.get(mark.at);
      if (known !== undefined && known !== mark.oid) return null;
      seen.set(mark.at, mark.oid);
      if (first === undefined || mark.at < first.at) first = mark;
      if (last === undefined || mark.at > last.at) last = mark;
      if (around === undefined) continue;
      if (mark.at === around) return null;
      if (mark.at < around && (before === undefined || mark.at > before.at)) before = mark;
      if (mark.at > around && (after === undefined || mark.at < after.at)) after = mark;
    }
  }
  return { first, last, before, after };
}

export function checkpointGap(rounds: RoundsAnswer | undefined) {
  return rounds !== undefined &&
    rounds.opened_at == null &&
    rounds.turns.some((turn) => turn.notes.some((note) => "checkpointed" in note))
    ? "results_opening_unknown"
    : "results_unpinned";
}

export function pinnedRange(rounds: RoundsAnswer | null | undefined): PinnedRange | null {
  const range = runRange(rounds, false);
  return range?.head == null ? null : range;
}

export function runRange(
  rounds: RoundsAnswer | null | undefined,
  live: boolean,
  recorded?: RecordedRange | null,
): PinnedRange | { readonly base: GitOid; readonly head: null } | null {
  if (!live && recorded !== undefined) {
    if (recorded === null || recorded.first >= recorded.last) return null;
    const { base, head } = recorded;
    if (rounds?.opened_at != null && rounds.opened_at !== base) return null;
    const marks = endpoints(rounds?.turns ?? []);
    if (marks === null) return null;
    const { first, last } = marks;
    if (first !== undefined && first.at < recorded.first) return null;
    if (last !== undefined && last.at > recorded.last) return null;
    if (first?.at === recorded.first && first.oid !== base) return null;
    if (last?.at === recorded.last && last.oid !== head) return null;
    return { base, head };
  }
  const base = rounds?.opened_at;
  if (rounds == null || base == null) return null;
  const marks = endpoints(rounds.turns);
  if (marks === null || (marks.first !== undefined && marks.first.oid !== base)) return null;
  const { first, last } = marks;
  if (
    live &&
    rounds.closing == null &&
    last?.oid === base &&
    rounds.turns.some((turn) => turn.opened <= last.at)
  ) {
    return { base, head: null };
  }
  if (last === undefined || first?.at === last.at) return null;
  return { base, head: last.oid };
}

export function recordedFiles(range: PinnedRange, answer: Answer | undefined) {
  if (range.base === range.head) return [];
  if (answer === undefined) return undefined;
  return "changes" in answer && sameEndpoints(range, answer.changes) ? answer.changes.files : null;
}

export interface Bracket {
  readonly base: GitOid | null;
  readonly head: GitOid | null;
}

export function bracketOf(rounds: RoundsAnswer, at: Seq): Bracket {
  const marks = endpoints(rounds.turns, at);
  if (marks === null) return { base: null, head: null };
  const head = marks.after?.oid ?? null;
  const opening = rounds.opened_at ?? null;
  return { base: marks.before?.oid ?? (opening === head ? null : opening), head };
}
