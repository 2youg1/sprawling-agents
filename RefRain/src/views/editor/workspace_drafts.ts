// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Option, Schema } from "effect";
import { createSignal } from "solid-js";
import type { EditorChange } from "../../core/document_pos";
import {
  distinctDrafts,
  discardWorkspaceDrafts,
  preservePendingDrafts,
  readWorkspaceDrafts,
  replaceWorkspaceDraft,
  type Draft,
} from "../../core/document_save";
import { preferences } from "../../core/prefs";
import { B3Hash } from "../../wire";

export function workspaceDrafts(prefs = preferences()) {
  const versionOf = Schema.decodeUnknownOption(B3Hash);
  const [earlier, setEarlier] = createSignal<readonly Draft[]>([]);
  const [unkept, setUnkept] = createSignal(false);
  const [discardRefused, setDiscardRefused] = createSignal(false);
  let observed: Draft | null = null;
  let pending: string | undefined;
  let key: string | undefined;
  let closed: { readonly stored: string | undefined; readonly effective: string } | undefined;
  let current = { version: "", length: 0 };
  let unsubscribe: (() => void) | undefined;

  function follow(version: string, length: number): void {
    current = { version, length };
    refreshFromStorage();
  }

  function refreshFromStorage(): void {
    if (key === undefined) return;
    const stored = prefs.storedDraft(key) ?? "";
    const effective = prefs.draft(key);
    const earlier = readWorkspaceDrafts(stored, current.version, current.length).earlier;
    setEarlier(
      effective === stored
        ? earlier
        : distinctDrafts([
            ...earlier,
            ...readWorkspaceDrafts(effective, current.version, current.length).earlier,
          ]),
    );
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
      const durable = prefs.storedDraft(key);
      const restored = readWorkspaceDrafts(stored, version, length).active;
      observed = stored === durable ? restored : null;
      pending = restored !== null && stored !== durable ? stored : undefined;
      unsubscribe = prefs.draftUnkept(key).subscribe(setUnkept);
      globalThis.addEventListener("storage", refreshFromStorage);
      return restored?.changes ?? [];
    },
    keep(version: string, length: number, changes: readonly EditorChange[]): void {
      if (key === undefined) return;
      const stored = prefs.storedDraft(key);
      const effective = prefs.draft(key);
      if (closed !== undefined && (stored !== closed.stored || effective !== closed.effective))
        return;
      const hash = Option.getOrNull(versionOf(version));
      if (hash === null) return;
      current = { version, length };
      const next = { version: hash, changes };
      const ownsPending = pending !== undefined && effective === pending;
      const replacement =
        stored === undefined ? null : replaceWorkspaceDraft(stored, observed, next);
      const updated =
        replacement !== null && effective !== stored && (replacement !== stored || ownsPending)
          ? preservePendingDrafts(replacement, effective, ownsPending)
          : replacement;
      if (updated === null) {
        setUnkept(true);
        return;
      }
      if (updated !== stored) {
        prefs.setDraft(key, updated);
        pending = prefs.storedDraft(key) === updated ? undefined : updated;
      } else if (ownsPending) {
        prefs.forgetPendingDraft(key);
        pending = undefined;
      }
      if (prefs.storedDraft(key) === updated) observed = changes.length === 0 ? null : next;
      if (closed === undefined) refreshFromStorage();
    },
    discard(confirmed: readonly Draft[]): boolean {
      if (key === undefined) return false;
      const stored = prefs.storedDraft(key);
      const effective = prefs.draft(key);
      const pruning = (row: string) =>
        discardWorkspaceDrafts(row, current.version, current.length, confirmed);
      const kept = stored === undefined ? null : pruning(stored);
      const local = effective === stored ? kept : pruning(effective);
      const success =
        stored !== undefined &&
        kept !== null &&
        local !== null &&
        prefs.rewriteDraft(key, { before: stored, stored: kept, effective: local });
      setDiscardRefused(!success);
      if (success) {
        if (pending === effective) pending = local === kept ? undefined : local;
        refreshFromStorage();
      }
      return success;
    },
    close() {
      if (key !== undefined)
        closed = { stored: prefs.storedDraft(key), effective: prefs.draft(key) };
      unsubscribe?.();
      globalThis.removeEventListener("storage", refreshFromStorage);
    },
  };
}
