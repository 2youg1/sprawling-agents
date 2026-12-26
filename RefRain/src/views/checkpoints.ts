// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { GitOid, RoundsAnswer, Seq, Turn } from "../wire";

export function lastCheckpointIn(turns: readonly Turn[]): GitOid | null {
  let last: { readonly at: Seq; readonly oid: GitOid } | undefined;
  for (const turn of turns) {
    for (const note of turn.notes) {
      if ("checkpointed" in note && (last === undefined || note.checkpointed.at > last.at)) {
        last = note.checkpointed;
      }
    }
  }
  return last?.oid ?? null;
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
