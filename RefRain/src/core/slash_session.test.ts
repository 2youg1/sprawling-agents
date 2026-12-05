// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get, writable } from "./store";
import type { Writable } from "./store";

import { keepBranches } from "../views/talk/branching";
import { Address, RunId, Seq, Tag } from "../wire";
import type { Command, RunId as Run, SessionTags } from "../wire";
import { createBelief } from "./belief";
import type { Belief } from "./belief/shape";
import type { View } from "./route";
import { find, parse } from "./slash";
import type { SlashHands } from "./slash_hands";

describe("the session in main", () => {
  const ROOM = Address.make("lab/room1");
  const GOING = RunId.make("00000000-0000-4000-8000-000000000007");
  const SESSION: SessionTags = {
    city: Address.make("harbour"),
    room: ROOM,
    began: Seq.make(5),
    tags: [Tag.make("bug")],
  };
  const EMPTY: Belief = get(createBelief(() => 0).belief);

  interface Held {
    readonly hands: SlashHands;
    readonly belief: Writable<Belief>;
    readonly sent: Command[];
    readonly went: View[];
    readonly written: string[];
    readonly retagged: SessionTags[];
    readonly waiting: [Run, () => void][];
  }

  function held(live: boolean, tagged: SessionTags | null = SESSION): Held {
    const sent: Command[] = [];
    const went: View[] = [];
    const written: string[] = [];
    const retagged: SessionTags[] = [];
    const waiting: [Run, () => void][] = [];
    const belief = writable<Belief>({ ...EMPTY, sessions: { [ROOM]: Seq.make(3) } });
    const command = (frame: Command): boolean => {
      sent.push(frame);
      return true;
    };
    const go = (view: View): void => {
      went.push(view);
    };
    const branches = keepBranches({ belief, send: command, go });
    return {
      belief,
      sent,
      went,
      written,
      retagged,
      waiting,
      hands: {
        command,
        go,
        here: ROOM,
        live: live ? { run: GOING, at: Seq.make(9) } : null,
        newest: () => null,
        buildings: [],
        models: [],
        effort: null,
        setEffort: () => undefined,
        policy: { mode: "work", write: "create", admit: "tested", landing: "experiment" },
        setPolicy: () => undefined,
        goal: "",
        write: (line) => written.push(line),
        tagged,
        retag: (next) => {
          retagged.push(next);
          return true;
        },
        whenFrozen: (run, then) => waiting.push([run, then]),
        openSession: (room, carry) =>
          branches.open(room, { kind: "fresh", carry }, () => undefined),
        opening: () => get(branches.held).kind === "opening",
      },
    };
  }

  function run(hands: SlashHands, line: string): void {
    const call = parse(line);
    const verb = call === null ? undefined : find(call.verb);
    expect(verb, line).toBeDefined();
    if (call !== null) verb?.run(hands, call);
  }

  const kinds = (sent: readonly Command[]): string[] => sent.flatMap((frame) => Object.keys(frame));

  test("/compact stops the run going first and opens the session only once it froze", () => {
    const at = held(true);
    run(at.hands, "/compact");
    expect(kinds(at.sent)).toEqual(["cancel"]);
    expect(at.waiting.map(([run]) => run)).toEqual([GOING]);
    at.waiting[0]?.[1]();
    expect(kinds(at.sent)).toEqual(["cancel", "open_session"]);
    const opened = at.sent[1];
    expect(
      opened !== undefined && "open_session" in opened ? opened.open_session.carry : null,
    ).toBe("handoff");
  });
});
