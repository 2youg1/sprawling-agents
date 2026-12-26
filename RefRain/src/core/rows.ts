// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Result } from "effect";
import { readable, writable } from "./store";
import type { Readable } from "./store";

export interface Store {
  readonly getItem: (key: string) => string | null;
  readonly setItem: (key: string, value: string) => void;
  readonly removeItem: (key: string) => void;
}

export interface Rows extends Store {
  readonly tabOnly: boolean;
  readonly stage: (key: string, value: string) => void;
  readonly unkept: Readable<ReadonlySet<string>>;
  readonly storedItem: (key: string) => string | null | undefined;
  readonly forgetPending: (key: string) => void;
  readonly rewrite: (key: string, change: RowRewrite) => boolean;
}

interface RowRewrite {
  readonly before: string | null;
  readonly stored: string | null;
  readonly effective: string | null;
}

const NONE: Readable<ReadonlySet<string>> = readable(new Set());

export function memory(): Rows {
  const held = new Map<string, string>();
  return {
    tabOnly: false,
    stage: (key, value) => held.set(key, value),
    getItem: (key) => held.get(key) ?? null,
    storedItem: (key) => held.get(key) ?? null,
    forgetPending: () => undefined,
    rewrite: (key, { before, stored, effective }) => {
      if ((held.get(key) ?? null) !== before || stored !== effective) return false;
      if (stored === null) held.delete(key);
      else held.set(key, stored);
      return true;
    },
    setItem: (key, value) => {
      held.set(key, value);
    },
    removeItem: (key) => {
      held.delete(key);
    },
    unkept: NONE,
  };
}

function attempted<T>(act: () => T): T | null {
  return Result.getOrNull(Result.try(act));
}

interface Unkept {
  readonly store: Readable<ReadonlySet<string>>;
  mark(key: string, held: "tab" | "browser"): void;
}

function unkeptRows(): Unkept {
  const store = writable<ReadonlySet<string>>(new Set());
  return {
    store,
    mark(key, held) {
      store.update((names) => {
        if ((held === "tab") === names.has(key)) return names;
        const next = new Set(names);
        if (held === "tab") next.add(key);
        else next.delete(key);
        return next;
      });
    },
  };
}

function guarded(store: Store): Rows {
  const unkept = unkeptRows();
  const pending = new Map<string, string | null>();

  function write(key: string, value: string | null): void {
    if (value === null) store.removeItem(key);
    else store.setItem(key, value);
  }

  function change(key: string, value: string | null): void {
    const stored = attempted(() => {
      write(key, value);
      return true;
    });
    if (stored === null) pending.set(key, value);
    else pending.delete(key);
    unkept.mark(key, stored === null ? "tab" : "browser");
  }

  function forgetPending(key: string): void {
    if (pending.delete(key)) unkept.mark(key, "browser");
  }

  return {
    tabOnly: false,
    stage(key, value) {
      pending.set(key, value);
      unkept.mark(key, "tab");
    },
    getItem: (key) =>
      pending.has(key) ? (pending.get(key) ?? null) : attempted(() => store.getItem(key)),
    storedItem: (key) => attempted(() => ({ value: store.getItem(key) }))?.value,
    forgetPending,
    rewrite(key, { before, stored, effective }) {
      const accepted = attempted(() => {
        if (store.getItem(key) !== before) return false;
        if (stored !== before) write(key, stored);
        return true;
      });
      if (accepted !== true) return false;
      if (effective === stored) forgetPending(key);
      else {
        pending.set(key, effective);
        unkept.mark(key, "tab");
      }
      return true;
    },
    setItem: change,
    removeItem: (key) => change(key, null),
    unkept: unkept.store,
  };
}

function tabOnly(spare: Rows): Rows {
  const unkept = unkeptRows();
  return {
    tabOnly: true,
    stage(key, value) {
      spare.setItem(key, value);
      unkept.mark(key, "tab");
    },
    getItem: spare.getItem,
    storedItem: spare.storedItem,
    forgetPending: spare.forgetPending,
    rewrite(key, edit) {
      if (!spare.rewrite(key, edit)) return false;
      unkept.mark(key, edit.stored === null ? "browser" : "tab");
      return true;
    },
    setItem: (key, value) => {
      spare.setItem(key, value);
      unkept.mark(key, "tab");
    },
    removeItem: (key) => {
      spare.removeItem(key);
      unkept.mark(key, "browser");
    },
    unkept: unkept.store,
  };
}

export function keptRows(reach: () => Store): Rows {
  const store = attempted<Store>(reach);
  return store === null ? tabOnly(memory()) : guarded(store);
}

let reached: Rows | undefined;

export function browserRows(): Rows {
  reached ??= keptRows(() => localStorage);
  return reached;
}
