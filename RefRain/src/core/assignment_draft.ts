// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { mintIdem } from "./idem";
import type { Rows } from "./rows";
import { derived, get } from "./store";

export type DraftField = "task" | "criteria";

export function assignmentDraft(rows: Rows, prefix: string, at: string, field: DraftField) {
  const index = `${prefix}${field}-version:${at}`;
  const displaced = `${prefix}${field}-displaced:${at}`;
  const legacy = field === "task" ? prefix + at : `${prefix}criteria:${at}`;
  const group = `${prefix}${field}:${at}`;
  const slot = (version: string) => (version === "" ? legacy : `${group}:${version}`);
  const selected = () => rows.getItem(index) ?? "";
  const unkept = derived(rows.unkept, (keys) => {
    const current = slot(selected());
    if (rows.tabOnly && rows.getItem(current) === null) return false;
    if (keys.has(index) || keys.has(current)) return true;
    if (keys.size === 0 || rows.storedItem(index) !== undefined) return false;
    return [...keys].some((key) => key.slice(0, key.lastIndexOf(":")) === group);
  });

  function read() {
    const initial = selected();
    const text = rows.getItem(slot(initial)) ?? "";
    const version = selected();
    return { version, text: initial === version ? text : (rows.getItem(slot(version)) ?? "") };
  }

  function stored(): string | undefined {
    const version = rows.storedItem(index);
    if (version === undefined) return undefined;
    const words = rows.storedItem(slot(version ?? ""));
    if (version !== rows.storedItem(index)) return undefined;
    return words === null ? "" : words;
  }

  function write(words: string): string {
    const previous = rows.storedItem(index);
    const pending = get(rows.unkept).has(index) ? selected() : undefined;
    const version = mintIdem();
    const key = slot(version);
    if (words !== "") rows.setItem(key, words);
    if (get(rows.unkept).has(key)) rows.stage(index, version);
    else rows.setItem(index, version);
    const local = get(rows.unkept).has(index);
    if (local && !rows.tabOnly)
      rows.stage(displaced, previous === undefined ? "?" : (previous ?? ""));
    else rows.forgetPending(displaced);
    const stale = new Set([pending, local ? undefined : previous]);
    for (const old of stale) {
      if (old === undefined || (local && old === previous)) continue;
      const prior = slot(old ?? "");
      if (rows.getItem(prior) !== null) rows.removeItem(prior);
      rows.forgetPending(prior);
    }
    return version;
  }

  function clear(version: string, accepted: string): boolean {
    const key = slot(version);
    const local = rows.getItem(key);
    const retry = local === "" && get(rows.unkept).has(key);
    const saved = retry ? rows.storedItem(key) : local;
    if (saved === undefined) return false;
    if (retry && saved === null) rows.forgetPending(key);
    if (saved === null && rows.storedItem(key) === undefined) {
      rows.stage(key, "");
      return false;
    }
    if (saved !== null && saved.trim() === accepted) {
      rows.removeItem(key);
      if (get(rows.unkept).has(key)) {
        const remaining = rows.storedItem(key);
        if (remaining === null || remaining === "") rows.forgetPending(key);
        else rows.setItem(key, "");
      }
    }
    if (selected() === version) {
      if (get(rows.unkept).has(index) && get(rows.unkept).has(displaced)) {
        const prior = rows.getItem(displaced);
        const current = rows.storedItem(index);
        if (
          (current === undefined || prior === "?" || prior === (current ?? "")) &&
          stored() !== ""
        )
          return false;
      }
      rows.forgetPending(displaced);
      rows.forgetPending(index);
    }
    return !get(rows.unkept).has(key);
  }

  return {
    read,
    stored,
    selected,
    write,
    clear,
    unkept,
    empty: () => !rows.tabOnly && read().text === "" && stored() === "",
  };
}
