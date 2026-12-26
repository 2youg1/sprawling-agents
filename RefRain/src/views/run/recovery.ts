// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Schema } from "effect";
import { say, type Lang } from "../../core/lang";
import type { PreferenceDoor } from "../../core/prefs";
import {
  AxError,
  GitOid,
  Payload,
  type Address,
  type EventRecord,
  type HistoryAnswer,
  type RunId,
  Seq,
} from "../../wire";
import { criteriaEmpty } from "../talk/criteria";
import { withoutSources } from "../talk/source_context";

type Receipt =
  | { readonly at: Seq; readonly kind: "model_returned" | "harness_answered" }
  | { readonly at: Seq; readonly kind: "tool_result"; readonly name: string; readonly called: Seq };

interface Inspect {
  readonly at: Seq;
  readonly name: string;
  readonly outcome: "unknown" | "failed";
  readonly reply?: Seq;
}

export interface Recovery {
  readonly run: RunId;
  readonly freeze: Seq;
  readonly opening: Seq | null;
  readonly room: Address | null;
  readonly session: Seq | null;
  readonly recent: Receipt | null;
  readonly inspect: readonly Inspect[];
  readonly partial: boolean;
  readonly task: string;
  readonly goal: string;
  readonly checkpoint: GitOid | null;
  readonly base: GitOid | null;
}

const oid = Schema.is(GitOid);
const sequence = Schema.is(Seq);
const failure = Schema.is(AxError);
const answered = Schema.is(Payload);

export function requestText(value: unknown): string {
  if (typeof value !== "string") return "";
  let text = value.replaceAll("\r\n", "\n").trimEnd();
  for (;;) {
    const request = withoutSources(text);
    if (request === text) return text.trimStart();
    text = request.trimEnd();
  }
}

function idOf(record: EventRecord): string | null {
  const id = record.kind === "tool_called" ? record.data.id : record.data.tool_use_id;
  return typeof id === "string" && id.trim() !== "" ? id : null;
}

function nameOf(record: EventRecord): string {
  const name = record.data.name;
  return typeof name === "string" && /^[a-z0-9_]{1,120}$/u.test(name) ? name : "";
}

function interruption(run: RunId, page: HistoryAnswer, expected?: Seq) {
  let last = -1;
  let end: EventRecord | undefined;
  for (const record of page.records) {
    if (record.run !== run || record.seq <= last) return null;
    last = record.seq;
    if (record.kind !== "run_frozen") continue;
    if (
      end !== undefined ||
      record.data.completion !== "cancelled" ||
      record.data.cause !== "process_died" ||
      (expected !== undefined && expected !== record.seq)
    )
      return null;
    end = record;
  }
  return end;
}

export function recoveryOf(run: RunId, page: HistoryAnswer, expected?: Seq): Recovery | null {
  const end = interruption(run, page, expected);
  if (end == null) return null;
  const calls: EventRecord[] = [];
  const replies = new Map<string, EventRecord>();
  const seen = new Set<string>();
  const ambiguous = new Set<string>();
  let recent: Receipt | null = null;
  let checkpoint: GitOid | null = null;
  let base: GitOid | null = null;
  let commits = 0;
  let uncertain = false;
  let start: EventRecord | undefined;
  for (const record of page.records) {
    if (record.seq >= end.seq) break;
    const { kind, data, seq } = record;
    if (kind === "run_started") {
      if (start !== undefined) return null;
      start = record;
    }
    if (kind === "checkpoint_committed") {
      if (oid(data.oid) && !("job" in data)) {
        base ??= data.oid;
        checkpoint = data.oid;
        commits += 1;
      } else if ("oid" in data || typeof data.job !== "string") {
        uncertain = true;
        checkpoint = null;
      }
    }
    if (kind === "model_returned" || kind === "harness_answered") recent = { at: seq, kind };
    if (kind !== "tool_called" && kind !== "tool_result") continue;
    const id = idOf(record);
    if (kind === "tool_called") {
      calls.push(record);
      if (id === null) continue;
      if (seen.has(id)) ambiguous.add(id);
      seen.add(id);
    } else if (id !== null) {
      if (!seen.has(id) || replies.has(id)) ambiguous.add(id);
      replies.set(id, record);
    }
  }
  const inspect: Inspect[] = [];
  for (const call of calls) {
    const id = idOf(call);
    const name = nameOf(call);
    const at = call.seq;
    const reply = id === null || ambiguous.has(id) ? undefined : replies.get(id);
    if (reply === undefined || name === "" || name !== nameOf(reply)) {
      inspect.push({ at, name, outcome: "unknown" });
      continue;
    }
    const { error, result } = reply.data;
    if (error !== undefined || !answered(result)) {
      const failed =
        result == null &&
        failure(error) &&
        error.retry !== "unknown" &&
        error.code !== "E_TOOL_OUTCOME_UNKNOWN";
      inspect.push({ at, name, reply: reply.seq, outcome: failed ? "failed" : "unknown" });
      continue;
    }
    if (recent === null || recent.at < reply.seq)
      recent = { kind: "tool_result", name, at: reply.seq, called: at };
  }
  const session = start?.data.session_began;
  return {
    run,
    freeze: end.seq,
    opening: start?.seq ?? null,
    room: session == null || sequence(session) ? (start?.addr ?? null) : null,
    session: sequence(session) ? session : null,
    recent,
    inspect,
    partial: page.earlier != null || start === undefined,
    task: requestText(start?.data.task),
    goal: requestText(start?.data.goal),
    checkpoint,
    base: !uncertain && commits > 1 && start !== undefined && page.earlier == null ? base : null,
  };
}

export function canPrepareRecovery(
  report: Recovery,
  room: Address | null,
  current: Seq | null,
): boolean {
  return (
    !report.partial &&
    report.task !== "" &&
    room !== null &&
    room === report.room &&
    report.opening !== null &&
    (current === null || current < report.opening) &&
    (report.session === null || current === report.session)
  );
}

export function receiptText(lang: Lang, row: Receipt | null): string {
  if (row === null) return say(lang, "recovery_no_receipt");
  const label =
    row.kind === "tool_result"
      ? row.name
      : row.kind === "model_returned"
        ? say(lang, "recovery_reply")
        : say(lang, "recovery_harness");
  return label + " · #" + String(row.at);
}

export function inspectText(lang: Lang, row: Inspect): string {
  const why = say(lang, row.outcome === "unknown" ? "talk_call_unknown" : "results_failed");
  const reply = row.reply === undefined ? "" : " → #" + String(row.reply);
  return why + " · " + (row.name || say(lang, "recovery_tool")) + " #" + String(row.at) + reply;
}

export function handoffText(lang: Lang, report: Recovery): string {
  const lines = [
    say(lang, "recovery_next"),
    report.run + " · #" + String(report.freeze),
    say(lang, "recovery_last") + " · " + receiptText(lang, report.recent),
  ];
  if (report.checkpoint !== null)
    lines.push(say(lang, "recovery_checkpoint") + " · " + report.checkpoint);
  if (report.partial) lines.push(say(lang, "recovery_partial"));
  for (const row of report.inspect) lines.push(inspectText(lang, row));
  if (report.goal !== "") lines.push(say(lang, "recovery_goal"), report.goal);
  if (report.task !== "") lines.push(say(lang, "recovery_task"), report.task);
  lines.push(say(lang, "recovery_caution"));
  return lines.join("\n");
}

export function prepareHandoff(
  door: PreferenceDoor,
  place: string,
  message: string,
): () => boolean {
  const task = door.assignmentDraft(place, "task");
  const criteria = door.assignmentDraft(place, "criteria");
  const version = task.selected();
  const condition = criteria.selected();
  const unchanged = () =>
    task.selected() === version && criteria.selected() === condition && criteriaEmpty(door, place);
  const ready = task.empty() && unchanged();
  const slot = version === "" ? place : `task:${place}:${version}`;
  return () => {
    if (!ready || !task.empty() || !unchanged()) return false;
    if (!door.rewriteDraft(slot, { before: "", stored: message, effective: message })) return false;
    if (task.read().text === message && task.stored() === message && unchanged()) return true;
    door.rewriteDraft(slot, { before: message, stored: "", effective: "" });
    return false;
  };
}
