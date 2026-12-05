// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { EditorSelection, EditorState, type SelectionRange, Transaction } from "@codemirror/state";

import { markdownEditing } from "./markdown_editing";
import { leaveQuote } from "./markdown_quote";
import { planUndo, undoPoolExtension, undoRows } from "./undo_pool";
import { paragraphIndents } from "./writing_indent";

const FULL = "\u3000";
const prose = "这是一段中文正文。";
const structure = [
  "# 标题",
  "",
  "- 列表",
  "  - 子项",
  "",
  "| 名称 | 值 |",
  "| --- | --- |",
  "| 项目 | 1 |",
  "",
  "```mermaid",
  "flowchart TD",
  "  A --> B",
  "```",
  "",
  "> 引用",
  "> 第二行",
  "",
  "下面是标题",
  "==========",
  "",
  FULL,
  "",
].join("\n");
const markdown = () => markdownEditing({ diagramLabel: "" });

describe("leaving a quotation", () => {
  function enter(text: string, ...positions: (number | SelectionRange)[]) {
    const state = EditorState.create({
      doc: text,
      selection: EditorSelection.create(
        positions.map((at) => (typeof at === "number" ? EditorSelection.cursor(at) : at)),
      ),
      extensions: [markdown(), EditorState.allowMultipleSelections.of(true)],
    });
    let next = state;
    const handled = leaveQuote({
      state,
      dispatch: (tx) => {
        next = tx.state;
      },
    });
    return { handled, text: next.doc.toString(), head: next.selection.main.head };
  }

  test("removes an empty marker and leaves a separator after quoted prose", () => {
    expect(enter("> ", 2)).toEqual({ handled: true, text: "", head: 0 });
    expect(enter("> 引用\n> ", 7)).toEqual({ handled: true, text: "> 引用\n\n", head: 6 });
  });
});

describe("writing indentation", () => {
  test("only fills nonempty top-level prose and preserves all structural bytes", () => {
    const original = structure + "\n" + prose + "\n\n" + FULL + "已有一个全角空格。\n";
    const state = EditorState.create({ doc: original, extensions: markdown() });
    const settled = state.update({ changes: paragraphIndents(state) }).state;
    expect(settled.doc.toString()).toBe(
      structure + "\n" + FULL.repeat(2) + prose + "\n\n" + FULL.repeat(2) + "已有一个全角空格。\n",
    );
    expect(paragraphIndents(settled)).toEqual([]);
  });
});

describe("selective undo", () => {
  test("requires an overlapping later edit and leaves no plan after an external revision", () => {
    const base = EditorState.create({ doc: "交付。", extensions: undoPoolExtension });
    const older = base.update({ changes: { from: 2, insert: "下周一" } }).state;
    const current = older.update({ changes: { from: 2, to: 5, insert: "周一上午" } }).state;
    const rows = undoRows(current);
    const earliest = rows.at(-1);
    expect(earliest).toBeDefined();
    if (earliest === undefined) return;
    expect(planUndo(current, new Set([earliest.id])).kind).toBe("conflict");
    const all = planUndo(current, new Set(rows.map((row) => row.id)));
    expect(all.kind === "ready" ? all.changes.apply(current.doc).toString() : all.kind).toBe(
      "交付。",
    );
    const received = current.update({
      changes: { from: 0, insert: "新" },
      annotations: Transaction.addToHistory.of(false),
    }).state;
    expect(undoRows(received)).toEqual([]);
    expect(planUndo(received, new Set([earliest.id])).kind).toBe("empty");
  });
});
