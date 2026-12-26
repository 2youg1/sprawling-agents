// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import assert from "node:assert/strict";
import { dispatch, FIRST_POLICY } from "../../core/commands";
import { loadPreferences } from "../../core/prefs";
import { MAYOR } from "../../core/route";
import { keptRows, memory } from "../../core/rows";
import { get } from "../../core/store";
import { Address } from "../../wire";
import { criteriaAt, retryAssignment, retryCondition, retryGoal } from "./criteria";

const room = Address.make("lab/review");
const goal = "compare both editions";
const sent = dispatch({ addr: room, task: "check", goal, policy: FIRST_POLICY, effort: null });

test("another tab clearing the same version requires a visible choice before sending", () => {
  const rows = memory();
  const first = criteriaAt(loadPreferences(rows, "en"), room);
  first.write(goal);
  const other = criteriaAt(loadPreferences(rows, "zh"), room);
  const check = other.guard();
  expect(check()).toBe(true);
  first.accept(sent, first.version);
  expect(check()).toBe(false);
  expect(get(other.needsReview)).toBe(true);
  expect(get(other.text)).toBe(goal);
  other.decide(true);
  expect(check()).toBe(false);
  expect(other.guard()()).toBe(true);
  expect(get(other.needsReview)).toBe(false);
  first.write(goal);
  expect(other.guard()()).toBe(false);
  other.decide(true);
  expect(other.guard()()).toBe(true);
  other.accept(sent, other.version);
  expect(get(other.text)).toBe("");
  expect(get(criteriaAt(loadPreferences(rows, "en"), room).text)).toBe(goal);
});

test("omitting the stale condition leaves any newer draft in the other tab alone", () => {
  const door = loadPreferences(memory(), "en");
  const first = criteriaAt(door, room);
  first.write(goal);
  const second = criteriaAt(door, room);
  first.write("another assignment");
  expect(second.review()).toBe(false);
  second.decide(false);
  expect(get(second.text)).toBe("");
  expect(second.guard()()).toBe(true);
  second.accept(
    dispatch({ addr: room, task: "fresh", goal: "", policy: FIRST_POLICY, effort: null }),
    second.version,
  );
  expect(get(criteriaAt(door, room).text)).toBe("another assignment");
});

test("typing a new condition during preparation keeps the earlier explicit choice separate", () => {
  const here = criteriaAt(loadPreferences(memory(), "en"), room);
  here.write(goal);
  const version = here.version;
  const check = here.guard();
  expect(check()).toBe(true);
  here.write("next");
  expect(check()).toBe(true);
  here.accept(sent, version);
  expect(get(here.text)).toBe("next");
  expect(here.review()).toBe(true);
});

test("a user can send fresh words even when the browser refuses storage access", () => {
  for (const rows of [
    keptRows(() => assert.fail("no storage")),
    keptRows(() => ({ ...memory(), getItem: () => assert.fail("cannot read") })),
    keptRows(() => ({ ...memory(), setItem: () => assert.fail("cannot save") })),
  ]) {
    const here = criteriaAt(loadPreferences(rows, "en"), room);
    here.write(goal);
    expect(here.guard()()).toBe(true);
    expect(get(here.text)).toBe(goal);
  }
});

test("a subsequent successful cleanup withdraws only the resolved warning", () => {
  const rows = memory();
  let denied = false;
  const door = loadPreferences(
    keptRows(() => ({
      ...rows,
      removeItem(key) {
        if (denied) assert.fail("read only");
        rows.removeItem(key);
      },
      setItem(key, value) {
        if (denied) assert.fail("read only");
        rows.setItem(key, value);
      },
    })),
    "en",
  );
  const here = criteriaAt(door, room);
  here.write(goal);
  denied = true;
  here.accept(sent, here.version);
  expect(get(here.cleanupFailed)).toBe(true);
  here.accept(sent, here.version);
  expect(get(here.cleanupFailed)).toBe(true);
  denied = false;
  here.accept(sent, here.version);
  expect(get(here.cleanupFailed)).toBe(false);
  expect(get(criteriaAt(loadPreferences(rows, "zh"), room).text)).toBe("");
});

test("only a human-authored goal can follow an ordinary work retry", () => {
  for (const source of ["city", "lab/lead", "", null, undefined]) {
    expect(retryCondition(room, "work", goal, source)).toBe(goal);
    expect(retryCondition(room, "work", " ", source)).toBeNull();
    expect(retryCondition(room, "chat", goal, source)).toBeNull();
    expect(retryCondition(MAYOR, "work", goal, source)).toBeNull();
  }
  expect(retryCondition(room, "work", goal, "person")).toBeNull();
});

test("retrying a refused chat message as work cannot restore a previous goal", () => {
  for (const keepGoal of [true, undefined, false]) {
    const prior = { addr: room, goal, keepGoal };
    const chat = retryAssignment(prior, "chat");
    expect(retryGoal(room, "zh", retryAssignment(chat, "work"))).toBe("");
    expect(retryAssignment(prior, "work")).toBe(prior);
  }
  expect(retryAssignment(undefined, "chat")).toBeUndefined();
});

test("losing storage access after saving a shared condition requires confirmation", () => {
  const rows = memory();
  let locked = false;
  const door = loadPreferences(
    keptRows(() => ({
      ...rows,
      getItem(key) {
        if (locked) assert.fail("permission revoked");
        return rows.getItem(key);
      },
    })),
    "en",
  );
  const here = criteriaAt(door, room);
  here.write(goal);
  const check = here.guard();
  expect(check()).toBe(true);
  locked = true;
  expect(check()).toBe(false);
  here.decide(true);
  expect(here.guard()()).toBe(true);
  here.write("entered while blocked");
  expect(here.guard()()).toBe(true);
});
