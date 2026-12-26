// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import assert from "node:assert/strict";

import { loadPreferences } from "../../core/prefs";
import { keptRows, memory } from "../../core/rows";
import { get } from "../../core/store";
import { Address } from "../../wire";
import { criteriaAt } from "./criteria";
import { draftAt } from "./draft";

const room = Address.make("lab/review");
const original = "check both guides";

test("a new task with identical wording survives another assignment's receipt", () => {
  const rows = memory();
  const first = loadPreferences(rows, "en");
  const other = loadPreferences(rows, "zh");
  const sent = draftAt(first, room);
  sent.replace(original);
  const version = sent.version;
  const later = draftAt(other, room);
  later.replace(original);
  criteriaAt(other, room).write("a different condition");
  expect(sent.accept(original, version)).toBe(true);
  expect(sent.read).toBe("");
  expect(draftAt(first, room).read).toBe(original);
  expect(first.storedDraft(room)).toBe(original);
  expect(later.accept(original, version)).toBe(false);
  expect(later.read).toBe(original);
  first.setDraft(room, "quoted text");
  expect(draftAt(other, room).read).toBe("quoted text");
});

test("a task written during receipt cleanup remains the active version", () => {
  const rows = memory();
  const other = loadPreferences(rows, "en");
  let racing = false;
  const door = loadPreferences(
    keptRows(() => ({
      ...rows,
      removeItem: (key) => {
        if (racing) {
          racing = false;
          draftAt(other, room).replace("another assignment");
        }
        rows.removeItem(key);
      },
    })),
    "en",
  );
  const sent = draftAt(door, room);
  sent.replace(original);
  racing = true;
  expect(sent.accept(original, sent.version)).toBe(true);
  expect(other.draft(room)).toBe("another assignment");
});

test("a failed removal stays visible even when the submitted message is gone", () => {
  const rows = memory();
  let blocked = false;
  const door = loadPreferences(
    keptRows(() => ({
      ...rows,
      removeItem: () => assert.fail("blocked"),
      setItem: (key, text) => {
        if (blocked) assert.fail("blocked");
        rows.setItem(key, text);
      },
    })),
    "en",
  );
  const task = draftAt(door, room);
  task.replace(original);
  blocked = true;
  expect(task.accept(original, task.version)).toBe(true);
  expect(task.read).toBe("");
  expect(get(door.draftUnkept(room))).toBe(true);
  expect(door.storedDraft(room)).toBe(original);
});

test("tab-only drafts stop warning after acceptance when the browser holds no copy", () => {
  const door = loadPreferences(
    keptRows(() => assert.fail("no store")),
    "en",
  );
  const task = draftAt(door, room);
  task.replace(original);
  expect(get(door.draftUnkept(room))).toBe(true);
  task.accept(original, task.version);
  expect(get(door.draftUnkept(room))).toBe(false);
});

test("losing browser access during receipt cleanup keeps the warning on return", () => {
  const rows = memory();
  let blocked = false;
  const door = loadPreferences(
    keptRows(() => ({
      ...rows,
      getItem: (key) => (blocked ? assert.fail("no access") : rows.getItem(key)),
      setItem: (key, text) => (blocked ? assert.fail("no access") : rows.setItem(key, text)),
      removeItem: (key) => (blocked ? assert.fail("no access") : rows.removeItem(key)),
    })),
    "en",
  );
  const task = draftAt(door, room);
  task.replace(original);
  blocked = true;
  expect(task.accept(original, task.version)).toBe(true);
  expect(get(door.draftUnkept(room))).toBe(true);
  expect(get(door.draftUnkept(`${room}:42`))).toBe(false);
  expect(get(criteriaAt(door, room).unkept)).toBe(false);
  blocked = false;
  expect(draftAt(door, room).read).toBe("");
  expect(get(door.draftUnkept(room))).toBe(true);
  expect(door.storedDraft(room)).toBe(original);
  task.replace("new work");
  expect(get(door.draftUnkept(room))).toBe(false);
});

for (const field of ["criteria", "task"] as const) {
  test(`an accepted ${field} keeps the old durable draft hidden after a refused index update`, () => {
    const rows = memory();
    let blocked = false;
    const door = loadPreferences(
      keptRows(() => ({
        ...rows,
        setItem(key, value) {
          if (blocked && key.includes("-version:")) assert.fail("no index update");
          rows.setItem(key, value);
        },
      })),
      "en",
    );
    const held = door.assignmentDraft(room, field);
    held.write("older words");
    blocked = true;
    const version = held.write("sent words");
    expect(held.clear(version, "sent words")).toBe(false);
    const again = door.assignmentDraft(room, field);
    expect(again.read().text).toBe("");
    expect(again.stored()).toBe("older words");
    expect(get(again.unkept)).toBe(true);
    if (field === "criteria") expect(get(criteriaAt(door, room).cleanupFailed)).toBe(true);
    blocked = false;
    again.write("next task");
    expect(again.stored()).toBe("next task");
    expect(get(again.unkept)).toBe(false);
  });
}
