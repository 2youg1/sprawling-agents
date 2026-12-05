// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { B3Hash, RunId, Seq, TimeMs } from "../../wire";
import type { EventRecord, LogLine } from "../../wire";
import { WIDE, entriesOf } from "./timeline";

const ONE = RunId.make("00000000-0000-0000-0000-000000000001");

function record(seq: number, run = ONE): EventRecord {
  return {
    run,
    seq: Seq.make(seq),
    kind: "run_started",
    t: TimeMs.make(seq * 1_000),
    who: "hall/mayor",
    prev: B3Hash.make("0".repeat(64)),
    v: 1,
    data: {},
  };
}

function line(seq: number, run: RunId | null = null): LogLine {
  return {
    seq: Seq.make(seq),
    level: "effect",
    module: "runtime",
    line: `at ${String(seq)}`,
    run,
    t: null,
  };
}

const keys = (entries: readonly { readonly key: string }[]): readonly string[] =>
  entries.map((each) => each.key);

describe("the record's one timeline", () => {
  test("an earlier page shows only the lines written while its records were", () => {
    const page = { records: [record(4), record(5)], head: false };
    expect(keys(entriesOf(page, [line(3), line(5), line(9)], "every", WIDE))).toEqual([
      "l5-0",
      "r5",
      "r4",
    ]);
  });
});
