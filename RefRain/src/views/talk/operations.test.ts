// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import assert from "node:assert/strict";
import { dispatch, FIRST_POLICY } from "../../core/commands";
import { Address, Seq } from "../../wire";
import { rememberOperation, retireOperation } from "./attachment_storage";
import { draftPlace } from "./draft";
import { savedFlight } from "./speech";

const room = Address.make("lab/review");

function operation(words: string, resume: Seq | null = null) {
  const command = dispatch({
    addr: room,
    task: words,
    resume,
    goal: "report the results",
    policy: FIRST_POLICY,
    effort: null,
  });
  if (!("dispatch" in command)) assert.fail("expected dispatch");
  return { command, key: command.dispatch.idem, words, attachments: [], beganAt: 1 };
}

test("saving a send keeps every earlier request flat, including legacy single records", () => {
  const oldest = operation("oldest");
  const middle = { ...operation("middle"), criteriaVersion: "a" };
  const latest = { ...operation("latest"), taskVersion: "b", criteriaVersion: "c" };
  expect(rememberOperation(undefined, oldest)).toEqual(oldest);
  const two = rememberOperation(oldest, middle);
  const three = rememberOperation(two, latest);
  expect(three).toEqual({ ...latest, earlier: [middle, oldest] });
  expect(rememberOperation(three, latest)).toEqual(three);
  expect(savedFlight(room, three)).toEqual(latest);
  const first = retireOperation(three, latest.key);
  expect(first.next).toEqual(two);
  expect(first.previous).toEqual(two);
  expect(savedFlight(room, first.previous)).toEqual(middle);
  const second = retireOperation(two, middle.key);
  expect(second.next).toEqual(oldest);
  expect(savedFlight(room, second.previous)).toEqual(oldest);
  expect(retireOperation(oldest, oldest.key).next).toBeUndefined();
});

test("an out-of-order receipt removes only its own request", () => {
  const oldest = operation("same words");
  const middle = operation("same words");
  const latest = operation("same words");
  const three = rememberOperation(rememberOperation(oldest, middle), latest);
  const received = retireOperation(three, middle.key);
  expect(received.next).toEqual(rememberOperation(oldest, latest));
  expect(received.previous).toEqual(oldest);
  const first = retireOperation(received.next, oldest.key);
  expect(first.next).toEqual(latest);
  expect(first.previous).toBeUndefined();
  expect(retireOperation(first.next, oldest.key).next).toBe(first.next);
});

test("invalid, mismatched or unrelated requests are never offered for recheck", () => {
  const old = operation("legacy");
  const another = operation("wrong key");
  const historical = operation("historical", Seq.make(7));
  expect(savedFlight(room, undefined)).toBeUndefined();
  expect(savedFlight(room, { ...old, key: another.key })).toBeUndefined();
  expect(savedFlight(room, { ...old, command: null })).toBeUndefined();
  expect(savedFlight("lab/other", old)).toBeUndefined();
  expect(savedFlight(room, historical)).toBeUndefined();
  expect(savedFlight(draftPlace(room, Seq.make(6)), historical)).toBeUndefined();
  expect(savedFlight(draftPlace(room, Seq.make(7)), historical)).toEqual(historical);
  expect(savedFlight(room, { ...old, command: null, earlier: [false, another] })).toEqual(another);
});
