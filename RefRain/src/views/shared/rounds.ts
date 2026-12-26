// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo } from "solid-js";
import { readAnswer } from "../../core/answered";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import type { Answer, RunId } from "../../wire";

const question = (run: RunId) => ({ rounds: { run } });

export function readRounds(run: RunId, answer: Answer | undefined) {
  const read = readAnswer(answer, (held) =>
    "rounds" in held && held.rounds.run === run ? held.rounds : undefined,
  );
  return {
    rounds: read.kind === "held" ? read.value : undefined,
    blocked:
      read.kind === "unavailable"
        ? { asked: question(run), query: read.query, reason: read.reason }
        : undefined,
  };
}

export function useRounds(run: () => RunId | null | undefined) {
  const asking = ui().conn.asking;
  const selected = createMemo(run);
  const asked = storeValue(() => {
    const id = selected();
    return id == null ? undefined : asking.ask(question(id));
  });
  const read = createMemo(() => {
    const id = selected();
    return id == null ? undefined : readRounds(id, asked());
  });
  return { rounds: () => read()?.rounds, blocked: () => read()?.blocked };
}
