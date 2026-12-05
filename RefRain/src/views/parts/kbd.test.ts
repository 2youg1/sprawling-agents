// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { sheetOf, type Seat } from "./kbd";

const WORDS = {
  title: "Keyboard",
  dismiss: "Close",
  where: "Rebind a chord in Settings.",
  rows: [{ key: "help", label: "Show the chords", marks: ["Ctrl", "?"] }],
};

function sheet(seat: Seat, heard: string[]) {
  return sheetOf(
    { uid: "k1", seat, onClose: () => heard.push("close"), hold: () => undefined },
    WORDS,
  );
}

describe("leaving the chord sheet", () => {
  test("Escape is refused to the element and handed to the caller, as the dismiss button is", () => {
    const heard: string[] = [];
    let refused = false;
    const look = sheet("modal", heard);
    look.sheet.oncancel?.({
      preventDefault: () => {
        refused = true;
      },
    });
    look.dismiss.onPress();
    expect(refused).toBe(true);
    expect(heard).toEqual(["close", "close"]);
  });
});
