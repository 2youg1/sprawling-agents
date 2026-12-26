// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type {
  Answer,
  ChangesAnswer,
  EvidenceAnswer,
  HunksAnswer,
  Query,
  RunId,
  Seq,
} from "../wire";

export type Answered<T> =
  | { readonly kind: "asking" }
  | { readonly kind: "held"; readonly value: T }
  | { readonly kind: "unavailable"; readonly query: string; readonly reason: string | null };

export function readAnswer<T>(
  answer: Answer | undefined,
  pick: (answer: Answer) => T | undefined,
): Answered<T> {
  if (answer === undefined) return { kind: "asking" };
  if ("unavailable" in answer) {
    return {
      kind: "unavailable",
      query: answer.unavailable.query,
      reason: answer.unavailable.reason ?? null,
    };
  }
  const value = pick(answer);
  return value === undefined
    ? { kind: "unavailable", query: Object.keys(answer)[0] ?? "", reason: null }
    : { kind: "held", value };
}

type Endpoints = Pick<ChangesAnswer, "base" | "head">;

export function sameEndpoints(request: Endpoints, returned: Endpoints): boolean {
  return request.base === returned.base && (request.head ?? null) === (returned.head ?? null);
}

type Patch = Pick<HunksAnswer, "oid_a" | "oid_b" | "path">;

export function samePatch(request: Patch, returned: Patch): boolean {
  return (
    request.oid_a === returned.oid_a &&
    request.oid_b === returned.oid_b &&
    request.path === returned.path
  );
}

export function differentSubject(query: Query, answer: Answer): boolean {
  if (typeof query === "string") return false;
  if ("rounds" in query && "rounds" in answer) return answer.rounds.run !== query.rounds.run;
  if ("run_view" in query && "run" in answer)
    return answer.run !== null && answer.run.run !== query.run_view.run;
  if ("changes" in query && "changes" in answer)
    return !sameEndpoints(query.changes, answer.changes);
  if ("hunks" in query && "hunks" in answer) return !samePatch(query.hunks, answer.hunks);
  return false;
}

export function sameEvidencePage(run: RunId, before: Seq | null, page: EvidenceAnswer): boolean {
  if (page.run !== run || (page.before ?? null) !== before) return false;
  const start = page.earlier;
  if (start != null && (start === 0 || (before !== null && start >= before))) return false;
  let previous: Seq | null = null;
  for (const { at } of page.items) {
    if (start != null && at < start) return false;
    if (before !== null && at >= before) return false;
    if (previous !== null && at <= previous) return false;
    previous = at;
  }
  return true;
}
