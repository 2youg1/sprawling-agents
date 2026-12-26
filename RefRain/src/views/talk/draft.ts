// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { PreferenceDoor } from "../../core/prefs";
import type { Address, Seq } from "../../wire";

export function draftPlace(room: Address, began: Seq | null): string {
  return began === null ? room : `${room}:${String(began)}`;
}

const DRAFT_MS = 500;

export interface Draft {
  readonly read: string;
  readonly version: string;

  keep(words: string): void;

  replace(words: string): void;
  accept(accepted: string, delivered?: string): boolean;
  flush(): void;
}

export function draftAt(door: PreferenceDoor, at: string | undefined): Draft {
  const draft = at === undefined ? undefined : door.assignmentDraft(at, "task");
  const initial = draft?.read();
  let current = initial?.text ?? "";
  let version = initial?.version ?? "";
  let pending = false;
  let flushing: ReturnType<typeof setTimeout> | undefined = undefined;

  function flush(): void {
    if (flushing !== undefined) {
      clearTimeout(flushing);
      flushing = undefined;
    }
    if (pending && draft !== undefined) version = draft.write(current);
    pending = false;
  }

  return {
    get version() {
      return version;
    },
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
    accept(accepted, delivered = version) {
      if (version !== delivered || current.trim() !== accepted) return false;
      pending = false;
      flush();
      draft?.clear(delivered, accepted);
      current = "";
      return true;
    },
    flush,
  };
}
