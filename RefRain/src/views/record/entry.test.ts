// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { B3Hash, RunId, Seq, TimeMs } from "../../wire";
import type { EventRecord, LogLine } from "../../wire";
import { lookOf } from "./entry";
import { lookOf as narrowingOf } from "./narrowing";

const RUN = RunId.make("00000000-0000-0000-0000-000000000001");

const RECORD: EventRecord = {
  run: RUN,
  seq: Seq.make(7),
  kind: "run_started",
  t: TimeMs.make(new Date(2026, 9, 2, 0, 0, 1, 250).getTime()),
  who: "hall/mayor",
  prev: B3Hash.make("0".repeat(64)),
  v: 1,
  data: {},
};

const LINE: LogLine = {
  seq: Seq.make(7),
  t: null,
  level: "decide",
  module: "runtime",
  line: "no offload",
  run: null,
};

describe("a row of the record's timeline", () => {
  test("a record with no room says who wrote it, and a log line held without a time writes none", () => {
    const record = lookOf(
      {
        entry: { kind: "record", key: "r7", seq: RECORD.seq, t: RECORD.t, record: RECORD },
        day: null,
        open: false,
        onToggle: () => undefined,
      },
      "en",
    );
    const line = lookOf(
      {
        entry: { kind: "log", key: "l7", seq: LINE.seq, t: null, line: LINE },
        day: null,
        open: false,
        onToggle: () => undefined,
      },
      "en",
    );
    expect(record.row).toMatchObject({
      kind: "record",
      when: { text: "00:00:01.250", at: new Date(RECORD.t).toISOString() },
      seq: "#7",
      where: "by hall/mayor",
    });
    expect(line.row).toEqual({
      kind: "log",
      when: undefined,
      seq: "#7",
      level: "decide",
      line: "no offload",
      module: "runtime",
    });
  });
});

describe("a narrowing choice", () => {
  test("offers every one first, holds the empty value for it, and hands a pick on as null", () => {
    const picked: (string | null)[] = [];
    const look = narrowingOf(
      {
        label: "runs",
        options: [{ value: "a", label: "a" }],
        current: null,
        onPick: (value) => picked.push(value),
      },
      "en",
    );
    expect([look.options, look.wire.value]).toEqual([
      [
        { value: "", label: "all" },
        { value: "a", label: "a" },
      ],
      "",
    ]);
    look.wire.onchange({ currentTarget: { value: "a" } });
    look.wire.onchange({ currentTarget: { value: "" } });
    expect(picked).toEqual(["a", null]);
  });
});
