// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Schema } from "effect";
import type { RunBelief } from "../core/belief";
import { say, type Lang } from "../core/lang";
import { GitOid, type RecordedCheck, type RunProof } from "../wire";

const hash = Schema.is(GitOid);

export interface Verification {
  readonly label: string;
  readonly note: string;
  readonly alert: boolean;
}

export function recordedPair(run: RunBelief) {
  const range = run.proof?.range;
  return run.doing.kind === "frozen" &&
    range != null &&
    range.first < range.last &&
    range.last <= run.lastSeq
    ? range
    : null;
}

export function proofOf(run: RunBelief): RunProof | undefined {
  const proof = run.proof;
  if (proof == null || run.doing.kind !== "frozen") return undefined;
  const until = run.outcome?.seq;
  const citations = proof.evidence ?? [];
  const evidence = citations.filter(
    (cite, index) =>
      until !== undefined &&
      cite.seq < until &&
      until <= run.lastSeq &&
      (cite.kind === "model_returned" ||
        cite.kind === "harness_answered" ||
        cite.kind === "tool_result") &&
      citations.findIndex((item) => item.seq === cite.seq) === index,
  );
  return evidence.length === citations.length ? proof : { ...proof, evidence, incomplete: true };
}

export function references(proof: RunProof, lang: Lang) {
  return (proof.evidence ?? []).map((cite) => {
    const label =
      cite.kind === "model_returned"
        ? say(lang, "proof_model")
        : cite.kind === "harness_answered"
          ? say(lang, "proof_agent")
          : say(lang, "proof_tool");
    return label + " #" + String(cite.seq);
  });
}

export function scopeOf(check: RecordedCheck, lang: Lang, full = false) {
  const target = check.target;
  if (target === "work") return say(lang, "proof_work");
  if (!hash(target)) return say(lang, "proof_bad_scope");
  return say(lang, "proof_candidate") + " " + (full ? target : target.slice(0, 9));
}

export function verificationOf(run: RunBelief, lang: Lang): Verification {
  const proof = proofOf(run);
  if (proof == null) return { label: say(lang, "proof_missing"), note: "", alert: false };
  const check = proof.check;
  if (check == null) {
    const cites = proof.evidence ?? [];
    const reply =
      !proof.incomplete &&
      cites.length > 0 &&
      cites.every((item) => item.kind === "model_returned" || item.kind === "harness_answered");
    return {
      label: say(lang, reply ? "proof_reply" : "proof_none"),
      note: proof.incomplete ? say(lang, "proof_partial") : (references(proof, lang)[0] ?? ""),
      alert: false,
    };
  }
  const until = run.outcome?.seq;
  const known =
    until !== undefined &&
    check.answered != null &&
    check.called < check.answered &&
    check.answered < until &&
    until <= run.lastSeq &&
    (check.target === "work" || hash(check.target)) &&
    check.exit_code != null;
  const failed = known && check.exit_code !== 0;
  const changed = known && check.changed_after;
  const label = !known
    ? say(lang, "proof_unknown")
    : failed
      ? say(lang, "proof_failed")
      : changed
        ? say(lang, "proof_recheck")
        : say(lang, "proof_passed");
  return {
    label,
    note:
      scopeOf(check, lang) +
      " · #" +
      String(check.called) +
      (failed && changed ? " · " + say(lang, "proof_recheck") : ""),
    alert: !known || failed || changed,
  };
}
