// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { sameEndpoints } from "../core/answered";
import type { Answer, GitOid, RoundsAnswer, Seq, Turn } from "../wire";

export interface PinnedRange {
  readonly base: GitOid;
  readonly head: GitOid;
}

interface Checkpoint {
  readonly at: Seq;
  readonly oid: GitOid;
}

function endpoints(turns: readonly Turn[]) {
  const seen = new Map<Seq, GitOid>();
  let first: Checkpoint | undefined;
  let last: Checkpoint | undefined;
  for (const turn of turns) {
    for (const note of turn.notes) {
      if (!("checkpointed" in note)) continue;
      const mark = note.checkpointed;
      const known = seen.get(mark.at);
      if (known !== undefined && known !== mark.oid) return null;
      seen.set(mark.at, mark.oid);
      if (first === undefined || mark.at < first.at) first = mark;
      if (last === undefined || mark.at > last.at) last = mark;
    }
  }
  return { first, last };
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
): PinnedRange | { readonly base: GitOid; readonly head: null } | null {
  const base = rounds?.opened_at;
  if (rounds == null || base == null) return null;
  const marks = endpoints(rounds.turns);
  if (marks === null || (marks.first !== undefined && marks.first.oid !== base)) return null;
  const { first, last } = marks;
  if (live && rounds.closing == null && (last === undefined || last.oid === base)) {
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
  const marks = rounds.turns.flatMap((turn) =>
    turn.notes.flatMap((note) => ("checkpointed" in note ? [note.checkpointed] : [])),
  );
  const before = marks.filter((mark) => mark.at < at).sort((a, b) => b.at - a.at)[0];
  const after = marks.filter((mark) => mark.at > at).sort((a, b) => a.at - b.at)[0];
  return { base: before?.oid ?? rounds.opened_at ?? null, head: after?.oid ?? null };
}
