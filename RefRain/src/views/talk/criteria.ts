// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { RunBelief } from "../../core/belief";
import { LANGS, say, type Lang } from "../../core/lang";
import type { PreferenceDoor } from "../../core/prefs";
import { MAYOR } from "../../core/route";
import { get, readable, writable } from "../../core/store";
import type { Address, Command, Mode } from "../../wire";
import { draftPlace } from "./draft";
import type { SpeechTarget } from "./speech";

export function dispatchGoal(room: Address | null, lang: Lang, criteria = ""): string {
  return room === MAYOR ? say(lang, "talk_goal") : criteria.trim();
}

export function takesCriteria(target: SpeechTarget | undefined, mode: Mode): boolean {
  return (
    target !== undefined && target.room !== MAYOR && target.run === undefined && mode === "work"
  );
}

function plannerGoal(words: string): boolean {
  return LANGS.some((lang) => words === say(lang, "talk_goal"));
}

export function lastCriteria(runs: readonly { readonly goal: string | null }[]): string | null {
  for (let index = runs.length - 1; index >= 0; index--) {
    const goal = runs[index]?.goal?.trim() ?? "";
    if (goal !== "" && !plannerGoal(goal)) return goal;
  }
  return null;
}

export type PriorAssignment = Pick<RunBelief, "addr" | "goal"> & {
  readonly keepGoal?: boolean | undefined;
};

export function retryCondition(
  room: Address | null,
  mode: Mode,
  goal: string | null,
  by?: string | null,
): string | null {
  if (room === null || room === MAYOR || mode !== "work") return null;
  const words = goal?.trim() ?? "";
  return words !== "" && (by !== "person" || plannerGoal(words)) ? words : null;
}

export function retryAssignment(
  prior: PriorAssignment | undefined,
  mode: Mode,
): PriorAssignment | undefined {
  return prior === undefined || mode === "work" ? prior : { ...prior, keepGoal: false };
}

export function retryGoal(room: Address, lang: Lang, prior?: PriorAssignment): string {
  if (prior?.addr !== room) return dispatchGoal(room, lang);
  if (prior.keepGoal === false) return dispatchGoal(room, lang);
  const again = prior.keepGoal === true ? prior.goal : lastCriteria([prior]);
  return dispatchGoal(room, lang, again ?? "");
}

export function criteriaEmpty(door: PreferenceDoor, place: string): boolean {
  return door.assignmentDraft(place, "criteria").empty();
}

export function criteriaAt(door: PreferenceDoor, place: string | undefined) {
  const draft = place === undefined ? undefined : door.assignmentDraft(place, "criteria");
  const initial = draft?.read();
  let version = initial?.version ?? "";
  const text = writable(initial?.text ?? "");
  const needsReview = writable(false);
  let privateEdit = false;
  let decision = 0;
  let approved: { version: string; text: string } | undefined;
  const unkept = draft?.unkept ?? readable(false);
  const cleanupFailed = writable(
    draft !== undefined && initial?.text === "" && get(unkept) && !draft.empty(),
  );

  function review(): boolean {
    const words = get(text);
    if (draft === undefined || words.trim() === "") return true;
    const current = draft.read();
    if (privateEdit && draft.stored() !== undefined) privateEdit = false;
    const ready =
      (version === current.version && words === current.text) ||
      (approved?.version === current.version && approved.text === current.text) ||
      privateEdit;
    if (!ready) {
      if (!get(needsReview)) decision++;
      approved = undefined;
    }
    needsReview.set(!ready);
    return ready;
  }

  function guard(): () => boolean {
    const started = version;
    const choice = decision;
    return () => choice === decision && (started !== version || review());
  }

  function decide(keep: boolean): void {
    if (!get(needsReview)) return;
    decision++;
    approved = keep ? draft?.read() : undefined;
    if (!keep) text.set("");
    needsReview.set(false);
  }

  function write(words: string): void {
    approved = undefined;
    needsReview.set(false);
    version = draft?.write(words) ?? "";
    privateEdit = draft?.stored() === undefined;
    text.set(words);
    if (!get(unkept)) cleanupFailed.set(false);
  }

  function accept(command: Command, delivered: string): void {
    if (!("dispatch" in command) || draft === undefined || place === undefined) return;
    const sent = command.dispatch;
    if (
      sent.policy.mode !== "work" ||
      sent.addr === MAYOR ||
      (sent.resume == null
        ? place !== sent.addr && !place.startsWith(`${sent.addr}:`)
        : place !== draftPlace(sent.addr, sent.resume))
    )
      return;
    if (!draft.clear(delivered, sent.goal)) cleanupFailed.set(true);
    else if (!get(unkept)) cleanupFailed.set(false);
    if (version === delivered && get(text).trim() === sent.goal) {
      approved = undefined;
      needsReview.set(false);
      text.set("");
    }
  }

  return {
    text,
    needsReview,
    review,
    guard,
    decide,
    write,
    accept,
    unkept,
    cleanupFailed,
    get version() {
      return version;
    },
  };
}
