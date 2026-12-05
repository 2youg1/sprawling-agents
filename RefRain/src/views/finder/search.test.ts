// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address } from "../../wire";
import type { FindAnswer } from "../../wire";
import type { SearchHands, SearchState } from "./search";
import { searchLookOf } from "./search";

const LAB = Address.make("lab");

function state(found: FindAnswer | undefined, cursor = 0): SearchState {
  return { under: LAB, titleId: "t", uid: "f", text: "ma", cursor, found, lang: "en" };
}

function record(): {
  readonly typed: string[];
  readonly pointed: number[];
  readonly opened: string[];
  readonly hands: SearchHands;
} {
  const typed: string[] = [];
  const pointed: number[] = [];
  const opened: string[] = [];
  return {
    typed,
    pointed,
    opened,
    hands: {
      type: (text) => typed.push(text),
      point: (at) => pointed.push(at),
      open: (path) => opened.push(path),
    },
  };
}

const FOUND: FindAnswer = {
  under: LAB,
  text: "ma",
  paths: ["src/main.rs", "Makefile"].map((path) => Address.make(path)),
  walked: "whole",
};

describe("the file finder", () => {
  test("a key pressed while an input method composes is the input method's: the confirming Enter opens no path", () => {
    const seen = record();
    const box = searchLookOf(state(FOUND, 1), seen.hands).box;
    const prevented: string[] = [];
    for (const key of ["Enter", "ArrowUp"])
      box.onkeydown({
        key,
        isComposing: true,
        preventDefault: () => {
          prevented.push(key);
        },
      });
    expect([seen.pointed, seen.opened, prevented]).toEqual([[], [], []]);
  });
});
