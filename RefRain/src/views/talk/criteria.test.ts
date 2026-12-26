// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import assert from "node:assert/strict";

import { dispatch, FIRST_POLICY, steer } from "../../core/commands";
import { say } from "../../core/lang";
import { loadPreferences } from "../../core/prefs";
import { MAYOR } from "../../core/route";
import { keptRows, memory } from "../../core/rows";
import { get } from "../../core/store";
import { Address, RunId, Seq } from "../../wire";
import {
  criteriaAt,
  criteriaEmpty,
  dispatchGoal,
  lastCriteria,
  retryCondition,
  retryGoal,
  takesCriteria,
} from "./criteria";
import { draftAt, draftPlace } from "./draft";

const room = Address.make("lab/review");
const original = "check both guides";
const condition = "list broken links";

describe("the completion condition of one assignment", () => {
  test("project work starts directly unless the writer states the condition", () => {
    expect(dispatchGoal(room, "en")).toBe("");
    expect(dispatchGoal(room, "zh", "  ")).toBe("");
    expect(dispatchGoal(MAYOR, "en")).toBe(say("en", "talk_goal"));
    expect(dispatchGoal(room, "zh", condition)).toBe(condition);
    expect(takesCriteria({ room, session: null, run: undefined }, "work")).toBe(true);
    expect(takesCriteria({ room: MAYOR, session: null, run: undefined }, "work")).toBe(false);
    expect(takesCriteria({ room, session: null, run: undefined }, "chat")).toBe(false);
    expect(
      takesCriteria(
        { room, session: null, run: RunId.make("00000000-0000-4000-8000-000000000001") },
        "work",
      ),
    ).toBe(false);
    expect(takesCriteria(undefined, "work")).toBe(false);
    const send = (goal: string) =>
      dispatch({ addr: room, task: original, goal, policy: FIRST_POLICY, effort: null });
    expect(send(dispatchGoal(room, "zh"))).toMatchObject({ dispatch: { goal: "" } });
    expect(send(dispatchGoal(room, "en", condition))).toMatchObject({
      dispatch: { goal: condition },
    });
    expect(
      dispatch({
        addr: room,
        task: original,
        goal: condition,
        policy: { ...FIRST_POLICY, mode: "chat" },
        effort: null,
      }),
    ).toMatchObject({ dispatch: { goal: "" } });
  });

  test("criteria do not cross sessions or replace the task, and only a matching acceptance clears them", () => {
    const door = loadPreferences(memory(), "en");
    const place = draftPlace(room, Seq.make(9));
    door.setDraft(place, original);
    const current = criteriaAt(door, place);
    current.write(condition);
    expect(get(criteriaAt(door, place).text)).toBe(condition);
    expect(get(criteriaAt(door, draftPlace(room, null)).text)).toBe("");
    expect(door.draft(place)).toBe(original);
    const sent = dispatch({
      addr: room,
      task: original,
      goal: condition,
      policy: FIRST_POLICY,
      effort: null,
    });
    const version = current.version;
    current.write("new");
    current.accept(sent, version);
    expect(get(current.text)).toBe("new");
    current.write(condition);
    current.accept(sent, version);
    expect(get(criteriaAt(door, place).text)).toBe(condition);
    current.accept(sent, current.version);
    expect(get(criteriaAt(door, place).text)).toBe("");
  });

  test("a delayed receipt cannot erase a newer condition saved by another composer", () => {
    const rows = memory();
    const local = loadPreferences(rows, "en");
    const other = loadPreferences(rows, "zh");
    const here = criteriaAt(local, room);
    const there = criteriaAt(other, room);
    const task = draftAt(local, room);
    task.replace(original);
    here.write(condition);
    const sent = dispatch({
      addr: room,
      task: original,
      goal: condition,
      policy: FIRST_POLICY,
      effort: null,
    });
    there.write("revised in a different tab");
    other.setDraft(room, "a new task");
    here.accept(sent, here.version);
    task.accept(original);
    expect(local.draft(room)).toBe("a new task");
    expect(get(here.text)).toBe("");
    expect(get(criteriaAt(loadPreferences(rows, "en"), room).text)).toBe(
      "revised in a different tab",
    );
  });

  test("a receipt on return checks the restored session before the visible box updates", () => {
    const door = loadPreferences(memory(), "en");
    const prior = draftPlace(room, Seq.make(12));
    door.setDraft(room, "current room task");
    door.setDraft(prior, "  " + original + "  ");
    const restored = draftAt(door, prior);
    expect(restored.accept(original)).toBe(true);
    expect(restored.read).toBe("");
    expect(door.draft(prior)).toBe("");
    expect(door.draft(room)).toBe("current room task");
    restored.replace("a separate follow-up");
    expect(restored.accept(original)).toBe(false);
    expect(restored.read).toBe("a separate follow-up");
    expect(door.draft(prior)).toBe("a separate follow-up");
  });

  test("a pending newline clears the accepted task without overwriting another tab", () => {
    const door = loadPreferences(memory(), "en");
    const task = draftAt(door, room);
    task.replace(original);
    task.keep(original + "\n");
    expect(task.accept(original)).toBe(true);
    task.flush();
    expect(draftAt(door, room).read).toBe("");

    task.replace("  " + original);
    task.keep(original + "  ");
    door.setDraft(room, "work from a second tab");
    expect(task.accept(original)).toBe(true);
    task.flush();
    expect(draftAt(door, room).read).toBe("work from a second tab");
  });

  test("a pending edit survives an acknowledgment before the debounce timer fires", () => {
    const door = loadPreferences(memory(), "en");
    const task = draftAt(door, room);
    task.replace(original);
    task.keep("follow-up work");
    task.accept(original);
    task.flush();
    expect(door.draft(room)).toBe("follow-up work");
  });

  test("a tab-only condition clears on receipt without deleting another tab’s durable edit", () => {
    const rows = memory();
    const door = loadPreferences(
      keptRows(() => ({
        ...rows,
        setItem: () => {
          assert.fail("local quota");
        },
      })),
      "en",
    );
    const here = criteriaAt(door, room);
    here.write(condition);
    expect(get(here.unkept)).toBe(true);
    const sent = dispatch({
      addr: room,
      task: original,
      goal: condition,
      policy: FIRST_POLICY,
      effort: null,
    });
    criteriaAt(loadPreferences(rows, "zh"), room).write("other tab");
    here.accept(sent, here.version);
    expect(get(here.unkept)).toBe(false);
    expect(get(here.text)).toBe("");
    expect(get(criteriaAt(door, room).text)).toBe("other tab");
  });

  test("a failed removal cannot erase a concurrent write on a second attempt", () => {
    const rows = memory();
    criteriaAt(loadPreferences(rows, "zh"), room).write(condition);
    let removals = 0;
    const door = loadPreferences(
      keptRows(() => ({
        ...rows,
        setItem: () => assert.fail("local quota"),
        removeItem: (key) => {
          removals++;
          if (removals === 1) {
            criteriaAt(loadPreferences(rows, "en"), room).write("new condition");
            assert.fail("another tab saved first");
          }
          rows.removeItem(key);
        },
      })),
      "en",
    );
    const here = criteriaAt(door, room);
    here.write(condition);
    here.accept(
      dispatch({ addr: room, task: original, goal: condition, policy: FIRST_POLICY, effort: null }),
      here.version,
    );
    expect(get(criteriaAt(door, room).text)).toBe("new condition");
    expect(removals).toBe(1);
  });

  test("chat, steering and dispatches to other rooms leave the condition ready for work", () => {
    const door = loadPreferences(memory(), "en");
    const here = criteriaAt(door, room);
    here.write(condition);
    const work = {
      addr: room,
      task: original,
      goal: condition,
      policy: FIRST_POLICY,
      effort: null,
    };
    here.accept(dispatch({ ...work, policy: { ...FIRST_POLICY, mode: "chat" } }), here.version);
    here.accept(steer(RunId.make("00000000-0000-4000-8000-000000000002"), original), here.version);
    here.accept(dispatch({ ...work, addr: Address.make("lab/notes") }), here.version);
    expect(get(criteriaAt(door, room).text)).toBe(condition);
  });

  test("a receipt for another historical session cannot clear this one", () => {
    const here = criteriaAt(loadPreferences(memory(), "en"), draftPlace(room, Seq.make(15)));
    here.write(condition);
    const sent = dispatch({
      addr: room,
      task: original,
      goal: condition,
      policy: FIRST_POLICY,
      effort: null,
      resume: Seq.make(16),
    });
    here.accept(sent, here.version);
    expect(get(here.text)).toBe(condition);
  });

  test("a retry carries the failed assignment's condition only in the same room", () => {
    const prior = { addr: room, goal: condition };
    expect(retryGoal(room, "en", prior)).toBe(condition);
    expect(retryGoal(Address.make("lab/notes"), "zh", prior)).toBe("");
    expect(retryGoal(room, "en", { addr: room, goal: say("zh", "talk_goal") })).toBe("");
    expect(retryGoal(room, "zh", { addr: room, goal: null })).toBe("");
    expect(retryGoal(MAYOR, "zh", prior)).toBe(say("zh", "talk_goal"));
    expect(
      dispatch({
        addr: room,
        task: original,
        goal: retryGoal(room, "en", prior),
        policy: { ...FIRST_POLICY, mode: "chat" },
        effort: null,
      }),
    ).toMatchObject({ dispatch: { goal: "" } });
  });

  test("reuse skips untranslated or legacy planner defaults and leaves blank work optional", () => {
    expect(
      lastCriteria([{ goal: condition }, { goal: say("zh", "talk_goal") }, { goal: null }]),
    ).toBe(condition);
    expect(lastCriteria([{ goal: " " }, { goal: say("en", "talk_goal") }])).toBeNull();
  });
});

describe("the exact condition version that left the composer", () => {
  const sent = dispatch({
    addr: room,
    task: original,
    goal: condition,
    policy: FIRST_POLICY,
    effort: null,
  });

  test("a new assignment may deliberately reuse the same condition in another tab", () => {
    const rows = memory();
    const local = loadPreferences(rows, "en");
    const other = loadPreferences(rows, "zh");
    const first = criteriaAt(local, room);
    first.write(condition);
    const version = first.version;
    other.setDraft(room, "next assignment");
    criteriaAt(other, room).write(condition);
    first.accept(sent, version);
    expect(get(first.text)).toBe("");
    expect(get(criteriaAt(local, room).text)).toBe(condition);
    expect(local.draft(room)).toBe("next assignment");
    const restored = criteriaAt(other, room);
    restored.accept(sent, version);
    expect(get(restored.text)).toBe(condition);
  });

  test("a write during removal cannot overwrite a new condition", () => {
    const rows = memory();
    const other = loadPreferences(rows, "zh");
    let racing = false;
    const local = loadPreferences(
      keptRows(() => ({
        ...rows,
        removeItem: (key) => {
          if (racing) {
            racing = false;
            criteriaAt(other, room).write("saved between the check and removal");
          }
          rows.removeItem(key);
        },
      })),
      "en",
    );
    const here = criteriaAt(local, room);
    here.write(condition);
    racing = true;
    here.accept(sent, here.version);
    expect(get(criteriaAt(other, room).text)).toBe("saved between the check and removal");
  });

  test("a refused durable cleanup must be visible after the condition is cleared", () => {
    const rows = memory();
    let blocked = false;
    const door = loadPreferences(
      keptRows(() => ({
        ...rows,
        setItem(key, value) {
          if (blocked) assert.fail("read only");
          rows.setItem(key, value);
        },
        removeItem: () => assert.fail("read only"),
      })),
      "en",
    );
    const here = criteriaAt(door, room);
    here.write(condition);
    blocked = true;
    here.accept(sent, here.version);
    expect(get(here.text)).toBe("");
    expect(get(here.cleanupFailed)).toBe(true);
    expect(get(criteriaAt(door, room).cleanupFailed)).toBe(true);
    expect(criteriaEmpty(door, room)).toBe(false);
  });

  test("a browser refusing removal can still clear the delivered version in place", () => {
    const rows = memory();
    const door = loadPreferences(
      keptRows(() => ({ ...rows, removeItem: () => assert.fail("cannot remove") })),
      "en",
    );
    const here = criteriaAt(door, room);
    here.write(condition);
    here.accept(sent, here.version);
    expect(get(here.cleanupFailed)).toBe(false);
    expect(get(criteriaAt(loadPreferences(rows, "en"), room).text)).toBe("");
    expect(criteriaEmpty(door, room)).toBe(true);
  });

  test("a project retry can explicitly preserve either language's old default", () => {
    for (const lang of ["en", "zh"] as const) {
      const goal = say(lang, "talk_goal");
      expect(retryCondition(room, "work", goal, "person")).toBe(goal);
      expect(retryCondition(room, "chat", goal)).toBeNull();
      expect(retryCondition(MAYOR, "work", goal)).toBeNull();
      expect(retryCondition(room, "work", condition, "person")).toBeNull();
      const prior = { addr: room, goal, keepGoal: true };
      expect(retryGoal(room, "en", prior)).toBe(goal);
      expect(retryGoal(Address.make("other/room"), "zh", prior)).toBe("");
    }
  });
});

describe("checking a destination before recovering a draft", () => {
  test("read both the visible and durable versions without writing, including older drafts", () => {
    const rows = memory();
    const door = loadPreferences(rows, "en");
    expect(criteriaEmpty(door, room)).toBe(true);
    door.setDraft(`criteria:${room}`, condition);
    const legacy = criteriaAt(door, room);
    expect(get(legacy.text)).toBe(condition);
    expect(criteriaEmpty(door, room)).toBe(false);
    legacy.write("updated");
    expect(get(criteriaAt(door, room).text)).toBe("updated");
    expect(criteriaEmpty(door, room)).toBe(false);
    const blocked = loadPreferences(
      keptRows(() => ({
        ...rows,
        setItem: () => assert.fail("full"),
        removeItem: () => assert.fail("read only"),
      })),
      "en",
    );
    const draft = criteriaAt(blocked, room);
    draft.write("");
    expect(get(criteriaAt(blocked, room).text)).toBe("");
    expect(get(criteriaAt(door, room).text)).toBe("updated");
    expect(criteriaEmpty(blocked, room)).toBe(false);
    legacy.write("");
    expect(criteriaEmpty(door, room)).toBe(true);
    draft.write("local");
    expect(get(criteriaAt(blocked, room).text)).toBe("local");
    expect(criteriaEmpty(blocked, room)).toBe(false);
    expect(criteriaEmpty(door, room)).toBe(true);
  });

  test("an unreadable browser store cannot prove an empty destination", () => {
    const disabled = keptRows(() => assert.fail("storage unavailable"));
    const locked = keptRows(() => ({ ...memory(), getItem: () => assert.fail("blocked") }));
    for (const rows of [disabled, locked]) {
      const door = loadPreferences(rows, "zh");
      expect(criteriaEmpty(door, room)).toBe(false);
    }
  });

  test("an interrupted write keeps the previous durable pointer and the tab's new text", () => {
    const rows = memory();
    const saved = loadPreferences(rows, "zh");
    criteriaAt(saved, room).write(condition);
    const blocked = loadPreferences(
      keptRows(() => ({
        ...rows,
        setItem: (key, value) => {
          if (key.includes("criteria-version:")) assert.fail("interrupted");
          rows.setItem(key, value);
        },
      })),
      "en",
    );
    const local = criteriaAt(blocked, room);
    local.write("next version");
    expect(get(local.unkept)).toBe(true);
    expect(get(criteriaAt(saved, room).text)).toBe(condition);
    expect(get(criteriaAt(blocked, room).text)).toBe("next version");
  });
});
