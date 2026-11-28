// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { For } from "solid-js";

import { say, type Key, type Lang } from "../../core/lang";
import { storeValue } from "../../core/solid_store";
import {
  CARET_SHAPES,
  INDENTATIONS,
  MEASURES,
  writingPreferences,
  type CaretMotion,
  type CaretShape,
  type WritingIndentation,
  type WritingMeasure,
} from "../../core/writing";
import Segmented from "../parts/segmented.solid";
import "../editor/editor_caret.css";

const MEASURE: Record<WritingMeasure, Key> = {
  gold: "writing_gold",
  silver: "writing_silver",
  wide: "writing_wide",
};

const INDENTATION: Record<WritingIndentation, Key> = {
  off: "writing_indent_off",
  display: "writing_indent_display",
  source: "writing_indent_source",
};

const SHAPE: Record<CaretShape, Key> = {
  block: "writing_caret_block",
  bar: "writing_caret_bar",
  underline: "writing_caret_underline",
  outline: "writing_caret_outline",
};

const MOTION: readonly { readonly id: CaretMotion; readonly label: Key }[] = [
  { id: "blink", label: "writing_caret_blink" },
  { id: "smooth", label: "writing_caret_smooth" },
  { id: "trail", label: "writing_caret_trail" },
];

export default function WritingView(props: { readonly lang: Lang }) {
  const prefs = writingPreferences();
  const held = storeValue(prefs.held);
  const word = (key: Key) => say(props.lang, key);
  return (
    <div class="flex flex-col gap-base rounded-card bg-raised px-base py-snug">
      <label class="flex flex-wrap items-center justify-between gap-snug">
        <span>{word("writing_measure")}</span>
        <select
          data-control=""
          class="rounded-control border border-edge bg-page px-snug py-tight"
          value={held().measure}
          onChange={(event) => {
            const value = MEASURES.find((each) => each === event.currentTarget.value);
            if (value !== undefined) prefs.measure(value);
          }}
        >
          <For each={MEASURES}>{(each) => <option value={each}>{word(MEASURE[each])}</option>}</For>
        </select>
      </label>
      <label class="flex flex-wrap items-center justify-between gap-snug">
        <span>{word("writing_indent")}</span>
        <select
          data-control=""
          class="rounded-control border border-edge bg-page px-snug py-tight"
          value={held().indentation}
          onChange={(event) => {
            const value = INDENTATIONS.find((each) => each === event.currentTarget.value);
            if (value !== undefined) prefs.indentation(value);
          }}
        >
          <For each={INDENTATIONS}>
            {(each) => <option value={each}>{word(INDENTATION[each])}</option>}
          </For>
        </select>
      </label>
      <label class="flex items-center gap-snug">
        <input
          type="checkbox"
          data-control=""
          checked={held().typewriter}
          onChange={(event) => prefs.typewriter(event.currentTarget.checked)}
        />
        {word("refrain_typewriter")}
      </label>
      <div class="flex flex-wrap items-center justify-between gap-snug">
        <span>{word("writing_caret_shape")}</span>
        <Segmented
          label={word("writing_caret_shape")}
          options={CARET_SHAPES.map((value) => ({ value, label: word(SHAPE[value]) }))}
          held={held().caretShape}
          onPick={(value) => prefs.caretShape(value)}
        />
      </div>
      <For each={MOTION}>
        {(motion) => (
          <label class="flex items-center justify-between gap-snug">
            {word(motion.label)}
            <input
              type="checkbox"
              role="switch"
              data-control=""
              checked={held().caretMotion[motion.id]}
              onChange={(event) => prefs.caretMotion(motion.id, event.currentTarget.checked)}
            />
          </label>
        )}
      </For>
      <div class="flex items-center justify-between gap-snug">
        <span>{word("writing_caret_preview")}</span>
        <span
          aria-hidden="true"
          class="writing-caret-preview"
          data-writing-caret={held().caretShape}
          data-writing-caret-blink={held().caretMotion.blink ? "" : undefined}
        >
          {word("writing_caret_sample")}
        </span>
      </div>
    </div>
  );
}
