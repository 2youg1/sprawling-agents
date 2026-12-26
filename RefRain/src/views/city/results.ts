// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { RunBelief } from "../../core/belief";
import type { Lang } from "../../core/lang";
import { fill, say } from "../../core/lang";
import { outcomeOf } from "../../core/results";
import type { Band, Outcome } from "../../core/results";
import { toFragment } from "../../core/route";
import { ago, clock } from "../../core/time";
import type { RunId } from "../../wire";

import { withoutSources } from "../talk/source_context";

export type Tail =
  | { readonly kind: "produced"; readonly run: RunId; readonly pr: string | null }
  | { readonly kind: "asks"; readonly text: string }
  | { readonly kind: "stopped"; readonly text: string }
  | { readonly kind: "none" };

export interface ResultRowLook {
  readonly key: string;
  readonly at: string;
  readonly outcome: Outcome | null;
  readonly status: string | null;
  readonly addr: string;
  readonly title: string;
  readonly tail: Tail;
  readonly wire: { readonly href: string };
}

export interface ResultsLook {
  readonly bands: readonly {
    readonly key: string;
    readonly heading: string;
    readonly count: number;
    readonly rows: readonly ResultRowLook[];
  }[];
  readonly none: string | null;
}

export function resultsLookOf(bands: readonly Band[], lang: Lang, now: number): ResultsLook {
  return {
    bands: bands.map((band) => ({
      key: band.recency,
      heading: say(lang, `results_${band.recency}`),
      count: band.runs.length,
      rows: band.runs.map((run) => rowOf(run, lang, now)),
    })),
    none: bands.length === 0 ? say(lang, "results_none") : null,
  };
}

function when(run: RunBelief, lang: Lang, now: number): string {
  if (run.outcome === undefined) {
    return run.started === null
      ? ""
      : fill(say(lang, "results_started"), { time: clock(lang, run.started) });
  }
  return run.doing.kind === "waiting"
    ? fill(say(lang, "results_requested"), { age: ago(lang, run.outcome.at, now) })
    : clock(lang, run.outcome.at);
}

function rowOf(run: RunBelief, lang: Lang, now: number): ResultRowLook {
  const outcome = outcomeOf(run);
  return {
    key: run.run,
    at: when(run, lang, now),
    outcome,
    status: outcome === null ? null : say(lang, `results_${outcome}`),
    addr: run.addr ?? "",
    title: withoutSources(run.task ?? "").trim() || run.run,
    tail: tailOf(run, outcome, lang),
    wire: { href: destination(run, outcome) },
  };
}

function destination(run: RunBelief, outcome: Outcome | null): string {
  if (outcome === "waiting" && run.addr !== null) {
    return toFragment({ kind: "talk", address: run.addr });
  }
  if (outcome === "interrupted" || outcome === "failed") {
    return toFragment({ kind: "run", run: run.run, lens: "turns" });
  }
  return toFragment({ kind: "run", run: run.run });
}

function tailOf(run: RunBelief, outcome: Outcome | null, lang: Lang): Tail {
  switch (outcome) {
    case "done":
      return {
        kind: "produced",
        run: run.run,
        pr: run.pr === null ? null : fill(say(lang, "results_row_pr"), { pr: run.pr }),
      };
    case "waiting":
      return run.ask === null
        ? { kind: "none" }
        : { kind: "asks", text: fill(say(lang, "results_row_ask"), { ask: run.ask }) };
    case "interrupted":
      return { kind: "stopped", text: say(lang, "results_inspect") };
    case "failed":
      if (run.outcome?.failed === true)
        return { kind: "stopped", text: say(lang, "results_failure_detail") };
      return run.doing.kind === "frozen" && run.doing.completion !== null
        ? { kind: "stopped", text: run.doing.completion }
        : { kind: "none" };
    case "ended":
    case null:
      return { kind: "none" };
  }
}
