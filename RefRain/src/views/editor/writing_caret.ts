// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Compartment, type Extension } from "@codemirror/state";
import { type EditorView, layer, RectangleMarker } from "@codemirror/view";
import { writingPreferences } from "../../core/writing";
import "./editor_caret.css";

const ECHO = "writing-caret-echo";
const trailCompartment = new Compartment();
const noTrail: Extension = [];
export const writingCaret = trailCompartment.of(noTrail);

export function bindWritingCaret(view: EditorView): () => void {
  return writingPreferences().held.subscribe(({ caretShape, caretMotion }) => {
    const { dom, state } = view;
    dom.dataset.writingCaret = caretShape;
    dom.toggleAttribute("data-writing-caret-blink", caretMotion.blink);
    dom.toggleAttribute("data-writing-caret-smooth", caretMotion.smooth);
    if ((trailCompartment.get(state) !== noTrail) !== caretMotion.trail)
      view.dispatch({
        effects: trailCompartment.reconfigure(caretMotion.trail ? caretTrail() : noTrail),
      });
  });
}

class CaretEcho extends RectangleMarker {
  override update(): boolean {
    return false;
  }
}

function caretTrail(): Extension {
  let previous: { readonly head: number; readonly mark: RectangleMarker } | undefined;
  let echo: CaretEcho | undefined;
  return layer({
    above: true,
    class: "cm-writing-caret-layer",
    update: (update) => update.selectionSet || update.docChanged || update.focusChanged,
    markers(view) {
      const { selection, readOnly } = view.state;
      const range = selection.main;
      const mark =
        view.hasFocus &&
        !readOnly &&
        !view.compositionStarted &&
        selection.ranges.length === 1 &&
        range.empty
          ? RectangleMarker.forRange(view, ECHO, range)[0]
          : undefined;
      if (mark === undefined) {
        previous = undefined;
        echo = undefined;
        return [];
      }
      if (previous !== undefined && range.head !== previous.head && !mark.eq(previous.mark)) {
        const old = previous.mark;
        echo = new CaretEcho(ECHO, old.left, old.top, null, old.height);
      }
      previous = { head: range.head, mark };
      return echo === undefined ? [] : [echo];
    },
  });
}
