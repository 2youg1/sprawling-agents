// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { PHASES, moves } from "../doing";
import type { Doing } from "../doing";
import type { RunSummary } from "../../wire";
import type { RunBelief } from "./shape";

function frozen(summary: RunSummary, held: RunBelief | undefined): Doing {
  const completion = summary.completion ?? null;
  if (completion !== null) return { kind: "frozen", completion };
  return held?.doing.kind === "frozen" ? held.doing : PHASES.run_frozen;
}

function going(summary: RunSummary, held: RunBelief | undefined): Doing {
  const wait = summary.waiting ?? null;
  if (wait !== null) return { kind: "awaiting_reply", wait };
  if (moves(summary.last_kind)) return PHASES[summary.last_kind];
  const known = held?.doing ?? { kind: "unknown" };
  return known.kind === "awaiting_reply" || known.kind === "waiting" ? { kind: "unknown" } : known;
}

export function adopted(summary: RunSummary, held: RunBelief | undefined): RunBelief {
  if (
    held !== undefined &&
    (held.lastSeq > summary.last_seq ||
      (held.lastSeq === summary.last_seq && held.sequenceFrom !== undefined))
  ) {
    const closed =
      summary.frozen &&
      (held.doing.kind !== "frozen" ||
        held.outcome === undefined ||
        (summary.outcome?.seq ?? summary.last_seq) >= held.outcome.seq);
    const at = held.started ?? summary.started ?? null;
    const pr = held.pr ?? summary.pr ?? null;
    return {
      ...held,
      addr: held.addr ?? summary.addr ?? null,
      started: at,
      doing: closed ? frozen(summary, held) : held.doing,
      proof:
        closed && held.lastSeq === summary.last_seq ? (summary.proof ?? held.proof) : held.proof,
      outcome: closed
        ? (summary.outcome ?? (held.doing.kind === "frozen" ? held.outcome : undefined))
        : held.outcome,
      ask: summary.frozen ? null : held.ask,
      saying: summary.frozen ? "" : held.saying,
      thinking: summary.frozen ? "" : held.thinking,
      task: held.task ?? summary.task ?? null,
      goal: held.goal ?? summary.goal ?? null,
      sessionBegan: held.sessionBegan ?? summary.session_began ?? undefined,
      pr,
      local: false,
    };
  }

  const clearText =
    summary.frozen ||
    summary.last_kind === "model_returned" ||
    (summary.last_kind === "model_called" && held?.sequenceFrom !== undefined);
  return {
    run: summary.run,
    addr: summary.addr ?? held?.addr ?? null,
    started: summary.started ?? held?.started ?? null,
    outcome:
      summary.outcome ??
      (summary.frozen && held?.doing.kind === "frozen" ? held.outcome : undefined),
    proof: summary.frozen ? (summary.proof ?? undefined) : undefined,
    task: summary.task ?? held?.task ?? null,
    goal: summary.goal ?? held?.goal ?? null,
    sessionBegan: summary.session_began ?? held?.sessionBegan ?? undefined,
    lastSeq: summary.last_seq,
    sequenceFrom: "snapshot",
    doing: summary.frozen ? frozen(summary, held) : going(summary, held),
    model: held?.model ?? null,
    pr: summary.pr ?? held?.pr ?? null,
    ask: summary.frozen ? null : (summary.ask ?? null),
    local: false,
    saying: clearText ? "" : (held?.saying ?? ""),
    thinking: clearText ? "" : (held?.thinking ?? ""),
  };
}
