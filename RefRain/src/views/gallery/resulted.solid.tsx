// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createUniqueId } from "solid-js";
import type {
  Answer,
  ApprovalItem,
  EventKind,
  EventRecord,
  Query,
  RunProof,
  RunSummary,
} from "../../wire";
import { Address, ApprovalId, B3Hash, GitOid, Locator, RunId, Seq, TimeMs } from "../../wire";
const ROOMS = [
  "release/ledger",
  "memory/gate",
  "memory/tidy",
  "docs/tidy",
  "runtime/fix",
  "shop/gate",
];
function record(
  index: number,
  at: number,
  kind: EventKind,
  data: Record<string, unknown>,
): EventRecord {
  return {
    run: RunId.make(`0199c0de-0000-4000-8000-${index.toString(16).padStart(12, "0")}`),
    seq: Seq.make(index * 10 + (kind === "run_started" ? 1 : kind === "pr_opened" ? 8 : 9)),
    kind,
    t: TimeMs.make(at),
    who: "city",
    addr: Address.make(ROOMS[index % ROOMS.length] ?? "hall/mayor"),
    prev: B3Hash.make("0".repeat(64)),
    v: 1,
    data,
  };
}
const ENDINGS: readonly (readonly [number, EventKind, Record<string, unknown>] | null)[] = [
  [1, "approval_requested", { action_desc: "run cargo publish --dry-run outside the sandbox" }],
  [52, "approval_requested", { action_desc: "send a request to api.github.com" }],
  [3, "run_frozen", { completion: "limit" }],
  [70, "run_frozen", { completion: null }],
  ...[2, 8, 14, 33, 47, 95, 130, 180].map(
    (ago): readonly [number, EventKind, Record<string, unknown>] => [
      ago,
      "run_frozen",
      { completion: "done" },
    ],
  ),
  null,
];
const PULLED: ReadonlyMap<number, string> = new Map([
  [4, "ledger-composer"],
  [7, "glossary-dedup"],
]);
export function recordsAt(now: number): readonly EventRecord[] {
  return ENDINGS.flatMap((ending, index) => {
    const began = now - (ending?.[0] ?? 0) * 60_000;
    const opened = record(index, began, "run_started", { task: `task ${String(index)}` });
    if (ending === null) return [opened];
    const ended = record(index, began + 30_000, ending[1], ending[2]);
    const pr = PULLED.get(index);
    return pr === undefined
      ? [opened, ended]
      : [opened, record(index, began + 20_000, "pr_opened", { branch: pr }), ended];
  });
}
const OPENED: GitOid = GitOid.make("3f2a9c1e7b4d5a6f8e0c1b2d3a4f5e6d7c8b9a01");
const FINAL = GitOid.make("9".repeat(40));
const BINARY = GitOid.make("b".repeat(40));

function verified(records: readonly EventRecord[]) {
  const runs: RunSummary[] = [];
  for (const end of records) {
    if (end.kind !== "run_frozen" || end.data.completion !== "done") continue;
    const index = runs.length;
    const proof: RunProof = {
      incomplete: false,
      evidence: [{ seq: Seq.make(end.seq - 3), kind: "model_returned" }],
      check:
        index < 3
          ? {
              called: Seq.make(end.seq - 5),
              answered: Seq.make(end.seq - 4),
              target: "work",
              exit_code: index === 1 ? 1 : 0,
              changed_after: index === 2,
            }
          : null,
      range:
        index === 1
          ? null
          : {
              first: Seq.make(end.seq - 7),
              last: Seq.make(end.seq - 2),
              base: OPENED,
              head: index === 2 ? OPENED : end.run.endsWith("7") ? BINARY : FINAL,
            },
    };
    runs.push({
      run: end.run,
      who: end.who,
      last_kind: end.kind,
      last_seq: end.seq,
      completion: "done",
      frozen: true,
      outcome: { at: end.t, seq: end.seq, failed: false },
      proof,
    });
  }
  return {
    asOf: Seq.make(Math.max(...records.map((record) => record.seq)) + 1),
    city: { active: 0, buildings: [], frozen: runs.length, halted: [], pursuits: [], runs },
  };
}

export function finished(query: Query): Answer | undefined {
  if (typeof query !== "object") return undefined;
  if ("rounds" in query) {
    const run = query.rounds.run;
    const end = run.endsWith("6") ? OPENED : run.endsWith("7") ? BINARY : FINAL;
    return {
      rounds: {
        run: query.rounds.run,
        opened_at: OPENED,
        turns: [
          {
            calls: [],
            notes: [
              { checkpointed: { at: Seq.make(2), oid: OPENED } },
              ...(run.endsWith("5") ? [] : [{ checkpointed: { at: Seq.make(4), oid: end } }]),
            ],
            number: 1,
            opened: Seq.make(1),
            t: TimeMs.make(1),
            timing: "measured",
          },
        ],
      },
    };
  }
  if (!("changes" in query) || query.changes.base !== OPENED) return undefined;
  if (query.changes.head === BINARY) {
    return {
      changes: {
        base: OPENED,
        head: BINARY,
        files: [{ path: "manual.pdf", how: "added", lines: "binary" }],
      },
    };
  }
  if (query.changes.head !== FINAL) return undefined;
  return {
    changes: {
      base: OPENED,
      head: FINAL,
      files: [
        {
          path: "Sprawling/kernel/src/ledger.rs",
          how: "modified",
          lines: { counted: { added: 90, removed: 36 } },
        },
        {
          path: "Sprawling/kernel/src/ledger/tests.rs",
          how: "added",
          lines: { counted: { added: 37, removed: 0 } },
        },
      ],
    },
  };
}
import Results from "../city/results.solid";
import Mailbox from "../mailbox/mailbox";
import { ui } from "../../ui";
import { GalleryCase } from "./case";
import Stand from "./stand.solid";

export default function ResultsCases() {
  const now = ui().now();
  const records = recordsAt(now);
  const pending: ApprovalItem[] = records.flatMap((item) =>
    item.kind === "approval_requested"
      ? [
          {
            id: ApprovalId.make(`pending-${String(item.seq)}`),
            actor: item.addr ?? item.who,
            action_desc: String(item.data.action_desc),
            artifact: Locator.make(`cas:b3-${"0".repeat(64)}`),
            cluster_key: { class: "question", detail: String(item.seq) },
            created: item.t,
            tainted: false,
          },
        ]
      : [],
  );
  const stopped = [
    record(20, now - 7_200_000, "run_started", { task: "Review the guide links" }),
    record(20, now - 1_000, "run_frozen", { completion: "cancelled", cause: "process_died" }),
    record(21, now - 2_000, "run_started", { task: "Cancelled by the author" }),
    record(21, now - 1_000, "run_frozen", { completion: "cancelled" }),
    record(22, now - 2_000, "run_started", { task: "Await another room" }),
    record(22, now - 1_000, "signal_wait_started", {
      on: "docs/links",
      deadline_ms: now + 60_000,
      signal: "r-s1",
    }),
  ];
  return (
    <>
      <GalleryCase label="city · results only, waiting, failed and just finished">
        <Stand
          link={{ kind: "live", city: "sprawling" }}
          unread={[]}
          waiting={pending}
          answers={finished}
          records={records}
          snapshot={verified(records)}
          children={() => (
            <>
              <Mailbox asked={0} keyId={createUniqueId()} hint={(words) => words} />
              <Results />
            </>
          )}
        />
      </GalleryCase>
      <GalleryCase label="city · recovery after an unexpected exit">
        <Stand
          link={{ kind: "live", city: "sprawling" }}
          unread={[]}
          waiting={[]}
          answers={finished}
          records={stopped}
          children={() => <Results />}
        />
      </GalleryCase>
    </>
  );
}
