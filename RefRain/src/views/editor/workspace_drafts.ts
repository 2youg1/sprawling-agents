// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Option, Schema } from "effect";
import { createSignal } from "solid-js";
import type { EditorChange } from "../../core/document_pos";
import {
  discardWorkspaceDrafts,
  readWorkspaceDrafts,
  replaceWorkspaceDraft,
  type Draft,
} from "../../core/document_save";
import { preferences } from "../../core/prefs";
import { B3Hash } from "../../wire";

export function workspaceDrafts() {
  const prefs = preferences();
  const versionOf = Schema.decodeUnknownOption(B3Hash);
  const [earlier, setEarlier] = createSignal<readonly Draft[]>([]);
  const [unkept, setUnkept] = createSignal(false);
  const [discardRefused, setDiscardRefused] = createSignal(false);
  let observed: Draft | null = null;
  let key: string | undefined;
  let closed: { readonly stored: string | undefined } | undefined;
  let current = { version: "", length: 0 };
  let unsubscribe: (() => void) | undefined;

  function refresh(stored: string): void {
    setEarlier(readWorkspaceDrafts(stored, current.version, current.length).earlier);
  }

  function follow(version: string, length: number): void {
    current = { version, length };
    refreshFromStorage();
  }

  function refreshFromStorage(): void {
    const stored = key === undefined ? undefined : prefs.storedDraft(key);
    if (stored !== undefined) refresh(stored);
  }

  return {
    earlier,
    unkept,
    discardRefused,
    follow,
    open(identity: string | undefined, version: string, length: number): readonly EditorChange[] {
      if (identity === undefined) return [];
      key = `workspace-document:${identity}`;
      follow(version, length);
      const stored = prefs.draft(key);
      const restored = readWorkspaceDrafts(stored, version, length).active;
      observed = stored === prefs.storedDraft(key) ? restored : null;
      unsubscribe = prefs.draftUnkept(key).subscribe(setUnkept);
      globalThis.addEventListener("storage", refreshFromStorage);
      return restored?.changes ?? [];
    },
    keep(version: string, length: number, changes: readonly EditorChange[]): void {
      if (key === undefined) return;
      const stored = prefs.storedDraft(key);
      if (closed !== undefined && stored !== closed.stored) return;
      const hash = Option.getOrNull(versionOf(version));
      if (hash === null) return;
      current = { version, length };
      const next = { version: hash, changes };
      const updated = stored === undefined ? null : replaceWorkspaceDraft(stored, observed, next);
      if (updated === null) {
        setUnkept(true);
        return;
      }
      if (updated !== stored) prefs.setDraft(key, updated);
      if (prefs.storedDraft(key) === updated) observed = changes.length === 0 ? null : next;
      if (closed === undefined) refreshFromStorage();
    },
    discard(confirmed: readonly Draft[]): boolean {
      if (key === undefined) return false;
      const stored = prefs.storedDraft(key);
      const updated =
        stored === undefined
          ? null
          : discardWorkspaceDrafts(stored, current.version, current.length, confirmed);
      if (updated !== null && updated !== stored) prefs.setDraft(key, updated);
      const success = updated !== null && prefs.storedDraft(key) === updated;
      setDiscardRefused(!success);
      if (success) refresh(updated);
      return success;
    },
    close() {
      closed = { stored: key === undefined ? undefined : prefs.storedDraft(key) };
      unsubscribe?.();
      globalThis.removeEventListener("storage", refreshFromStorage);
    },
  };
}
