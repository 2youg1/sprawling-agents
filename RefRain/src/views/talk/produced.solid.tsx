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
import { checkpointGap, pinnedRange, recordedFiles } from "../checkpoints";

export interface ProducedProps {
  readonly rounds: RoundsAnswer | undefined;
  readonly separator?: string;
}

export default function Produced(props: ProducedProps) {
  const u = ui();
  const lang = storeValue(u.lang);
  const range = createMemo(() => {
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
    if (pair === null) return say(lang(), checkpointGap(props.rounds));
    const files = recordedFiles(pair, asked());
    if (files === undefined) return null;
    if (files === null) return say(lang(), "results_diff_unavailable");
    if (files.length === 0) return say(lang(), "results_unchanged");
    const tally = producedOf(files);
    return fill(say(lang(), tally.files === 1 ? "results_row_file" : "results_row_produced"), {
      files: String(tally.files),
      added: String(tally.added),
      removed: String(tally.removed),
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
