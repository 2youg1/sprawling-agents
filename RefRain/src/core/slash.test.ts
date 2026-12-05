// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address } from "../wire";
import type { Command, Origin, RunId, Seq } from "../wire";
import type { View } from "./route";
import { find, parse } from "./slash";
import type { Slash, SlashCall, SlashHands } from "./slash_hands";
import { openSession } from "./commands";
import { completed } from "./completion";

describe("slash", () => {
  test("tab completes to the one match, or to the prefix every match shares", () => {
    expect(completed("/dis")).toBe("/dispatch ");
    expect(completed("/st")).toBe("/st");
    expect(completed("/m")).toBe("/m");
    expect(completed("/mc")).toBe("/mcp ");
    expect(completed("/zzz")).toBe("/zzz");
    expect(completed("read the city")).toBe("read the city");
  });
});

describe("new and fork", () => {
  function called(line: string): SlashCall {
    const held = parse(line);
    expect(held, `${line} is a command line`).not.toBeNull();
    return held ?? { verb: "", words: [], rest: "" };
  }

  function verb(spelling: string): Slash {
    const known = find(spelling);
    expect(known, `${spelling} is a verb the table holds`).toBeDefined();
    return (
      known ?? {
        spelling,
        grammar: "",
        about: "slash_help",
        section: "actions",
        run: () => undefined,
      }
    );
  }

  function hands(
    here: Address | null,
    newest: (room: string) => { run: RunId; at: Seq } | null,
    live: { run: RunId; at: Seq } | null = null,
  ): { filled: SlashHands; sent: Command[]; written: string[]; went: View[] } {
    const sent: Command[] = [];
    const written: string[] = [];
    const went: View[] = [];
    const command = (frame: Command): boolean => {
      sent.push(frame);
      return true;
    };
    return {
      sent,
      written,
      went,
      filled: {
        command,
        go: (view) => went.push(view),
        here,
        live,
        newest,
        buildings: [],
        models: [],
        effort: null,
        setEffort: () => undefined,
        policy: { mode: "work", write: "full", admit: "standing", landing: "ordinary" },
        setPolicy: () => undefined,
        goal: "a goal",
        write: (line) => written.push(line),
        tagged: null,
        retag: () => false,
        whenFrozen: () => undefined,
        openSession: (room, carry) => command(openSession(room, carry, null)),
        opening: () => false,
      },
    };
  }

  function opened(
    sent: readonly Command[],
  ): { addr: Address; carry: string; from: Origin | null } | null {
    for (const frame of sent) {
      if ("open_session" in frame) {
        return {
          addr: frame.open_session.addr,
          carry: frame.open_session.carry,
          from: frame.open_session.from ?? null,
        };
      }
    }
    return null;
  }

  test("/new opens a session here and carries nothing by default", () => {
    const room = Address.make("hall/mayor");
    const held = hands(room, () => null);
    verb("/new").run(held.filled, called("/new"));
    expect(opened(held.sent)).toEqual({ addr: room, carry: "nothing", from: null });
    expect(held.written).toEqual([""]);
  });
});
