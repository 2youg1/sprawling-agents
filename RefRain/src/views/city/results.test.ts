// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { RunBelief } from "../../core/belief";
import type { Doing } from "../../core/doing";
import { toFragment } from "../../core/route";
import { Address, ApprovalId, Locator, RunId, Seq, TimeMs, type ApprovalItem } from "../../wire";
import { approvalCard } from "../mailbox/returning";
import { cityResults, resultsLookOf } from "./results";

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

test("the same finished status can carry very different verification evidence", () => {
  const check = {
    called: Seq.make(4),
    answered: Seq.make(5),
    target: "work",
    exit_code: 0,
    changed_after: false,
  };
  const proof = { incomplete: false, check };
  const one = (more: Partial<RunBelief>) =>
    run(
      1,
      { kind: "frozen", completion: "done" },
      {
        outcome: { seq: Seq.make(7), at: TimeMs.make(1), failed: false },
        lastSeq: Seq.make(7),
        ...more,
      },
    );
  const cases = [
    one({ proof }),
    one({ proof: { ...proof, check: { ...check, exit_code: 2 } } }),
    one({ proof: { ...proof, check: { ...check, changed_after: true } } }),
    one({ proof: { ...proof, check: { ...check, exit_code: null } } }),
    one({ proof: { incomplete: false, evidence: [{ seq: Seq.make(6), kind: "model_returned" }] } }),
    one({ proof: { incomplete: false } }),
    one({}),
  ];
  const rows = resultsLookOf([{ recency: "earlier", runs: cases }], "zh", 0).bands[0]?.rows ?? [];
  expect(rows.every((row) => row.outcome === "done")).toBe(true);
  for (const [i, label] of [
    "最近检查通过",
    "最近检查失败",
    "检查后需复核",
    "检查结果未知",
    "仅有回复",
    "没有检查记录",
    "暂无结果摘要",
  ].entries()) {
    expect(rows[i]).toHaveProperty("verification.label", label);
  }
});

test("only replies and receipts before the original finish count as references", () => {
  const runs = (["model_returned", "tool_called", "tool_result"] as const).map((kind, i) =>
    run(
      i + 1,
      { kind: "frozen", completion: "done" },
      {
        outcome: { seq: Seq.make(7), at: TimeMs.make(1), failed: false },
        lastSeq: Seq.make(10),
        proof: {
          incomplete: false,
          evidence: [{ kind, seq: Seq.make(i === 1 ? 2 : 7 + i) }],
        },
      },
    ),
  );
  const rows = resultsLookOf([{ recency: "earlier", runs }], "zh", 0).bands[0]?.rows ?? [];
  expect(rows.map((row) => row.verification?.label)).toEqual(runs.map(() => "没有检查记录"));
  expect(rows.map((row) => row.verification?.note)).toEqual(runs.map(() => "部分引用未能核对"));
});

function question(id: number, detail: string, tainted = false): ApprovalItem {
  return {
    id: ApprovalId.make(`approval-${String(id)}`),
    actor: "docs/worker",
    action_desc: "Publish a report",
    artifact: Locator.make(`cas:b3-${"1".repeat(64)}`),
    cluster_key: { class: "question", detail },
    created: TimeMs.make(100 - id),
    tainted,
  };
}

describe("the results city's approval cards", () => {
  test("an approval can outlive a run and is counted independently of its own ending", () => {
    const runs = [
      ...Array.from({ length: 8 }, (_, n) => run(n, { kind: "frozen", completion: "done" })),
      run(
        8,
        { kind: "frozen", completion: "cancelled" },
        {
          outcome: {
            cause: "process_died",
            seq: Seq.make(60),
            at: TimeMs.make(1000),
            failed: false,
          },
        },
      ),
      run(9, { kind: "frozen", completion: "cancelled" }),
      run(10, {
        kind: "awaiting_reply",
        wait: { on: Address.make("lab/room1"), until: TimeMs.make(2_000) },
      }),
    ];
    const pending = [question(1, "publish")];
    const first = cityResults(runs, pending, "all", 5);
    expect([first.listed, first.shown, first.rest, first.more]).toEqual([10, 7, 2, 3]);
    expect(first.cards[0]?.first.id).toBe(pending[0]?.id);
    expect(cityResults(runs, pending, "all", 10).shown).toBe(10);
    expect(cityResults(runs, pending, "done", 5).total).toBe(8);
    expect(cityResults(runs, pending, "interrupted", 5).total).toBe(1);
    expect(cityResults(runs, [], "waiting", 5).total).toBe(0);
  });

  test("an empty mailbox clears a stale run request and loading is separate from empty", () => {
    const runs = [run(1, { kind: "waiting" }, { ask: "stale" })];
    expect(cityResults(runs, undefined, "waiting", 5)).toMatchObject({
      loading: true,
      cards: [],
      runs: [],
    });
    expect(cityResults(runs, [], "all", 5)).toMatchObject({ loading: false, total: 0 });
    expect(cityResults(runs, [question(1, "publish")], "all", 5).listed).toBe(1);
  });

  test("follow the original request through regrouping, never its replacement", () => {
    const original = question(1, "same");
    const other = question(2, "same");
    expect(approvalCard([original, other], original.id)).toBe(other.id);
    expect(approvalCard([other], original.id)).toBeUndefined();
    expect(approvalCard([original], original.id)).toBe(original.id);
  });

  test("use the actual mailbox groups, with outside content separate and oldest first", () => {
    const items = [
      question(1, "same"),
      question(2, "same"),
      question(3, "same", true),
      ...Array.from({ length: 5 }, (_, n) => question(n + 4, String(n))),
    ];
    const shown = cityResults([], items, "waiting", 5);
    expect([shown.shown, shown.more, shown.total]).toEqual([5, 2, 7]);
    const expanded = cityResults([], items, "waiting", 10);
    expect(expanded.cards.map((card) => String(card.first.id))).toEqual([
      "approval-8",
      "approval-7",
      "approval-6",
      "approval-5",
      "approval-4",
      "approval-3",
      "approval-2",
    ]);
    expect(expanded.cards.at(-1)?.items.map((each) => String(each.id))).toEqual([
      "approval-2",
      "approval-1",
    ]);
  });
});
