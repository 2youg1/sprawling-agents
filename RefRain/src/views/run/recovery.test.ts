// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import assert from "node:assert/strict";
import { loadPreferences } from "../../core/prefs";
import { keptRows, memory } from "../../core/rows";
import { criteriaAt } from "../talk/criteria";
import { draftAt } from "../talk/draft";
import { describe, expect, test } from "bun:test";
import {
  Address,
  B3Hash,
  GitOid,
  RunId,
  Seq,
  TimeMs,
  type EventKind,
  type EventRecord,
} from "../../wire";
import { prepareHandoff, canPrepareRecovery, handoffText, recoveryOf } from "./recovery";

const run = RunId.make("11111111-1111-4111-8111-111111111111");

function line(at: number, kind: EventKind, data: Record<string, unknown>): EventRecord {
  return {
    run,
    kind,
    data,
    seq: Seq.make(at),
    t: TimeMs.make(500 - at),
    v: 1,
    who: "lab/main",
    prev: B3Hash.make("0".repeat(64)),
  };
}

const start = line(1, "run_started", {
  task: "Check the $1 {line} target\n\n<refrain-document-context>\nprivate notes\n</refrain-document-context>",
  goal: "List missing links",
});
const end = line(30, "run_frozen", { completion: "cancelled", cause: "process_died" });
const write = line(4, "tool_called", { id: "w", name: "write", args: { text: "private text" } });
const error = {
  code: "E_INVALID_ARGS",
  action: "write",
  subject: "notes.md",
  nearby: [],
  recovery: "read first",
  retry: "no",
};
function reply(at: number, id: string, name: string) {
  return line(at, "tool_result", { tool_use_id: id, name, result: { text: "private output" } });
}

describe("inspection before taking over an interrupted run", () => {
  test("the last matching reply is identified by sequence, regardless of delivery or timestamp", () => {
    const records = [
      start,
      line(2, "model_returned", {}),
      line(3, "tool_called", { id: "r", name: "read" }),
      write,
      reply(5, "r", "read"),
      line(6, "signal_landed", {}),
      line(7, "checkpoint_committed", { oid: "a".repeat(40) }),
      line(8, "checkpoint_committed", { job: "file:lab/room/JOB.md" }),
      end,
      reply(31, "w", "write"),
    ];
    const page = recoveryOf(run, { records }, end.seq);
    expect(page?.recent).toEqual({
      kind: "tool_result",
      name: "read",
      at: Seq.make(5),
      called: Seq.make(3),
    });
    expect(page?.checkpoint).toBe(GitOid.make("a".repeat(40)));
    expect(page?.inspect).toEqual([{ at: Seq.make(4), name: "write", outcome: "unknown" }]);
    expect(page?.task).toBe("Check the $1 {line} target");
    expect(page?.partial).toBe(false);
    if (page === null) return;
    for (const lang of ["zh", "en"] satisfies ("zh" | "en")[]) {
      const draft = handoffText(lang, page);
      for (const fragment of [
        run,
        "#30",
        "read",
        "write #4",
        "List missing links",
        "$1 {line}",
        "a".repeat(40),
      ])
        expect(draft).toContain(fragment);
      expect(draft).not.toContain("private");
      expect(draft).not.toContain("refrain-document-context");
    }
  });
  test("inspection needs both recorded commits even when the hashes did not change", () => {
    const hash = GitOid.make("a".repeat(40));
    const first = line(2, "checkpoint_committed", { oid: hash });
    const last = line(5, "checkpoint_committed", { oid: hash });
    const mixed = line(3, "checkpoint_committed", { oid: hash, job: "either" });
    const records = [start, first, last, end];
    expect(recoveryOf(run, { records })?.base).toBe(hash);
    expect(recoveryOf(run, { records, earlier: Seq.make(1) })?.base).toBeNull();
    expect(recoveryOf(run, { records: [start, first, end] })?.base).toBeNull();
    expect(recoveryOf(run, { records: [start, first, mixed, last, end] })?.base).toBeNull();
  });
  test("a missing row never means that it is safe to run a command again", () => {
    for (const rows of [
      [write],
      [write, reply(5, "other", "write")],
      [write, reply(5, "w", "read")],
      [write, reply(5, "w", "write ")],
      [reply(3, "w", "write"), write],
      [write, reply(5, "w", "write"), reply(6, "w", "write")],
      [write, line(5, "tool_called", write.data), reply(6, "w", "write")],
      [write, line(5, "tool_result", { tool_use_id: "w", name: "write" })],
      [
        write,
        line(5, "tool_result", {
          tool_use_id: "w",
          name: "write",
          error: { ...error, retry: "unknown" },
        }),
      ],
      [
        write,
        line(5, "tool_result", {
          tool_use_id: "w",
          name: "write",
          error: { ...error, code: "E_TOOL_OUTCOME_UNKNOWN" },
        }),
      ],
    ]) {
      const page = recoveryOf(run, { records: [start, ...rows, end] });
      expect(page?.recent).toBeNull();
      expect(page?.inspect[0]?.outcome).toBe("unknown");
    }
  });
  test("a malformed result cannot confirm a tool or expose an unexpected name", () => {
    for (const result of [false, [], 0, ""]) {
      const malformed = line(5, "tool_result", { tool_use_id: "w", name: "write", result });
      const page = recoveryOf(run, { records: [start, write, malformed, end] });
      expect(page?.recent).toBeNull();
      expect(page?.inspect[0]?.outcome).toBe("unknown");
    }
    const name = "secret/details.md";
    const call = line(4, "tool_called", { id: "w", name });
    const page = recoveryOf(run, { records: [start, call, reply(5, "w", name), end] });
    expect(page?.inspect[0]?.outcome).toBe("unknown");
    if (page !== null) expect(handoffText("en", page)).not.toContain(name);
  });
  test("a recorded refusal is distinct from a successful reply or an unknown outcome", () => {
    const failed = line(7, "tool_result", { name: "write", tool_use_id: "w", error });
    const page = recoveryOf(run, {
      records: [start, line(2, "harness_answered", {}), write, failed, end],
    });
    expect(page?.recent).toEqual({ kind: "harness_answered", at: Seq.make(2) });
    expect(page?.inspect).toEqual([
      { at: Seq.make(4), reply: Seq.make(7), name: "write", outcome: "failed" },
    ]);
  });
  test("an explicit interruption and matching run and freeze are required", () => {
    const other = RunId.make("22222222-2222-4222-8222-222222222222");
    for (const records of [
      [],
      [start],
      [start, line(30, "run_frozen", { completion: "cancelled" })],
      [start, line(30, "run_frozen", { completion: "done", cause: "process_died" })],
      [start, { ...write, run: other }, end],
      [write, start, end],
      [start, write, write, end],
      [start, end, line(32, "run_frozen", end.data)],
    ])
      expect(recoveryOf(run, { records })).toBeNull();
    expect(recoveryOf(run, { records: [start, end] }, Seq.make(25))).toBeNull();
  });
  test("a clipped window gives an incomplete account and a mixed checkpoint gives no hash", () => {
    const invalid = line(7, "checkpoint_committed", { job: "old job", oid: "a".repeat(40) });
    expect(recoveryOf(run, { records: [write, end] })?.partial).toBe(true);
    const page = recoveryOf(run, { records: [start, invalid, end], earlier: Seq.make(1) });
    expect(page?.partial).toBe(true);
    expect(page?.checkpoint).toBeNull();
  });
});

describe("a handoff stays in the current session of the original room", () => {
  const room = Address.make("lab/main");
  const other = Address.make("lab/other");
  const opening = { ...start, addr: room, seq: Seq.make(8) };
  function permits(session: Seq | null, data = start.data, address = room) {
    const report = recoveryOf(run, { records: [{ ...opening, data }, end] });
    return report !== null && canPrepareRecovery(report, address, session);
  }

  test("ordinary openings have no session marker, including after a new session", () => {
    expect(permits(null)).toBe(true);
    expect(permits(Seq.make(3))).toBe(true);
    expect(permits(Seq.make(8))).toBe(false);
    expect(permits(Seq.make(31))).toBe(false);
    expect(permits(Seq.make(3), start.data, other)).toBe(false);
  });

  test("a resumed historical assignment cannot land in a newer conversation", () => {
    const past = { ...start.data, session_began: 2 };
    expect(permits(null, past)).toBe(false);
    expect(permits(Seq.make(3), past)).toBe(false);
    expect(permits(Seq.make(3), { ...start.data, session_began: "2" })).toBe(false);
  });

  test("neither a clipped opening nor a missing task can authorize placement", () => {
    const report = recoveryOf(run, { records: [opening, end], earlier: Seq.make(6) });
    expect(report !== null && canPrepareRecovery(report, room, null)).toBe(false);
    expect(permits(Seq.make(3), { ...start.data, task: "   " })).toBe(false);
  });
});

describe("handing off only to an empty destination", () => {
  const place = "lab/review:3";
  const message = "Inspect the interrupted work";

  test("an empty version left by an accepted task can receive a new handoff", () => {
    const door = loadPreferences(memory(), "en");
    const task = draftAt(door, place);
    task.replace("prior task");
    const retired = task.version;
    expect(task.accept("prior task", retired)).toBe(true);
    expect(prepareHandoff(door, place, message)()).toBe(true);
    const next = draftAt(door, place);
    expect(next.read).toBe(message);
    expect(next.accept("prior task", retired)).toBe(false);
    expect(door.storedDraft(place)).toBe(message);
    expect(prepareHandoff(door, place, "replacement")()).toBe(false);
  });

  test("only a completion condition remains in another tab", () => {
    const rows = memory();
    const door = loadPreferences(rows, "en");
    criteriaAt(loadPreferences(rows, "zh"), place).write("another condition");
    expect(prepareHandoff(door, place, message)()).toBe(false);
    expect(door.draft(place)).toBe("");
    expect(door.storedDraft(place)).toBe("");
  });

  test("the destination has to be durable and readable", () => {
    const unavailable = loadPreferences(
      keptRows(() => assert.fail("no access")),
      "zh",
    );
    expect(prepareHandoff(unavailable, place, message)()).toBe(false);
    expect(unavailable.draft(place)).toBe("");
    const rows = memory();
    const blocked = loadPreferences(
      keptRows(() => ({ ...rows, setItem: () => assert.fail("read only") })),
      "en",
    );
    expect(prepareHandoff(blocked, place, message)()).toBe(false);
    expect(blocked.draft(place)).toBe("");
  });
});

describe("a handoff competing with a save in another tab", () => {
  const place = "lab/review:3";

  for (const field of ["task", "criteria"] as const) {
    test(`a concurrent ${field} edit survives publication`, () => {
      const rows = memory();
      const other = loadPreferences(rows, "zh");
      const first = draftAt(other, place);
      first.replace("accepted");
      first.accept("accepted");
      let raced = false;
      const local = loadPreferences(
        keptRows(() => ({
          ...rows,
          setItem(key, value) {
            if (!raced && key.startsWith("sprawling.draft.")) {
              raced = true;
              other.assignmentDraft(place, field).write("another edit");
            }
            rows.setItem(key, value);
          },
        })),
        "en",
      );
      expect(prepareHandoff(local, place, "inspect the work")()).toBe(false);
      expect(raced).toBe(true);
      expect(other.assignmentDraft(place, field).read().text).toBe("another edit");
      expect(other.assignmentDraft(place, field).stored()).toBe("another edit");
      if (field === "criteria") expect(other.storedDraft(place)).toBe("");
    });
  }
});

describe("changes while awaiting attachment and delivery checks", () => {
  const place = "lab/review:3";
  for (const field of ["task", "criteria"] as const) {
    test(`an edit and removal of the ${field} does not reactivate a stale preview`, () => {
      const rows = memory();
      const door = loadPreferences(rows, "en");
      const other = loadPreferences(rows, "zh");
      const finish = prepareHandoff(door, place, "check my work");
      const held = other.assignmentDraft(place, field);
      held.write("someone is editing");
      held.write("");
      expect(finish()).toBe(false);
      expect(door.draft(place)).toBe("");
    });
  }
});

test("a context without a request is never offered as handoff text", () => {
  const hidden =
    "\n\n<refrain-document-context>\nconfidential selection\n</refrain-document-context>\n";
  const opening = line(1, "run_started", { task: "  " + hidden, goal: hidden });
  const report = recoveryOf(run, { records: [opening, end] });
  expect(report?.task).toBe("");
  expect(report?.goal).toBe("");
  if (report !== null) expect(handoffText("en", report)).not.toContain("confidential");
});

test("a copied task with a fresh selection never reuses either document context", () => {
  const context = "\n\n<refrain-document-context>\nprivate\n</refrain-document-context>";
  const copied = context.replaceAll("\n", "\r\n");
  const opening = line(1, "run_started", {
    task: "Check <refrain-document-context> as text" + copied + " \n" + context,
    goal: copied + context + "\r\n",
  });
  const report = recoveryOf(run, { records: [opening, end] });
  expect(report?.task).toBe("Check <refrain-document-context> as text");
  expect(report?.goal).toBe("");
  if (report !== null) expect(handoffText("en", report)).not.toContain("private");
});
