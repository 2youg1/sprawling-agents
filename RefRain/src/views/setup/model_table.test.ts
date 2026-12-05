// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { say } from "../../core/lang";
import type { ModelFact } from "../../core/probed";
import { Ceiling, Window } from "../../wire";
import type { FigureFrom, FiguresLine } from "../../wire";
import { chosenRows, freshTable } from "./model_rows";
import { lookOf } from "./model_table";
import type { ModelRowLook, ModelTableLook } from "./model_table";

const fact = (id: string, over: Partial<ModelFact> = {}): ModelFact => ({
  id,
  contextTokens: null,
  maxOutputTokens: null,
  inputModalities: [],
  inputPrice: null,
  outputPrice: null,
  ...over,
});

const SERVED: readonly ModelFact[] = [
  fact("vendor/writer", {
    contextTokens: 200_000,
    maxOutputTokens: 8192,
    inputPrice: "3",
    outputPrice: "15",
  }),
  fact("vendor/video-maker"),
  fact("vendor/seer", { inputModalities: ["text", "image"], contextTokens: 64_000 }),
  fact("vendor/painter", { inputModalities: ["image"] }),
];

const line = (
  id: string,
  window: readonly [number, FigureFrom] | null,
  ceiling: readonly [number, FigureFrom] | "provider_default",
): FiguresLine => ({
  id,
  input: "text",
  window: window === null ? null : { tokens: Window.make(window[0]), from: window[1] },
  ceiling:
    ceiling === "provider_default"
      ? ceiling
      : { sent: { tokens: Ceiling.make(ceiling[0]), from: ceiling[1] } },
});

const rowOf = (look: ModelTableLook, id: string): ModelRowLook | undefined =>
  look.table?.rows.find((row) => row.id === id);

describe("what a press writes and what is handed back", () => {
  test("choosing a role on another row clears the previous holder, and an unheld row can be unticked", () => {
    const state = freshTable({
      ticked: ["vendor/writer", "vendor/seer"],
      roles: { "vendor/writer": "main" },
    });
    rowOf(lookOf(state, SERVED, [], "en"), "vendor/seer")?.role.pick("main");
    expect(chosenRows(state, SERVED).map((row) => [row.id, row.tag])).toEqual([
      ["vendor/writer", null],
      ["vendor/seer", "main"],
    ]);
    const look = lookOf(state, SERVED, [], "en");
    const row = rowOf(look, "vendor/seer");
    if (row !== undefined) look.table?.tick.onPick(row, false);
    expect(chosenRows(state, SERVED).map((each) => each.id)).toEqual(["vendor/writer"]);
  });
});

describe("what an untouched box says the city will register", () => {
  test("each rung says where the figure came from, and a box waiting on the city says nothing", () => {
    const served = [fact("a"), fact("b"), fact("c")];
    const answered = [
      line("a", [131_072, "upstream"], [16_384, "upstream"]),
      line("b", [50_000, "registered"], [64_000, "preset"]),
    ];
    const look = lookOf(freshTable(), served, answered, "en");
    expect([
      rowOf(look, "a")?.window,
      rowOf(look, "a")?.ceiling,
      rowOf(look, "b")?.window,
      rowOf(look, "b")?.ceiling,
    ]).toMatchObject([
      { placeholder: "131072", source: "from the provider's list" },
      { placeholder: "16384", source: "from the provider's list" },
      { placeholder: "50000", source: "as registered before" },
      { placeholder: "64000", source: "from the city's catalogue" },
    ]);
    expect(rowOf(look, "a")?.input.placeholder).toBe(say("en", "setup_input_text"));
    expect(rowOf(look, "c")?.window).toMatchObject({ placeholder: "", source: "" });
  });
});
