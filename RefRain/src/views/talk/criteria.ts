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
import { clearAcceptedDraft, draftPlace } from "./draft";
import type { SpeechTarget } from "./speech";

export function dispatchGoal(room: Address | null, lang: Lang, criteria = ""): string {
  return room === MAYOR ? say(lang, "talk_goal") : criteria.trim();
}

export function takesCriteria(target: SpeechTarget | undefined, mode: Mode): boolean {
  return (
    target !== undefined && target.room !== MAYOR && target.run === undefined && mode === "work"
  );
}

export function lastCriteria(runs: readonly { readonly goal: string | null }[]): string | null {
  for (let index = runs.length - 1; index >= 0; index--) {
    const goal = runs[index]?.goal?.trim() ?? "";
    if (goal !== "" && !LANGS.some((lang) => goal === say(lang, "talk_goal"))) return goal;
  }
  return null;
}

export type PriorAssignment = Pick<RunBelief, "addr" | "goal">;

export function retryGoal(room: Address, lang: Lang, prior?: PriorAssignment): string {
  const again = prior?.addr === room ? lastCriteria([prior]) : null;
  return dispatchGoal(room, lang, again ?? "");
}

export function criteriaAt(door: PreferenceDoor, place: string | undefined) {
  const key = place === undefined ? undefined : `criteria:${place}`;
  const text = writable(key === undefined ? "" : door.draft(key));
  function write(words: string): void {
    text.set(words);
    if (key !== undefined) door.setDraft(key, words);
  }
  function accept(command: Command): void {
    if (!("dispatch" in command)) return;
    const sent = command.dispatch;
    if (
      sent.policy.mode === "work" &&
      sent.addr !== MAYOR &&
      (sent.resume == null
        ? place === sent.addr || place?.startsWith(`${sent.addr}:`) === true
        : place === draftPlace(sent.addr, sent.resume)) &&
      sent.goal === get(text).trim()
    ) {
      clearAcceptedDraft(door, key, get(text));
      text.set("");
    }
  }
  return {
    text,
    write,
    accept,
    unkept: key === undefined ? readable(false) : door.draftUnkept(key),
  };
}
