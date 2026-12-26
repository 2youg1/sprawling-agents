// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Option, Result, Schema } from "effect";

import type { IdemKey } from "../../wire";
import type { DraftAttachment } from "./attachments";

const databaseName = "refrain-attachment-drafts";
const table = "attachments";
const index = "draft";
const operations = "operations";
const region = Schema.Struct({
  x: Schema.Number,
  y: Schema.Number,
  width: Schema.Number,
  height: Schema.Number,
});
const stored = Schema.Array(
  Schema.Struct({
    id: Schema.String,
    workspace: Schema.String,
    file: Schema.String,
    label: Schema.String,
    version: Schema.String,
    selection: Schema.Union([
      Schema.Struct({
        kind: Schema.Literal("markdown"),
        from: Schema.Int,
        to: Schema.Int,
        text: Schema.String,
      }),
      Schema.Struct({
        kind: Schema.Literal("pdf-text"),
        page: Schema.Int,
        region,
        text: Schema.String,
      }),
      Schema.Struct({
        kind: Schema.Literal("pdf-region"),
        page: Schema.Int,
        region,
        image: Schema.instanceOf(Blob),
      }),
    ]),
  }),
);
const read = Schema.decodeUnknownOption(stored);

let opened: Promise<IDBDatabase | null> | undefined;

function database(): Promise<IDBDatabase | null> {
  opened ??= new Promise((resolve) => {
    const opening = Result.try(() => indexedDB.open(databaseName, 2));
    if (Result.isFailure(opening)) {
      resolve(null);
      return;
    }
    const request = opening.success;
    request.onupgradeneeded = () => {
      const db = request.result;
      if (!db.objectStoreNames.contains(table))
        db.createObjectStore(table, { keyPath: "id" }).createIndex(index, "draft");
      if (!db.objectStoreNames.contains(operations)) db.createObjectStore(operations);
    };
    request.onsuccess = () => {
      resolve(request.result);
    };
    request.onerror = () => {
      resolve(null);
    };
    request.onblocked = () => {
      resolve(null);
    };
  });
  return opened;
}

export async function emptyDraftStorage(draft: string): Promise<boolean> {
  const db = await database();
  if (db === null) return false;
  return new Promise((resolve) => {
    const opened = Result.try(() => {
      const tx = db.transaction([table, operations], "readonly");
      const files = tx.objectStore(table).index(index).count(draft);
      const flights = tx.objectStore(operations).count(draft);
      tx.oncomplete = () => {
        resolve(files.result === 0 && flights.result === 0);
      };
      tx.onabort = tx.onerror = () => {
        resolve(false);
      };
    });
    if (Result.isFailure(opened)) resolve(false);
  });
}

export async function readStoredAttachments(
  draft: string,
): Promise<readonly DraftAttachment[] | null> {
  const db = await database();
  if (db === null) return null;
  return new Promise((resolve) => {
    const opened = Result.try(() =>
      db.transaction(table, "readonly").objectStore(table).index(index).getAll(draft),
    );
    if (Result.isFailure(opened)) {
      resolve(null);
      return;
    }
    const request = opened.success;
    request.onsuccess = () => {
      resolve(Option.getOrNull(read(request.result)));
    };
    request.onerror = () => {
      resolve(null);
    };
  });
}

export async function editStoredAttachments(
  change: (store: IDBObjectStore) => void,
): Promise<boolean> {
  return transact(table, change);
}

export async function readStoredOperation(draft: string): Promise<unknown> {
  const db = await database();
  if (db === null) return undefined;
  return new Promise((resolve) => {
    const opened = Result.try(() =>
      db.transaction(operations, "readonly").objectStore(operations).get(draft),
    );
    if (Result.isFailure(opened)) {
      resolve(undefined);
      return;
    }
    const request = opened.success;
    request.onsuccess = () => {
      resolve(request.result);
    };
    request.onerror = () => {
      resolve(undefined);
    };
  });
}

interface Operation {
  readonly key: string;
  readonly earlier?: unknown;
}

function operation(value: unknown): value is Operation {
  return (
    typeof value === "object" && value !== null && "key" in value && typeof value.key === "string"
  );
}

export function matchesOperation(stored: unknown, key: IdemKey): boolean {
  return operation(stored) && stored.key === key;
}

export function pendingOperations(stored: unknown): readonly Operation[] {
  if (!operation(stored)) return [];
  const { earlier, ...latest } = stored;
  return Array.isArray(earlier) ? [latest, ...earlier.filter(operation)] : [latest];
}

function packed(operations: readonly Operation[]): Operation | undefined {
  const [latest, ...earlier] = operations;
  if (latest === undefined || earlier.length === 0) return latest;
  return { ...latest, earlier };
}

export function rememberOperation(stored: unknown, flight: { readonly key: IdemKey }) {
  const earlier = pendingOperations(stored).filter((row) => !matchesOperation(row, flight.key));
  return earlier.length === 0 ? flight : { ...flight, earlier };
}

export function retireOperation(stored: unknown, key: IdemKey) {
  const pending = pendingOperations(stored);
  const index = pending.findIndex((row) => matchesOperation(row, key));
  if (index < 0) return { next: stored, previous: undefined };
  return {
    next: packed(pending.filter((row) => !matchesOperation(row, key))),
    previous: packed(pending.slice(index + 1)),
  };
}

function changeOperations(draft: string, replace: (stored: unknown) => unknown): Promise<boolean> {
  return transact(operations, (store) => {
    const request = store.get(draft);
    request.onsuccess = () => {
      const result = Result.try(() => {
        const next = replace(request.result);
        if (next === request.result) return;
        if (next === undefined) store.delete(draft);
        else store.put(next, draft);
      });
      if (Result.isFailure(result)) store.transaction.abort();
    };
  });
}

export function saveStoredOperation(
  draft: string,
  flight: { readonly key: IdemKey },
): Promise<boolean> {
  return changeOperations(draft, (stored) => rememberOperation(stored, flight));
}

export async function forgetStoredOperation(
  draft: string,
  key: IdemKey,
  recover?: (previous: unknown) => void,
): Promise<boolean> {
  let previous: unknown;
  const saved = await changeOperations(draft, (stored) => {
    const retired = retireOperation(stored, key);
    previous = retired.previous;
    return retired.next;
  });
  if (saved && previous !== undefined) recover?.(previous);
  return saved;
}

async function transact(name: string, change: (store: IDBObjectStore) => void): Promise<boolean> {
  const db = await database();
  if (db === null) return false;
  return new Promise((resolve) => {
    const opened = Result.try(() => {
      const transaction = db.transaction(name, "readwrite");
      change(transaction.objectStore(name));
      return transaction;
    });
    if (Result.isFailure(opened)) {
      resolve(false);
      return;
    }
    const transaction = opened.success;
    transaction.oncomplete = () => {
      resolve(true);
    };
    transaction.onerror = () => {
      resolve(false);
    };
    transaction.onabort = () => {
      resolve(false);
    };
  });
}
