// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { readAnswer } from "../../core/answered";
import { adopted } from "../../core/belief/adopted";
import type { Answer, CityAnswer, RunId, RunSummary, Seq } from "../../wire";

export const PAST_PAGE = 16;

export function pastStart(city: Pick<CityAnswer, "runs" | "frozen"> | undefined) {
  if (!city) return null;
  let first: Seq | null = null;
  let shown = 0;
  for (const run of city.runs) {
    if (!run.frozen) continue;
    shown++;
    if (first === null || run.last_seq < first) first = run.last_seq;
  }
  return first !== null && city.frozen > shown
    ? { before: first, count: city.frozen - shown }
    : null;
}

function validPage(
  runs: readonly RunSummary[],
  before: Seq,
  earlier: Seq | null | undefined,
): boolean {
  if (runs.length > PAST_PAGE) return false;
  const seen = new Set<RunId>();
  let at = before;
  for (const summary of runs) {
    const seq = summary.outcome?.seq;
    if (
      !summary.frozen ||
      seq === undefined ||
      seq >= at ||
      seq > summary.last_seq ||
      seen.has(summary.run)
    )
      return false;
    seen.add(summary.run);
    at = seq;
  }
  return earlier == null || (earlier === at && at < before);
}

export function readPast(answer: Answer | undefined, before: Seq, recent: readonly RunSummary[]) {
  return readAnswer(answer, (reply) => {
    if (!("past_runs" in reply)) return undefined;
    const page = reply.past_runs;
    if (page.before !== before || !validPage(page.runs, before, page.earlier)) return undefined;
    const visible = new Set(recent.filter((run) => run.frozen).map((run) => run.run));
    return {
      runs: page.runs.filter((run) => !visible.has(run.run)).map((run) => adopted(run, undefined)),
      earlier: page.earlier ?? null,
    };
  });
}
