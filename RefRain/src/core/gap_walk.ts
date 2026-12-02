// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { Asking } from "./asking";
import type { BeliefStore } from "./belief";
import type { Lang } from "./lang";
import { unreadableRecord } from "./link";
import { Seq } from "../wire";
import type { AskId, AskOutcome, EventRecord, HistoryRangeAnswer, Query } from "../wire";

interface Gap {
  readonly at: Seq;

  readonly to: Seq;
}

interface Flight {
  readonly id: AskId;
  readonly gap: Gap;
}

const GAP_PAGE = 200;

const RESUME_PAGES = 2;
const WAITING_GAPS = 2;

export interface GapWalk {
  readonly fold: (record: EventRecord) => string | null;

  readonly lagged: (from: Seq, to: Seq) => void;

  readonly welcomed: (epoch: string | null, head: Seq | null) => void;

  readonly answered: (askId: AskId, outcome: AskOutcome) => boolean;
}

export function createGapWalk(
  ask: (query: Query) => AskId | null,
  store: Pick<BeliefStore, "apply" | "refused" | "forget">,
  asking: Pick<Asking, "invalidate" | "reconnected" | "resumed">,
  lang: Lang,
): GapWalk {
  const gaps: Gap[] = [];
  let flight: Flight | null = null;

  let mark: Seq | null = null;

  let epoch: string | null = null;

  function fold(record: EventRecord): string | null {
    if (mark === null || record.seq > mark) mark = record.seq;
    return store.apply(record);
  }

  function askGap(): void {
    const front = gaps[0];
    if (front === undefined || flight !== null) return;
    const id = ask({ history_range: { from: front.at, to: front.to, limit: GAP_PAGE } });
    if (id !== null) flight = { id, gap: front };
  }

  function filled(gap: Gap, range: HistoryRangeAnswer): void {
    let bad: string | null = null;
    for (const record of range.records) {
      const unreadable = fold(record);
      asking.invalidate(record);
      bad ??= unreadable;
    }
    if (bad !== null) store.refused(unreadableRecord(lang, bad));
    gaps.shift();
    const cursor = range.next ?? null;
    if (cursor !== null) gaps.unshift({ ...gap, at: cursor });
    askGap();
  }

  function renewed(named: string | null): void {
    if (epoch !== null && named !== null && named !== epoch) {
      mark = null;
      gaps.splice(0, gaps.length);
      store.forget();
    }
    epoch = named ?? epoch;
  }

  function farthest(): Seq | null {
    const queued = gaps.at(-1)?.to ?? null;
    if (queued === null || (mark !== null && mark > queued)) return mark;
    return queued;
  }

  function snapshot(through: Seq | null): void {
    gaps.splice(0, gaps.length);
    flight = null;
    mark = through;
    asking.reconnected();
  }

  function queue(at: Seq, to: Seq): boolean {
    if (gaps.length === WAITING_GAPS) {
      snapshot(to);
      return false;
    }
    gaps.push({ at, to });
    return true;
  }

  function resume(head: Seq | null): void {
    const owed = farthest();
    if (owed === null || head === null || head < owed || head - owed > RESUME_PAGES * GAP_PAGE) {
      snapshot(head);
      return;
    }
    if (head > owed && !queue(Seq.make(owed + 1), head)) return;
    asking.resumed();
  }

  return {
    fold,
    lagged(from, to) {
      const owed = farthest();
      if (from <= to && (owed === null || to > owed)) {
        queue(owed === null ? from : Seq.make(Math.max(from, owed + 1)), to);
      }
      askGap();
    },
    welcomed(named, head) {
      flight = null;
      renewed(named);
      resume(head);
      askGap();
    },
    answered(askId, outcome) {
      if (flight?.id !== askId) return false;
      const { gap } = flight;
      flight = null;
      if (
        "answer" in outcome &&
        "history_range" in outcome.answer &&
        follows(gap, outcome.answer.history_range)
      ) {
        filled(gap, outcome.answer.history_range);
      } else {
        snapshot(farthest());
        if ("refusal" in outcome) store.refused(outcome.refusal);
      }
      return true;
    },
  };
}

function follows(gap: Gap, page: HistoryRangeAnswer): boolean {
  if (page.from !== gap.at || page.to !== gap.to) return false;
  const length = page.records.length;
  if (length === 0 || length > GAP_PAGE) return false;
  if (!page.records.every((record, index) => record.seq === gap.at + index)) return false;
  const last = gap.at + length - 1;
  const next = page.next ?? null;
  return next === null ? last === gap.to : next === last + 1 && next <= gap.to;
}
