// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { PreferenceDoor } from "../../core/prefs";
import type { Address, Seq } from "../../wire";

export function draftPlace(room: Address, began: Seq | null): string {
  return began === null ? room : `${room}:${String(began)}`;
}

export function clearAcceptedDraft(
  door: PreferenceDoor,
  at: string | undefined,
  words: string,
): void {
  if (at === undefined) return;
  const saved = door.draft(at);
  if (saved === "" || saved.trim() !== words.trim()) return;
  const removed = door.rewriteDraft(at, { before: saved, stored: "", effective: "" });
  if (removed || door.draft(at) !== saved) return;
  if (door.storedDraft(at) === saved) door.setDraft(at, "");
  else door.forgetPendingDraft(at);
}

const DRAFT_MS = 500;

export interface Draft {
  readonly read: string;

  keep(words: string): void;

  replace(words: string): void;
  accept(accepted: string): boolean;
  flush(): void;
}

export function draftAt(door: PreferenceDoor, at: string | undefined): Draft {
  let current = at === undefined ? "" : door.draft(at);
  let pending = false;
  let flushing: ReturnType<typeof setTimeout> | undefined = undefined;

  function flush(): void {
    if (flushing !== undefined) {
      clearTimeout(flushing);
      flushing = undefined;
    }
    if (pending && at !== undefined) door.setDraft(at, current);
    pending = false;
  }

  return {
    get read() {
      return current;
    },
    keep(words) {
      current = words;
      pending = true;
      if (flushing !== undefined) clearTimeout(flushing);
      flushing = setTimeout(flush, DRAFT_MS);
    },
    replace(words) {
      current = words;
      pending = true;
      flush();
    },
    accept(accepted) {
      if (current.trim() !== accepted) return false;
      pending = false;
      flush();
      clearAcceptedDraft(door, at, current);
      current = "";
      return true;
    },
    flush,
  };
}
