// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const ESC = String.fromCharCode(27);
const QUERY = ESC + "[?u";
const FRAME = ESC + "[?2026h";
const END = ESC + "[?2026l";
const PLACE = new RegExp(ESC + "\\[\\d+;\\d+H", "g");
const STYLE = new RegExp(ESC + "\\[[0-9;]*m", "g");
const DOWN = ESC + "[?15u" + ESC + "[103;5u";
const UP = ESC + "[103;5:3u";

function pairingRow(frame: string): string | undefined {
  const rows = frame.split(PLACE).map((row) => row.replace(STYLE, "").trim());
  const title = rows.indexOf("Enter WebUI · Esc CLI");
  return title < 0 ? undefined : rows[title + 1];
}

export function quietPairing() {
  const decoder = new TextDecoder();
  let screen = "";
  let asked = false;
  let held = false;
  let done = false;
  return (bytes: Uint8Array, send: (keys: string) => void): string | undefined => {
    if (done) return undefined;
    screen = (screen + decoder.decode(bytes, { stream: true })).slice(-65_536);
    asked ||= screen.includes(QUERY);
    const end = screen.lastIndexOf(END);
    if (end < 0) return undefined;
    const start = screen.lastIndexOf(FRAME, end);
    if (start < 0) return undefined;
    const row = pairingRow(screen.slice(start + FRAME.length, end));
    if (row === undefined) return undefined;
    if (!held && asked && row.startsWith("Hold Ctrl+G")) {
      screen = "";
      held = true;
      send(DOWN);
      return undefined;
    }
    if (!held || !/^[a-f0-9]{32}$/u.test(row)) return undefined;
    done = true;
    screen = "";
    send(UP);
    return row;
  };
}
