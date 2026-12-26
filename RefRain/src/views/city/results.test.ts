// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { RunBelief } from "../../core/belief";
import type { Doing } from "../../core/doing";
import { toFragment } from "../../core/route";
import { Address, RunId, Seq, TimeMs } from "../../wire";
import { resultsLookOf } from "./results";

function run(index: number, doing: Doing, more: Partial<RunBelief> = {}): RunBelief {
  return {
    run: RunId.make(`00000000-0000-4000-8000-${index.toString(16).padStart(12, "0")}`),
    addr: Address.make("docs/zh"),
    started: null,
    task: `task ${String(index)}`,
    goal: null,
    lastSeq: Seq.make(1),
    doing,
    model: null,
    pr: null,
    ask: null,
    local: false,
    saying: "",
    thinking: "",
    ...more,
  };
}

describe("the results city's rows", () => {
  test("the link names its outcome and task without quoted document context", () => {
    const done = run(
      1,
      { kind: "frozen", completion: "done" },
      {
        task: "Review this\n\n<refrain-document-context>\nprivate data\n</refrain-document-context>",
      },
    );
    const blank = run(2, { kind: "waiting" }, { task: " " });
    const rows = resultsLookOf([{ recency: "earlier", runs: [done, blank] }], "en", 0).bands[0]
      ?.rows;
    expect(rows?.map((row) => [row.title, row.status])).toEqual([
      ["Review this", "just finished"],
      [blank.run, "waiting for you"],
    ]);
  });

  test("a freeze is distinct from an old start, and a question reports its own age", () => {
    const paused = run(
      1,
      { kind: "frozen", completion: "cancelled" },
      {
        outcome: { at: TimeMs.make(3_000), seq: Seq.make(4), cause: "process_died", failed: false },
      },
    );
    const waiting = run(
      2,
      { kind: "waiting" },
      {
        started: TimeMs.make(0),
        outcome: { at: TimeMs.make(60_000), seq: Seq.make(5), failed: false },
      },
    );
    const old = run(3, { kind: "frozen", completion: "done" }, { started: TimeMs.make(0) });
    const rows = resultsLookOf(
      [{ recency: "minutes", runs: [paused, waiting, old] }],
      "en",
      180_000,
    ).bands[0]?.rows;
    expect(rows?.[0]?.status).toBe("interrupted");
    expect(rows?.[0]?.tail).toEqual({ kind: "stopped", text: "check the last action" });
    expect(rows?.[0]?.wire.href).toBe(toFragment({ kind: "run", run: paused.run, lens: "turns" }));
    expect(rows?.[1]?.at).toBe("asked 2 min ago");
    expect(rows?.[1]?.wire.href).toBe(
      toFragment({ kind: "talk", address: Address.make("docs/zh") }),
    );
    expect(rows?.[2]?.at).toStartWith("started ");
  });

  test("each row ends in what its outcome has to say, and links to its run", () => {
    const done = run(
      1,
      { kind: "frozen", completion: "done" },
      { pr: "fix/totals", started: TimeMs.make(0) },
    );
    const asks = run(2, { kind: "waiting" }, { ask: "write to docs/zh" });
    const silent = run(3, { kind: "waiting" });
    const failed = run(4, { kind: "frozen", completion: "limit" });
    const look = resultsLookOf(
      [{ recency: "minutes", runs: [done, asks, silent, failed] }],
      "en",
      0,
    );
    expect(look.none).toBeNull();
    expect(look.bands[0]?.count).toBe(4);
    expect(look.bands[0]?.rows.map((row) => row.tail)).toEqual([
      { kind: "produced", run: done.run, pr: "PR fix/totals" },
      { kind: "asks", text: "asks to write to docs/zh" },
      { kind: "none" },
      { kind: "stopped", text: "limit" },
    ]);
    expect(look.bands[0]?.rows[0]?.wire.href).toBe(toFragment({ kind: "run", run: done.run }));
  });
});
