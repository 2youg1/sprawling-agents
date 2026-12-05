// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { B3Hash } from "../wire";
import { positionsOf, textEdits } from "./document_pos";

const V = B3Hash.make("a".repeat(64));

describe("positionsOf", () => {
  test("folds the mark and every line break the way the editor reads them, and unfolds them in bytes", () => {
    const at = positionsOf(V, "utf8_bom", "\uFEFFa\r\nb\rc\n");
    expect({
      editor: at.editor,
      lineBreak: at.lineBreak,
      bytes: [0, 1, 2, 3, 4, 5, 6].map((each) => at.bytes(each)),
      editorAt: [3, 4, 5, 6, 7, 8, 9, 10].map((each) => at.editorAt(each)),
    }).toEqual({
      editor: "a\nb\nc\n",
      lineBreak: "\r\n",
      bytes: [3, 4, 6, 7, 8, 9, 10],
      editorAt: [0, 1, 1, 2, 3, 4, 5, 6],
    });
  });
});

describe("textEdits", () => {
  test("writes a new line as a newline in a version that has none", () => {
    const at = positionsOf(V, "utf8", "one line");
    expect(textEdits(at, [{ from: 8, to: 8, insert: "\nnext" }])).toEqual([
      { span: { start: 8, end: 8 }, text: "\nnext" },
    ]);
  });
});
