// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";

import type { LinkState } from "../../core/link";
import type { CommandReceipt } from "../../core/socket";
import { get, writable } from "../../core/store";
import { Address, IdemKey, RunId, Seq } from "../../wire";
import type { Command } from "../../wire";
import { matchesOperation } from "./attachment_storage";
import { attachmentsAt, keepAttachment } from "./attachments";
import { draftPlace } from "./draft";
import { reconcileSpeech, recheckSpeech, speechAt, submitSpeech } from "./speech";

const choice = {
  goal: "",
  effort: null,
  policy: { mode: "chat", write: "full", admit: "standing", landing: "ordinary" },
} satisfies Parameters<typeof submitSpeech>[3];

test("an old receipt cannot discard a later request stored under the same draft", () => {
  const first = IdemKey.make(`idem1-${"1".repeat(32)}`);
  const second = IdemKey.make(`idem1-${"2".repeat(32)}`);
  const stored = { key: second, words: "same text" };
  expect(matchesOperation(stored, first)).toBe(false);
  expect(matchesOperation(stored, second)).toBe(true);
  expect(matchesOperation(undefined, first)).toBe(false);
  expect(matchesOperation(null, first)).toBe(false);
  expect(matchesOperation({ words: "same text" }, first)).toBe(false);
});

test("a disconnected historical send keeps its material and retries the same request key", async () => {
  const room = Address.make("test/historical");
  const session = Seq.make(12);
  const key = draftPlace(room, session);
  const commandLog: Command[] = [];
  const state = writable<LinkState>({ kind: "live", city: null });
  const receipts = writable<ReadonlyMap<IdemKey, CommandReceipt>>(new Map());
  const door = {
    state,
    receipts,
    command: (command: Command) => {
      commandLog.push(command);
      return true;
    },
  };
  keepAttachment(key, {
    workspace: "book",
    file: "3",
    version: "abc",
    label: "paper.md",
    selection: { kind: "markdown", from: 0, to: 4, text: "mine" },
  });
  const target = { room, session, run: undefined, historical: true };
  expect(await submitSpeech(door, target, "Explain this", choice)).toBe("sent");
  const first = commandLog[0];
  expect(first).toMatchObject({ dispatch: { resume: session } });
  if (first === undefined || !("dispatch" in first)) return;
  expect(first.dispatch.resume).toBe(session);
  expect(first.dispatch.task).toContain('"text":"mine"');
  const unrelated = IdemKey.make(`idem1-${"a".repeat(32)}`);
  receipts.set(new Map([[unrelated, { kind: "accepted" }]]));
  expect(reconcileSpeech(door, key)).toBeNull();
  state.set({ kind: "backoff", attempt: 0 });
  expect(reconcileSpeech(door, key)).toBeNull();
  expect(get(speechAt(key)).kind).toBe("unknown");
  expect(get(attachmentsAt(key))).toHaveLength(1);
  state.set({ kind: "live", city: null });
  recheckSpeech(door, key);
  expect(commandLog[1]).toEqual(first);
  receipts.set(new Map([[first.dispatch.idem, { kind: "accepted" }]]));
  expect(reconcileSpeech(door, key)).toBe("Explain this");
  expect(get(attachmentsAt(key))).toEqual([]);
});

test("an ended run leaves its draft ready to send as a follow-up", async () => {
  const room = Address.make("test/ended");
  const key = draftPlace(room, null);
  const run = RunId.make("00000000-0000-4000-8000-000000000002");
  const state = writable<LinkState>({ kind: "live", city: null });
  const receipts = writable<ReadonlyMap<IdemKey, CommandReceipt>>(new Map());
  const commandLog: Command[] = [];
  const door = {
    state,
    receipts,
    command: (command: Command) => {
      commandLog.push(command);
      return true;
    },
  };
  keepAttachment(key, {
    workspace: "book",
    file: "5",
    version: "base",
    label: "paper.md",
    selection: { kind: "markdown", from: 0, to: 7, text: "excerpt" },
  });
  expect(await submitSpeech(door, { room, session: null, run }, "Elaborate", choice)).toBe("sent");
  const sent = commandLog[0];
  expect(sent).toMatchObject({ steer: { run } });
  if (sent === undefined || !("steer" in sent)) return;
  const error = {
    code: "E_INVALID_ARGS",
    action: "steer a run",
    subject: run,
    retry: "no",
    recovery: "the run ended before it accepted the steer",
    nearby: [],
    request: sent.steer.idem,
  } as const;
  receipts.set(new Map([[sent.steer.idem, { kind: "refused", error }]]));
  expect(reconcileSpeech(door, key)).toBeNull();
  expect(get(speechAt(key))).toEqual({
    kind: "refused",
    failures: [{ error, words: "Elaborate", goal: "" }],
  });
  expect(get(attachmentsAt(key))).toHaveLength(1);
  const refused = get(speechAt(key));
  expect(
    await submitSpeech(door, { room, session: null, run: undefined }, "Another request", {
      ...choice,
      guard: () => false,
    }),
  ).toBe("changed");
  expect(get(speechAt(key))).toBe(refused);
  expect(
    await submitSpeech(door, { room, session: null, run: undefined }, "Elaborate", choice),
  ).toBe("sent");
  const followUp = commandLog[1];
  expect(followUp).toMatchObject({ dispatch: { addr: room } });
  expect(followUp !== undefined && "dispatch" in followUp ? followUp.dispatch.task : "").toContain(
    "excerpt",
  );
});

test("a work dispatch and its recheck keep the explicit condition and the same request", async () => {
  const room = Address.make("test/criteria");
  const key = draftPlace(room, null);
  const state = writable<LinkState>({ kind: "live", city: null });
  const receipts = writable<ReadonlyMap<IdemKey, CommandReceipt>>(new Map());
  const commands: Command[] = [];
  const door = {
    state,
    receipts,
    command: (command: Command) => {
      commands.push(command);
      return true;
    },
  };
  const target = { room, session: null, run: undefined };
  const task = "check both guides";
  for (const goal of ["", "list broken links"]) {
    const work = {
      ...choice,
      goal,
      criteriaVersion: "local-version",
      taskVersion: "local-task",
      policy: { ...choice.policy, mode: "work" },
    } as const;
    expect(await submitSpeech(door, target, task, work)).toBe("sent");
    const sent = commands.at(-1);
    expect(sent).toMatchObject({ dispatch: { addr: room, task, goal } });
    if (sent === undefined || !("dispatch" in sent)) return;
    expect("criteriaVersion" in sent.dispatch).toBe(false);
    expect("taskVersion" in sent.dispatch).toBe(false);
    const pending = get(speechAt(key));
    expect("flight" in pending ? pending.flight.taskVersion : undefined).toBe("local-task");
    expect("flight" in pending ? pending.flight.criteriaVersion : undefined).toBe("local-version");
    state.set({ kind: "backoff", attempt: 0 });
    expect(reconcileSpeech(door, key)).toBeNull();
    state.set({ kind: "live", city: null });
    recheckSpeech(door, key);
    expect(commands.at(-1)).toEqual(sent);
    receipts.set(new Map([[sent.dispatch.idem, { kind: "accepted" }]]));
    expect(reconcileSpeech(door, key)).toBe(task);
  }
  expect(commands).toHaveLength(4);
});

test("conditions are checked after preparation and immediately before the wire send", async () => {
  const room = Address.make("test/changed");
  const commandLog: Command[] = [];
  const door = {
    state: writable<LinkState>({ kind: "live", city: null }),
    receipts: writable<ReadonlyMap<IdemKey, CommandReceipt>>(new Map()),
    command: (command: Command) => {
      commandLog.push(command);
      return true;
    },
  };
  const target = { room, session: null, run: undefined };
  let checked = 0;
  const work = {
    ...choice,
    goal: "list broken links",
    policy: { ...choice.policy, mode: "work" },
    guard: () => ++checked === 1,
  } as const;
  expect(await submitSpeech(door, target, "check", work)).toBe("changed");
  expect(commandLog).toEqual([]);
  expect(get(speechAt(room)).kind).toBe("idle");
  expect(await submitSpeech(door, target, "check", { ...work, guard: () => true })).toBe("sent");
  expect(commandLog).toHaveLength(1);
  expect(commandLog[0]).toMatchObject({ dispatch: { goal: work.goal } });
});
