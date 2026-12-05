// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Answered } from "./answered";
import { UNLAID, answered, question } from "./replying";
import type { Block, Laid } from "../wire";

function bytes(text: string): number {
  return new TextEncoder().encode(text).length;
}

function laid(prefix: string, blocks: readonly Block[]): Answered<Laid> {
  return { kind: "held", value: { span: { start: 0, end: bytes(prefix) }, blocks } };
}

describe("a reply still being said", () => {
  test("does not ask again about lines the city read and left open", () => {
    const open = answered(UNLAID, "- a\n", laid("", []), "streaming");
    expect(open).toEqual({ blocks: [], reached: 0, judged: "- a\n", refused: false });
    expect([
      question("- a\n- b", open, "streaming"),
      question("- a\n- b\n", open, "streaming"),
    ]).toEqual([null, "- a\n- b\n"]);
  });
});

describe("either state", () => {
  test("a refused stretch stays raw and is never asked again", () => {
    const refused = answered(
      UNLAID,
      "a\u0000b\n\n",
      { kind: "unavailable", query: "Reply", reason: null },
      "streaming",
    );
    expect({
      refused,
      streaming: question("a\u0000b\n\nmore\n\n", refused, "streaming"),
      settled: question("a\u0000b\n\nmore", refused, "settled"),
    }).toEqual({ refused: { ...UNLAID, refused: true }, streaming: null, settled: null });
  });
});
