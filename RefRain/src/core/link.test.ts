// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { advance, connect, isStopped, newLink, type Link, type LinkEvent } from "./link";
import { B3Hash, WIRE_HASH, WIRE_V, type AxError } from "../wire";

function live(): Link {
  const [opening] = connect(newLink("en"));
  const [handshaking] = advance(opening, { kind: "opened", credential: null });
  const [settled] = advance(handshaking, {
    kind: "received",
    frame: {
      welcome: {
        wire_v: WIRE_V,
        schema: B3Hash.make(WIRE_HASH),
        resume_from: null,
        city: null,
      },
    },
  });
  return settled;
}

function refusalOf(code: AxError["code"]): AxError {
  return {
    code,
    action: "run a command",
    subject: "the city said no",
    recovery: "ask for something this building may do",
    nearby: [],
    retry: "no",
  };
}

describe("a frame this build cannot read", () => {
  test("the person's retry is what starts it again", () => {
    const [stopped] = advance(live(), { kind: "undecodable" });
    const [again, action] = advance(stopped, { kind: "retry" });
    expect(again.state).toEqual({ kind: "opening" });
    expect(action).toEqual({ kind: "open" });
  });
});

describe("the backoff ladder", () => {
  test("returns to its first rung once a frame arrives", () => {
    const [dropped] = advance(live(), { kind: "closed" });
    const [opening] = advance(dropped, { kind: "wait_elapsed" });
    const [handshaking] = advance(opening, { kind: "opened", credential: null });
    const [greeted] = advance(handshaking, {
      kind: "received",
      frame: {
        welcome: {
          wire_v: WIRE_V,
          schema: B3Hash.make(WIRE_HASH),
          resume_from: null,
          city: null,
        },
      },
    });
    const heard: LinkEvent = {
      kind: "received",
      frame: { refusal: refusalOf("E_GATE_DENIED") },
    };
    const [flowing] = advance(greeted, heard);
    expect(advance(flowing, { kind: "closed" })[1]).toEqual({
      kind: "wait",
      ms: 250,
    });
  });
});

describe("a city the person closed", () => {
  const EVENTS: readonly LinkEvent[] = [
    { kind: "opened", credential: null },
    { kind: "closed" },
    { kind: "wait_elapsed" },
    { kind: "undecodable" },
    { kind: "closing", mode: "drain" },
  ];

  for (const mode of ["drain", "interrupt"] as const) {
    test(`stays closed after a ${mode} close, whatever arrives, until the person retries`, () => {
      const [asked, quiet] = advance(live(), { kind: "closing", mode });
      expect(quiet).toEqual({ kind: "nothing" });
      const [ended, action] = advance(asked, { kind: "closed" });
      expect({ state: ended.state, action }).toEqual({
        state: { kind: "closed" },
        action: { kind: "nothing" },
      });
      for (const event of EVENTS) {
        const [after, done] = advance(ended, event);
        expect({ state: after.state, done, stopped: isStopped(after) }).toEqual({
          state: { kind: "closed" },
          done: { kind: "nothing" },
          stopped: true,
        });
      }
      const [again, opens] = advance(ended, { kind: "retry" });
      expect({ state: again.state, closing: again.closing, opens }).toEqual({
        state: { kind: "opening" },
        closing: null,
        opens: { kind: "open" },
      });
    });
  }
});
