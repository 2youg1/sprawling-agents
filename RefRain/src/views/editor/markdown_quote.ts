// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { insertNewlineAndIndent, isolateHistory } from "@codemirror/commands";
import { insertNewlineContinueMarkup } from "@codemirror/lang-markdown";
import { syntaxTree } from "@codemirror/language";
import {
  EditorSelection,
  type ChangeSpec,
  type EditorState,
  type Range,
  type SelectionRange,
  type StateCommand,
  type Transaction,
} from "@codemirror/state";
import { Decoration, type EditorView } from "@codemirror/view";

const QUOTE = /^( {0,3})>[ \t]?/u;
const EMPTY_QUOTE = /^[ \t]*>[ \t>]*$/u;
const QUOTE_CONTAINERS = new Set(["Document", "BulletList", "OrderedList", "ListItem"]);
const quoteDepths = new Map<number, Decoration>();

export function quoteLines(
  state: EditorState,
  viewport: { readonly from: number; readonly to: number },
): Range<Decoration>[] {
  const depths = new Map<number, number>();
  let depth = 0;
  syntaxTree(state).iterate({
    ...viewport,
    enter(node) {
      if (node.name !== "Blockquote") return QUOTE_CONTAINERS.has(node.name);
      depth += 1;
      const first = state.doc.lineAt(Math.max(node.from, viewport.from)).number;
      const last = state.doc.lineAt(Math.min(Math.max(node.from, node.to - 1), viewport.to)).number;
      for (let number = first; number <= last; number += 1)
        depths.set(state.doc.line(number).from, depth);
    },
    leave(node) {
      if (node.name === "Blockquote") depth -= 1;
    },
  });
  return Array.from(depths, ([from, count]) => {
    const mark =
      quoteDepths.get(count) ??
      Decoration.line({
        class: "cm-markdown-quote",
        attributes: { style: `--markdown-quote-depth: ${String(count)}` },
      });
    quoteDepths.set(count, mark);
    return mark.range(from);
  });
}

function withinQuote(state: EditorState, at: number): boolean {
  for (
    let node = syntaxTree(state).resolveInner(at, -1);
    node.parent !== null;
    node = node.parent
  ) {
    if (node.name === "FencedCode" || node.name === "CodeBlock") return false;
    if (node.name === "Blockquote") return true;
  }
  return false;
}

function normalBreak(state: EditorState, range: SelectionRange) {
  let result: Transaction | undefined;
  const single = {
    state: state.update({ selection: EditorSelection.create([range]) }).state,
    dispatch: (transaction: Transaction) => {
      result = transaction;
    },
  };
  if (!insertNewlineContinueMarkup(single)) insertNewlineAndIndent(single);
  return result === undefined
    ? { range }
    : { changes: result.changes, range: result.state.selection.main };
}

export const leaveQuote: StateCommand = ({ state, dispatch }) => {
  if (state.readOnly) return false;
  const stops = new Set(
    state.selection.ranges.filter(
      (range) =>
        (!range.empty ||
          /\S/u.test(state.sliceDoc(state.doc.lineAt(range.from).from, range.from))) &&
        withinQuote(state, range.from),
    ),
  );
  if (stops.size === 0) return false;
  const edit = state.changeByRange((range) => {
    if (!stops.has(range)) return normalBreak(state, range);
    const line = state.doc.lineAt(range.from);
    if (range.to <= line.to && EMPTY_QUOTE.test(line.text)) {
      const separator = line.number > 1 && withinQuote(state, line.from - 1) ? "\n" : "";
      return {
        changes: { from: line.from, to: line.to, insert: separator },
        range: EditorSelection.cursor(line.from + separator.length),
      };
    }
    return {
      changes: { from: range.from, to: range.to, insert: "\n\n" },
      range: EditorSelection.cursor(range.from + 2),
    };
  });
  dispatch(state.update({ ...edit, scrollIntoView: true, userEvent: "input" }));
  return true;
};

export function quoteMarkdown(view: EditorView): boolean {
  const { state } = view;
  const quoted = state.changeByRange((range) => {
    const first = state.doc.lineAt(range.from).number;
    const last = state.doc.lineAt(Math.max(range.from, range.to - 1)).number;
    const lines = [];
    for (let number = first; number <= last; number += 1) lines.push(state.doc.line(number));
    const remove =
      lines.some((line) => QUOTE.test(line.text)) &&
      lines.every((line) => QUOTE.test(line.text) || line.text.trim() === "");
    const edits: ChangeSpec[] = [];
    for (const line of lines) {
      const marker = QUOTE.exec(line.text);
      if (remove && marker !== null) {
        const keep = marker[1]?.length ?? 0;
        edits.push({ from: line.from + keep, to: line.from + marker[0].length });
      } else if (!remove && marker === null) {
        edits.push({ from: line.from, insert: "> " });
      }
    }
    const changes = state.changes(edits);
    return {
      changes,
      range: range.empty
        ? EditorSelection.cursor(changes.mapPos(range.head, 1))
        : range.map(changes),
    };
  });
  if (quoted.changes.empty) return false;
  view.dispatch({
    ...quoted,
    scrollIntoView: true,
    annotations: isolateHistory.of("full"),
    userEvent: "input.format.quote",
  });
  return true;
}
