// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { dispatch, FIRST_POLICY } from "../../core/commands";
import { say } from "../../core/lang";
import { loadPreferences } from "../../core/prefs";
import { MAYOR } from "../../core/route";
import { memory } from "../../core/rows";
import { get } from "../../core/store";
import { Address, RunId, Seq } from "../../wire";
import { criteriaAt, dispatchGoal, lastCriteria, takesCriteria } from "./criteria";
import { draftPlace } from "./draft";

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

  test("reuse skips untranslated or legacy planner defaults and leaves blank work optional", () => {
    expect(
      lastCriteria([{ goal: condition }, { goal: say("zh", "talk_goal") }, { goal: null }]),
    ).toBe(condition);
    expect(lastCriteria([{ goal: " " }, { goal: say("en", "talk_goal") }])).toBeNull();
  });
});
