// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { readAnswer, type Answered } from "../../core/answered";
import { QUERIES, type Asking } from "../../core/asking";
import { putGuide } from "../../core/commands";
import { get, readable, writable, type Readable } from "../../core/store";
import type { Ui } from "../../ui";
import type { GuideProgress } from "../../wire";

type Source = Pick<Asking, "ask" | "refresh">;
type Edit = (before: GuideProgress) => GuideProgress;
type Saved = Answered<GuideProgress> & { readonly value: GuideProgress };

interface Guide {
  readonly read: Readable<Saved>;
  readonly write: (edit: Edit) => GuideProgress;
}

const byCity = new WeakMap<Source, Guide>();
const initial: Saved = { kind: "asking", value: {} };

export function guideProgress(asking: Source, send: Ui["send"]): Guide {
  const existing = byCity.get(asking);
  if (existing !== undefined) return existing;
  const shown = writable<Saved>(initial);
  const early: Edit[] = [];
  let visible = false;
  let readback: "idle" | "waiting" | "superseded" = "idle";
  let stop: (() => void) | undefined;

  function release(): void {
    if (visible || early.length !== 0 || readback !== "idle") return;
    stop?.();
    stop = undefined;
  }

  function save(progress: GuideProgress): void {
    if (send(putGuide(progress))) readback = readback === "idle" ? "waiting" : "superseded";
    asking.refresh(QUERIES.guide);
  }

  const read = readable<Saved>(initial, (set) => {
    visible = true;
    stop ??= asking.ask(QUERIES.guide).subscribe((answer) => {
      const loaded = readAnswer(answer, (held) => ("guide" in held ? held.guide : undefined));
      if (loaded.kind === "asking") {
        shown.set(initial);
        return;
      }
      if (loaded.kind === "held" && readback === "superseded") {
        readback = "waiting";
        asking.refresh(QUERIES.guide);
        return;
      }
      readback = "idle";
      const edits = early.splice(0);
      if (loaded.kind === "unavailable") shown.set({ ...loaded, value: {} });
      else {
        const value = edits.reduce((held, edit) => edit(held), loaded.value);
        shown.set({ kind: "held", value });
        if (edits.length !== 0) save(value);
      }
      release();
    });
    const close = shown.subscribe(set);
    return () => {
      close();
      visible = false;
      release();
    };
  });

  function write(edit: Edit): GuideProgress {
    const last = get(shown);
    const next = edit(last.value);
    if (last.kind === "asking") early.push(edit);
    shown.set({ ...last, value: next });
    if (last.kind === "held") save(next);
    return next;
  }

  const guide = { read, write };
  byCity.set(asking, guide);
  return guide;
}
