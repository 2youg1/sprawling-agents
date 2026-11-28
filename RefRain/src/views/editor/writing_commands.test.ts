// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { EditorSelection, EditorState, type SelectionRange, Transaction } from "@codemirror/state";

import { markdownEditing } from "./markdown_editing";
import { leaveQuote } from "./markdown_quote";
import { planUndo, undoPoolExtension, undoRows } from "./undo_pool";
import { paragraphIndents, typedIndent } from "./writing_indent";
import { writingOffset } from "./writing_scroll";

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

  test("leaves explicit, nested and unmarked quotation prose before ordinary typing", () => {
    for (const text of ["> 引用", "> > 引用", "> 引用\n延续"]) {
      expect(enter(text, text.length)).toEqual({
        handled: true,
        text: text + "\n\n",
        head: text.length + 2,
      });
    }
  });

  test("removes an empty marker and leaves a separator after quoted prose", () => {
    expect(enter("> ", 2)).toEqual({ handled: true, text: "", head: 0 });
    expect(enter("> 引用\n> ", 7)).toEqual({ handled: true, text: "> 引用\n\n", head: 6 });
  });

  test("removes an empty quotation marker indented inside a list item", () => {
    const text = "100. item\n\n     > ";
    expect(enter(text, text.length)).toEqual({ handled: true, text: "100. item\n\n", head: 11 });
  });

  test("replaces selected text with a separator outside the quotation", () => {
    for (const range of [EditorSelection.range(4, 5), EditorSelection.range(5, 4)]) {
      expect(enter("> 引用尾", range)).toEqual({ handled: true, text: "> 引用\n\n", head: 6 });
    }
    expect(enter("> 首段\n> 末段", EditorSelection.range(3, 8))).toEqual({
      handled: true,
      text: "> 首\n\n段",
      head: 5,
    });
  });

  test("leaves literal greater-than and code to the regular Enter command", () => {
    for (const text of ["正文 > 引用", "```\n> 字", "> ```\n> 字"]) {
      expect(enter(text, text.length)).toEqual({
        handled: false,
        text,
        head: text.length,
      });
    }
  });

  test("keeps list continuation at a second caret", () => {
    expect(enter("> 引用\n\n- 列表", 4, 10)).toEqual({
      handled: true,
      text: "> 引用\n\n\n\n- 列表\n- ",
      head: 6,
    });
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

  test("typed prose receives its prefix in the typing transaction, paste does not", () => {
    const base = EditorState.create({ extensions: [markdown(), typedIndent(() => true)] });
    const input = { changes: { from: 0, insert: "你" }, selection: { anchor: 1 } };
    const typed = base.update({ ...input, userEvent: "input.type" }).state;
    expect(typed.doc.toString()).toBe(FULL.repeat(2) + "你");
    expect(typed.selection.main.head).toBe(3);
    const pasted = base.update({ ...input, userEvent: "input.paste" }).state;
    expect(pasted.doc.toString()).toBe("你");
  });

  test("typing inside a quote and a fenced diagram keeps the literal bytes", () => {
    for (const text of ["> ", "```mermaid\n", "# ", "- ", "| "]) {
      const base = EditorState.create({
        doc: text,
        selection: { anchor: text.length },
        extensions: [markdown(), typedIndent(() => true)],
      });
      const next = base.update({
        changes: { from: text.length, insert: "甲" },
        selection: { anchor: text.length + 1 },
        userEvent: "input.type",
      });
      expect(next.state.doc.toString()).toBe(text + "甲");
    }
  });

  test("withdraws only the generated prefix when the active paragraph becomes a heading", () => {
    const base = EditorState.create({ extensions: [markdown(), typedIndent(() => true)] });
    const typed = base.update({
      changes: { from: 0, insert: "标题" },
      userEvent: "input.type",
    }).state;
    expect(typed.doc.toString()).toBe(FULL.repeat(2) + "标题");
    const title = typed.update({
      changes: { from: typed.doc.length, insert: "\n===" },
      userEvent: "input.type",
    }).state;
    expect(title.doc.toString()).toBe("标题\n===");
  });
});

describe("selective undo", () => {
  test("preserves a later independent edit and supports choosing both", () => {
    const base = EditorState.create({ doc: "甲 乙 丙", extensions: undoPoolExtension });
    const older = base.update({ changes: { from: 0, to: 1, insert: "较长" } }).state;
    const current = older.update({ changes: { from: 5, to: 6, insert: "丁" } }).state;
    const rows = undoRows(current);
    const earliest = rows.at(-1);
    expect(earliest).toBeDefined();
    if (earliest === undefined) return;
    const partial = planUndo(current, new Set([earliest.id]));
    expect(
      partial.kind === "ready" ? partial.changes.apply(current.doc).toString() : partial.kind,
    ).toBe("甲 乙 丁");
    const all = planUndo(current, new Set(rows.map((row) => row.id)));
    expect(all.kind === "ready" ? all.changes.apply(current.doc).toString() : all.kind).toBe(
      "甲 乙 丙",
    );
  });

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

  test("reversing the later edit releases an earlier edit of the restored text", () => {
    const base = EditorState.create({ doc: "交付。", extensions: undoPoolExtension });
    const first = base.update({ changes: { from: 2, insert: "下周一" } }).state;
    const second = first.update({ changes: { from: 2, to: 5, insert: "周一上午" } }).state;
    const [newer, older] = undoRows(second);
    expect(newer).toBeDefined();
    expect(older).toBeDefined();
    if (newer === undefined || older === undefined) return;
    const reverseNewer = planUndo(second, new Set([newer.id]));
    expect(reverseNewer.kind).toBe("ready");
    if (reverseNewer.kind !== "ready") return;
    const restored = second.update({
      changes: reverseNewer.changes,
      userEvent: "input.revert",
    }).state;
    expect(restored.doc.toString()).toBe("交付下周一。");
    const reverseOlder = planUndo(restored, new Set([older.id]));
    expect(
      reverseOlder.kind === "ready"
        ? reverseOlder.changes.apply(restored.doc).toString()
        : reverseOlder.kind,
    ).toBe("交付。");
  });
});

test("typewriter measures from the scrolling viewport and moves only to the nearest boundary", () => {
  expect([50, 100, 150, 300, 350, 390].map((caret) => writingOffset(50, 400, caret))).toEqual([
    -100, -50, 0, 0, 0, 40,
  ]);
});
