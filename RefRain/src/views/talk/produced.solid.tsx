// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, Show } from "solid-js";
import { fill, say } from "../../core/lang";
import { producedOf } from "../../core/results";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import type { RoundsAnswer } from "../../wire";
import { checkpointGap, pinnedRange, recordedFiles, type PinnedRange } from "../checkpoints";

export type ProducedProps = {
  readonly separator?: string;
} & ({ readonly rounds: RoundsAnswer | undefined } | { readonly range: PinnedRange | null });

export default function Produced(props: ProducedProps) {
  const u = ui();
  const lang = storeValue(u.lang);
  const range = createMemo(() => {
    if ("range" in props) return props.range;
    const rounds = props.rounds;
    return rounds === undefined ? undefined : pinnedRange(rounds);
  });
  const asked = storeValue(() => {
    const pair = range();
    if (pair == null || pair.base === pair.head) return undefined;
    return u.conn.asking.ask({ changes: { base: pair.base, head: pair.head } });
  });
  const report = createMemo(() => {
    const pair = range();
    if (pair === undefined) return null;
    if (pair === null)
      return say(lang(), checkpointGap("rounds" in props ? props.rounds : undefined));
    const files = recordedFiles(pair, asked());
    if (files === undefined) return null;
    if (files === null) return say(lang(), "results_diff_unavailable");
    if (files.length === 0) return say(lang(), "results_unchanged");
    const tally = producedOf(files);
    if (tally.binary === tally.files) {
      return fill(say(lang(), tally.files === 1 ? "results_binary_file" : "results_binary_files"), {
        files: String(tally.files),
      });
    }
    const label =
      tally.files === 1
        ? "results_row_file"
        : tally.binary === 0
          ? "results_row_produced"
          : "results_row_binary";
    return fill(say(lang(), label), {
      files: String(tally.files),
      added: String(tally.added),
      removed: String(tally.removed),
      binary: String(tally.binary),
    });
  });
  return (
    <Show when={report()}>
      {(line) => (
        <span class={["min-w-0 wrap-anywhere text-note text-text-quiet", props.separator]}>
          {line()}
        </span>
      )}
    </Show>
  );
}
