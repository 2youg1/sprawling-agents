// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { afterEach, describe, expect, test } from "bun:test";
import { get } from "./store";

import { HELD_CAP, QUERIES, createAsking } from "./asking";
import type { Reported } from "./asking";
import type { Key } from "./lang";
import { AskId, B3Hash, CITY_RUN, GitOid, RunId, Seq, TimeMs } from "../wire";
import type { Answer, AskOutcome, Query } from "../wire";

interface Driven {
  readonly ask: ReturnType<typeof createAsking>;
  readonly reports: [Key, Reported][];
  readonly ids: AskId[];
  readonly pass: (ms: number) => void;
}

const real = { setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout };

afterEach(() => {
  Object.assign(globalThis, real);
});

function driven(send: (query: Query) => boolean = () => true): Driven {
  let at = 1_000;
  let scheduled = 0;
  const booked = new Map<number, { run: () => void; due: number }>();
  Object.assign(globalThis, {
    setTimeout: (run: () => void, ms: number): number => {
      const id = ++scheduled;
      booked.set(id, { run, due: at + ms });
      return id;
    },
    clearTimeout: (id: number): void => {
      booked.delete(id);
    },
  });
  const reports: [Key, Reported][] = [];
  const ids: AskId[] = [];
  const ask = createAsking(
    (query) => {
      if (!send(query)) return null;
      const askId = AskId.make(ids.length + 1);
      ids.push(askId);
      return askId;
    },
    () => at,
    (phrase, error) => reports.push([phrase, error]),
  );
  return {
    ask,
    reports,
    ids,
    pass: (ms: number) => {
      at += ms;
      for (const [id, timer] of [...booked]) {
        if (timer.due <= at && booked.delete(id)) timer.run();
      }
    },
  };
}

const answer = (value: Answer): AskOutcome => ({ answer: value });

function nth(driver: Driven, at: number): AskId {
  return driver.ids[at] ?? AskId.make(0);
}

describe("asking", () => {
  test("a new checkpoint refreshes watched worktrees but reuses a fixed pair for both readers", () => {
    const queries: Query[] = [];
    const driver = driven((query) => {
      queries.push(query);
      return true;
    });
    const base = GitOid.make("a".repeat(40));
    const head = GitOid.make("b".repeat(40));
    const pinned = { changes: { base, head } };
    const live = { changes: { base, head: null } };
    const implicit = { changes: { base } };
    const stops = [pinned, live, implicit, pinned].map((query) =>
      driver.ask.ask(query).subscribe(() => undefined),
    );
    expect(queries).toEqual([pinned, live, implicit]);
    for (const [index, item] of [pinned, live, implicit].entries()) {
      driver.ask.answered(
        nth(driver, index),
        Seq.make(1),
        answer({ changes: { ...item.changes, files: [] } }),
      );
    }
    driver.ask.invalidate({
      kind: "checkpoint_committed",
      seq: Seq.make(2),
      t: TimeMs.make(2),
      run: RunId.make("0199c0de-0000-4000-8000-000000000001"),
      who: "city",
      prev: B3Hash.make("0".repeat(64)),
      data: { oid: head },
      v: 1,
    });
    driver.pass(500);
    expect(queries.slice(3)).toEqual([live, implicit]);
    for (const stop of stops) stop();
  });

  test("expanding past the cache limit keeps both readers live and releases unused answers", () => {
    const driver = driven();
    const base = GitOid.make("a".repeat(40));
    const question = (index: number) => ({
      changes: { base, head: GitOid.make(index.toString(16).padStart(40, "0")) },
    });
    const stops = Array.from({ length: HELD_CAP }, (_, index) => {
      const query = question(index);
      const stop = driver.ask.ask(query).subscribe(() => undefined);
      driver.ask.answered(
        nth(driver, index),
        Seq.make(1),
        answer({ changes: { ...query.changes, files: [] } }),
      );
      return stop;
    });
    const last = question(HELD_CAP);
    const first = driver.ask.ask(last);
    const readers = [first, driver.ask.ask(last)];
    const release = readers.map((reader) => reader.subscribe(() => undefined));
    const old = nth(driver, HELD_CAP);
    expect(driver.ids).toHaveLength(HELD_CAP + 1);
    for (const stop of stops) stop();
    driver.ask.resumed();
    expect(driver.ids).toHaveLength(HELD_CAP + 2);
    const pinned = { changes: { ...last.changes, files: [] } };
    driver.ask.answered(old, Seq.make(1), answer(pinned));
    expect(readers.map(get)).toEqual([undefined, undefined]);
    driver.ask.answered(nth(driver, HELD_CAP + 1), Seq.make(2), answer(pinned));
    expect(readers.map(get)).toEqual([pinned, pinned]);
    driver.ask.resumed();
    expect(driver.ids).toHaveLength(HELD_CAP + 2);
    release[0]?.();
    release[0]?.();
    driver.ask.reconnected();
    expect(driver.ids).toHaveLength(HELD_CAP + 3);
    for (const stop of release) stop();
    driver.ask.answered(nth(driver, HELD_CAP + 2), Seq.make(3), answer(pinned));
    driver.ask.reconnected();
    expect(driver.ids).toHaveLength(HELD_CAP + 3);
    const again = first.subscribe(() => undefined);
    expect(driver.ids).toHaveLength(HELD_CAP + 4);
    again();
    expect(get(driver.ask.ask(question(0)))).toBeUndefined();
  });

  test("a reply to another run, range or file cannot stand in for a recorded result", () => {
    const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
    const other = RunId.make("0199c0de-0000-4000-8000-000000000002");
    const base = GitOid.make("a".repeat(40));
    const head = GitOid.make("b".repeat(40));
    const patch = { oid_a: base, oid_b: head, path: "report.md" };
    const read = (query: Query, returned: Answer) => {
      const driver = driven();
      const slot = driver.ask.ask(query);
      driver.ask.answered(nth(driver, 0), Seq.make(1), answer(returned));
      return get(slot);
    };
    const pinned = { changes: { base, head } };
    const live = { changes: { base, head: null } };
    const files = [{ path: "other.md", how: "modified", lines: "binary" }] as const;
    const wrong: [Query, Answer][] = [
      [{ rounds: { run } }, { rounds: { run: other, turns: [] } }],
      [
        { run_view: { run } },
        {
          run: {
            run: other,
            who: "city",
            frozen: false,
            last_kind: "run_started",
            last_seq: Seq.make(1),
          },
        },
      ],
      [pinned, { changes: { base, files } }],
      [pinned, { changes: { base: head, head, files } }],
      [live, { changes: { base, head, files } }],
      [{ hunks: patch }, { hunks: { ...patch, path: "other.md", lines: [], withheld: [] } }],
      [{ hunks: patch }, { hunks: { ...patch, oid_b: base, lines: [], withheld: [] } }],
    ];
    for (const [query, returned] of wrong) {
      expect(read(query, returned)).toEqual({
        unavailable: { query: Object.keys(query)[0] ?? "" },
      });
    }
    expect(read(live, { changes: { base, files } })).toEqual({ changes: { base, files } });
    expect(read({ run_view: { run } }, { run: null })).toEqual({ run: null });
    expect(read(pinned, { run: null })).toEqual({ run: null });
    const refused = { unavailable: { query: "changes", reason: "missing revision" } };
    expect(read(pinned, refused)).toEqual(refused);
  });

  test("an expired comparison cannot roll a retried worktree back to an older answer", () => {
    const driver = driven();
    const base = GitOid.make("a".repeat(40));
    const result = driver.ask.ask({ changes: { base, head: null } });
    const stop = result.subscribe(() => undefined);
    driver.pass(15_001);
    driver.pass(251);
    const files = [{ path: "report.md", how: "added", lines: "binary" }] as const;
    const current = { changes: { base, files } };
    driver.ask.answered(nth(driver, 1), Seq.make(2), answer(current));
    driver.ask.answered(nth(driver, 0), Seq.make(1), answer({ changes: { base, files: [] } }));
    expect(get(result)).toEqual(current);
    stop();
  });

  test("a late refresh can replace cached preferences at the same ledger position", () => {
    const driver = driven();
    const result = driver.ask.ask(QUERIES.preferences);
    const stop = result.subscribe(() => undefined);
    const seq = Seq.make(42);
    driver.ask.answered(nth(driver, 0), seq, answer({ preferences: { panel: false } }));
    driver.ask.refresh(QUERIES.preferences);
    driver.pass(15_001);
    expect(driver.reports).toHaveLength(1);
    const current = { preferences: { panel: true } };
    driver.ask.answered(nth(driver, 1), seq, answer(current));
    expect(get(result)).toEqual(current);
    driver.pass(251);
    expect(driver.ids).toHaveLength(2);
    driver.ask.refresh(QUERIES.preferences);
    driver.pass(15_001);
    expect(driver.reports).toHaveLength(2);
    stop();
  });

  test.each([42, 43])("a late answer at %i cannot replace a newer successful retry", (seq) => {
    const driver = driven();
    const result = driver.ask.ask(QUERIES.preferences);
    const stop = result.subscribe(() => undefined);
    driver.pass(15_001);
    driver.pass(251);
    driver.pass(15_001);
    const current = { preferences: { panel: true } };
    driver.ask.answered(nth(driver, 1), Seq.make(42), answer(current));
    driver.ask.answered(nth(driver, 0), Seq.make(seq), answer({ preferences: { panel: false } }));
    expect(get(result)).toEqual(current);
    driver.pass(251);
    expect(driver.ids).toHaveLength(2);
    stop();
  });

  test("a late answer belongs to its original cache slot", () => {
    const driver = driven();
    driver.ask.ask(QUERIES.preferences);
    driver.pass(15_001);
    for (let index = 0; index < HELD_CAP; index += 1) {
      driver.ask.ask({ changes: { base: GitOid.make(index.toString(16).padStart(40, "0")) } });
    }
    const result = driver.ask.ask(QUERIES.preferences);
    const stop = result.subscribe(() => undefined);
    const seq = Seq.make(42);
    driver.ask.answered(nth(driver, 0), seq, answer({ preferences: { panel: false } }));
    expect(get(result)).toBeUndefined();
    const current = { preferences: { panel: true } };
    driver.ask.answered(nth(driver, HELD_CAP + 1), seq, answer(current));
    expect(get(result)).toEqual(current);
    stop();
  });

  test("a slow privacy reading cannot postpone shorter result deadlines", () => {
    const driver = driven();
    const base = GitOid.make("a".repeat(40));
    driver.ask.ask(QUERIES.privacy);
    driver.pass(300);
    driver.ask.ask({ changes: { base } });
    driver.pass(15_000);
    const late = () => driver.reports.map(([, error]) => error.subject);
    expect(late()).toEqual([JSON.stringify({ changes: { base } })]);
    driver.pass(104_700);
    expect(late()).toEqual([
      JSON.stringify({ changes: { base } }),
      JSON.stringify(QUERIES.privacy),
    ]);
  });

  test("a question stays unanswered until its own answer lands", () => {
    const driver = driven();
    const doctor = driver.ask.ask(QUERIES.doctor);
    const city = driver.ask.ask(QUERIES.city);

    driver.ask.answered(
      nth(driver, 1),
      Seq.make(1),
      answer({
        city: { active: 0, buildings: [], frozen: 0, halted: [], pursuits: [], runs: [] },
      }),
    );
    expect(get(doctor)).toBeUndefined();
    expect(get(city)).toBeDefined();
  });
});

const ruling = {
  kind: "approval_resolved",
  seq: Seq.make(8),
  t: TimeMs.make(8),
  run: RunId.make(CITY_RUN),
  who: "city",
  prev: B3Hash.make("0".repeat(64)),
  data: { id: "ask-1", verdict: "allow", cluster: { class: "question", detail: "release" } },
  v: 1,
} as const;

const waiting = (run: RunId, answered: number | null) =>
  answer({
    rounds: {
      run,
      turns: [
        {
          opened: Seq.make(1),
          number: 1,
          t: TimeMs.make(1),
          timing: "measured",
          calls: [],
          notes: [
            {
              waiting: {
                at: Seq.make(2),
                t: TimeMs.make(2),
                answered: answered === null ? null : TimeMs.make(answered),
              },
            },
          ],
        },
      ],
    },
  });

test("the city ruling refreshes only unresolved waits once for both readers", () => {
  const asked: Query[] = [];
  const driver = driven((query) => {
    asked.push(query);
    return true;
  });
  const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
  const other = RunId.make("0199c0de-0000-4000-8000-000000000002");
  const idle = RunId.make("0199c0de-0000-4000-8000-000000000003");
  const query = { rounds: { run } };
  const watchers = [query, query, { rounds: { run: other } }, { rounds: { run: idle } }].map((q) =>
    driver.ask.ask(q).subscribe(() => undefined),
  );
  driver.ask.answered(nth(driver, 0), Seq.make(7), waiting(run, null));
  driver.ask.answered(nth(driver, 1), Seq.make(7), waiting(other, 5));
  driver.ask.answered(nth(driver, 2), Seq.make(7), answer({ rounds: { run: idle, turns: [] } }));
  driver.ask.invalidate(ruling);
  driver.ask.invalidate(ruling);
  driver.pass(500);
  expect(asked.slice(3)).toEqual([query]);
  driver.ask.answered(nth(driver, 3), Seq.make(9), waiting(run, 8));
  driver.ask.invalidate({ ...ruling, seq: Seq.make(10) });
  driver.pass(500);
  expect(asked.slice(3)).toEqual([query]);
  for (const stop of watchers) stop();
});

test.each([7, 9])("a ruling racing rounds read at %i only renews an older answer", (asOf) => {
  const driver = driven();
  const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
  const release = driver.ask.ask({ rounds: { run } }).subscribe(() => undefined);
  driver.ask.invalidate(ruling);
  driver.ask.answered(nth(driver, 0), Seq.make(asOf), waiting(run, asOf < 8 ? null : 8));
  driver.pass(500);
  expect(driver.ids).toHaveLength(asOf < 8 ? 2 : 1);
  release();
});
