// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { quietPairing } from "./walk_pairing";

const encoder = new TextEncoder();
const esc = String.fromCharCode(27);
const query = esc + "[>15u" + esc + "[?u";
const down = esc + "[?15u" + esc + "[103;5u";
const up = esc + "[103;5:3u";
const code = "a".repeat(32);
const other = "b".repeat(32);
const hint = "Hold Ctrl+G for code · click to copy";

function frame(row: string) {
  return (
    esc +
    "[?2026h" +
    esc +
    "[19;38H" +
    "http://127.0.0.1/" +
    other +
    esc +
    "[20;44H" +
    "Enter WebUI · Esc CLI" +
    esc +
    "[21;45H" +
    esc +
    "[1m" +
    row +
    esc +
    "[0m" +
    esc +
    "[22;40H" +
    "key  " +
    other +
    esc +
    "[?2026l"
  );
}

function terminal() {
  const read = quietPairing();
  const keys: string[] = [];
  const received: string[] = [];
  function one(bytes: Uint8Array) {
    const answer = read(bytes, (key) => {
      keys.push(key);
    });
    if (answer !== undefined) received.push(answer);
  }
  function send(text: string) {
    one(encoder.encode(text));
  }
  return { keys, received, one, send };
}

describe("the walk uses the quiet terminal's display gesture", () => {
  test("a split UTF-8 frame and split keyboard query still hold and release once", () => {
    const t = terminal();
    for (const byte of encoder.encode(
      query + frame(hint) + frame(hint) + frame(code) + frame(code),
    ))
      t.one(Uint8Array.of(byte));
    expect(t.keys).toEqual([down, up]);
    expect(t.received).toEqual([code]);
  });

  test("wait for both the hint and the keyboard query before asking", () => {
    const t = terminal();
    t.send(frame(code));
    t.send(frame("Hold Ctrl+G for pairing code"));
    expect(t.keys).toEqual([]);
    expect(t.received).toEqual([]);
    t.send(query);
    expect(t.keys).toEqual([down]);
    t.send(frame("Widen for pairing code"));
    expect(t.received).toEqual([]);
    t.send(frame(code));
    expect(t.received).toEqual([code]);
    expect(t.keys).toEqual([down, up]);
  });

  test("the start of a redraw does not hide the most recent complete frame", () => {
    const t = terminal();
    const redraw = frame(hint).slice(0, 15);
    t.send(query + frame(hint) + redraw);
    expect(t.keys).toEqual([down]);
    t.send(frame(hint).slice(15) + frame(code) + redraw);
    expect(t.received).toEqual([code]);
    expect(t.keys).toEqual([down, up]);
  });

  test("ignore the host key, a malformed display row and incomplete output", () => {
    const t = terminal();
    t.send(query + frame(hint));
    for (const value of [code + "b", "key  " + other, code.slice(1), other + " text", hint])
      t.send(frame(value));
    t.send(frame(code).slice(0, -1));
    expect(t.keys).toEqual([down]);
    expect(t.received).toEqual([]);
    t.send("l");
    expect(t.received).toEqual([code]);
    expect(t.keys).toEqual([down, up]);
  });
});
