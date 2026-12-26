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
import { criteriaAt, dispatchGoal, lastCriteria, retryGoal, takesCriteria } from "./criteria";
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
    current.write("new");
    current.accept(sent);
    expect(get(current.text)).toBe("new");
    current.write(condition);
    current.accept(sent);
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
    here.accept(sent);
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
    here.accept(sent);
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
            rows.setItem(key, "new condition");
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
    here.accept(dispatch({ ...work, policy: { ...FIRST_POLICY, mode: "chat" } }));
    here.accept(steer(RunId.make("00000000-0000-4000-8000-000000000002"), original));
    here.accept(dispatch({ ...work, addr: Address.make("lab/notes") }));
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
    here.accept(sent);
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
