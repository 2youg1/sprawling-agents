// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Option, Schema } from "effect";
import { differentSubject } from "./answered";
import { writable } from "./store";
import type { Readable, Writable } from "./store";

import type { Key } from "./lang";
import { reachOf, reaches, reachesPast } from "./staleness";
import { Query } from "../wire";
import type {
  Address,
  Answer,
  AskId,
  AskOutcome,
  AxCode,
  AxError,
  EventRecord,
  Seq,
} from "../wire";

const PACE_MS = 250;

export const HELD_CAP = 128;

const PATIENCE_MS = 15_000;

export const QUERIES = {
  city: "city_view",
  approvals: "approval_queue",
  metrics: "metrics",
  cost: "cost_view",
  registry: "registry_view",
  discards: "discard_view",
  endpoints: "endpoint_view",
  knownHosts: "known_hosts",
  agentCatalog: "agent_catalog",
  devices: "devices",
  governance: "governance",
  doctor: "doctor",
  toolkits: "toolkits",
  release: "newest_release",
  preferences: "preferences",
  openProposals: "open_proposals",
  identity: "identity",
  automation: "automation",
  guide: "guide",
  shells: "shells",
  privacy: "privacy",
} as const satisfies Readonly<Record<string, Extract<Query, string>>>;

const SLOW_MS: Readonly<Partial<Record<string, number>>> = { [QUERIES.privacy]: 120_000 };

function patienceOf(query: Query): number {
  return SLOW_MS[nameOf(query)] ?? PATIENCE_MS;
}

export const COMMITS_PAGE = 40;

export function commitsQuery(building: Address | null, before: Seq | null): Query {
  return { commits: { building, before, limit: COMMITS_PAGE } };
}

export function githubLoginQuery(host: string | null): Query {
  return { github_login: host };
}

export type Reported = Omit<AxError, "recovery">;

interface Held {
  readonly value: Writable<Answer | undefined>;

  reported: boolean;
  stale: boolean;

  staleAt: number;

  pastRuns: ReadonlySet<string> | null;
  asOf: Seq | null;
  acceptedThrough: number;
  inflight: boolean;
  awaitingApproval: boolean;
  watchers: number;
  timer: ReturnType<typeof setTimeout> | null;
}

interface Sent {
  readonly key: string;
  readonly order: number;
}

interface Pending extends Sent {
  readonly query: Query;

  readonly due: number;
}

function minted(code: AxCode, action: string, subject: string): Reported {
  return { code, action, subject, nearby: [], retry: "no" };
}

export const keyOf = (query: Query): string => JSON.stringify(query);

const readKey = Schema.decodeOption(Schema.fromJsonString(Query));

export function askedIn(subject: string): string | null {
  return Option.match(readKey(subject), { onNone: () => null, onSome: nameOf });
}

function nameOf(query: Query): string {
  if (typeof query === "string") return query;
  return Object.keys(query)[0] ?? "";
}

export interface Asking {
  readonly ask: (query: Query) => Readable<Answer | undefined>;
  readonly refresh: (query: Query) => void;
  readonly answered: (
    askId: AskId,
    asOf: Seq,
    outcome: AskOutcome,
    refused?: (error: AxError) => void,
  ) => void;
  readonly invalidate: (record: EventRecord) => void;

  readonly reconnected: () => void;

  readonly resumed: () => void;
}

export function createAsking(
  send: (query: Query) => AskId | null,
  now: () => number,
  noticed: (phrase: Key, error: Reported) => void,
): Asking {
  const held = new Map<string, Held>();
  const idle = new Set<string>();

  const pending = new Map<AskId, Pending>();

  let issued = 0;
  const late = new Map<AskId, Sent>();
  const parsed = new Map<string, Query>();

  const byName = new Map<string, Set<string>>();

  let patience: { readonly timer: ReturnType<typeof setTimeout>; readonly due: number } | null =
    null;

  function watch(due: number): void {
    if (due === Number.POSITIVE_INFINITY || (patience !== null && patience.due <= due)) return;
    if (patience !== null) clearTimeout(patience.timer);
    patience = { timer: setTimeout(sweep, Math.max(0, due - now())), due };
  }

  function sweep(): void {
    patience = null;
    const at = now();
    let next = Number.POSITIVE_INFINITY;
    for (const [askId, entry] of pending) {
      if (entry.due > at) {
        next = Math.min(next, entry.due);
        continue;
      }
      pending.delete(askId);
      late.set(askId, { key: entry.key, order: entry.order });
      if (late.size > HELD_CAP) late.delete(late.keys().next().value ?? askId);
      const slot = held.get(entry.key);
      if (slot === undefined) continue;
      slot.inflight = false;
      slot.stale = true;
      if (!slot.reported) {
        slot.reported = true;
        noticed(
          "ask_late",
          minted("E_TIMEOUT", `answer the ${nameOf(entry.query)} this page asked`, entry.key),
        );
      }
      if (slot.watchers > 0) schedule(entry.key, entry.query, slot);
      else release(entry.key, slot);
    }
    watch(next);
  }

  function dispatch(key: string, query: Query, slot: Held): void {
    if (slot.inflight) return;
    const askId = send(query);
    if (askId === null) {
      slot.stale = true;
      return;
    }
    idle.delete(key);
    slot.inflight = true;
    slot.stale = false;
    slot.staleAt = -1;
    const due = now() + patienceOf(query);
    issued += 1;
    pending.set(askId, { key, query, due, order: issued });
    watch(due);
  }

  function schedule(key: string, query: Query, slot: Held): void {
    if (slot.timer !== null) return;
    slot.timer = setTimeout(() => {
      slot.timer = null;
      if (slot.stale && slot.watchers > 0) dispatch(key, query, slot);
    }, PACE_MS);
  }

  function slotFor(query: Query): [string, Held] {
    const key = keyOf(query);
    const found = held.get(key);
    if (found !== undefined) {
      if (idle.delete(key)) idle.add(key);
      return [key, found];
    }
    const slot: Held = {
      value: writable<Answer | undefined>(undefined),
      reported: false,
      stale: true,
      staleAt: -1,
      pastRuns: null,
      asOf: null,
      acceptedThrough: issued,
      inflight: false,
      awaitingApproval: false,
      watchers: 0,
      timer: null,
    };
    held.set(key, slot);
    parsed.set(key, query);
    const name = nameOf(query);
    const named = byName.get(name) ?? new Set<string>();
    byName.set(name, named.add(key));
    trimCache();
    idle.add(key);
    return [key, slot];
  }

  function release(key: string, slot: Held): void {
    if (slot.watchers > 0 || slot.inflight || held.get(key) !== slot) return;
    idle.add(key);
    trimCache();
  }

  function trimCache(): void {
    if (held.size <= HELD_CAP) return;
    for (const key of idle) {
      idle.delete(key);
      const slot = held.get(key);
      if (slot === undefined) continue;
      if (slot.timer !== null) clearTimeout(slot.timer);
      held.delete(key);
      const query = parsed.get(key);
      parsed.delete(key);
      if (query !== undefined) byName.get(nameOf(query))?.delete(key);
      if (held.size <= HELD_CAP) return;
    }
  }

  function watching(key: string, query: Query, slot: Held): Readable<Answer | undefined> {
    return {
      subscribe(run) {
        if (held.get(key) !== slot) return ask(query).subscribe(run);
        idle.delete(key);
        if (slot.watchers === 0 && slot.stale) dispatch(key, query, slot);
        slot.watchers += 1;
        const off = slot.value.subscribe(run);
        let active = true;
        return () => {
          if (!active) return;
          active = false;
          slot.watchers -= 1;
          off();
          release(key, slot);
        };
      },
    };
  }

  function ask(query: Query): Readable<Answer | undefined> {
    const [key, slot] = slotFor(query);
    if (slot.stale) dispatch(key, query, slot);
    return watching(key, query, slot);
  }

  function refresh(query: Query): void {
    const [key, slot] = slotFor(query);
    slot.stale = true;

    slot.staleAt = Number.POSITIVE_INFINITY;
    dispatch(key, query, slot);
  }

  function answered(
    askId: AskId,
    asOf: Seq,
    outcome: AskOutcome,
    refused?: (error: AxError) => void,
  ): void {
    const done = pending.get(askId);
    pending.delete(askId);
    const sent = done ?? late.get(askId);
    late.delete(askId);
    if (sent === undefined) return;
    const { key, order } = sent;
    const slot = held.get(key);
    if (slot === undefined || order <= slot.acceptedThrough) return;
    if (done !== undefined) slot.inflight = false;
    else if (slot.asOf !== null && asOf < slot.asOf) return;
    if ("refusal" in outcome) {
      slot.stale = true;
      release(key, slot);
      refused?.(outcome.refusal);
      return;
    }
    slot.reported = false;
    slot.asOf = asOf;
    slot.acceptedThrough = order;
    if (slot.stale && slot.staleAt < asOf) slot.stale = false;
    const query = parsed.get(key);
    if (query === undefined) return;
    const answer: Answer = differentSubject(query, outcome.answer)
      ? { unavailable: { query: nameOf(query) } }
      : outcome.answer;
    slot.awaitingApproval =
      "rounds" in answer &&
      answer.rounds.turns.some((turn) =>
        turn.notes.some((note) => "waiting" in note && note.waiting.answered == null),
      );
    slot.pastRuns =
      "past_runs" in answer ? new Set(answer.past_runs.runs.map((run) => run.run)) : null;
    slot.value.set(answer);
    if (slot.stale && slot.watchers > 0) schedule(key, query, slot);
    release(key, slot);
  }

  function invalidate(record: EventRecord): void {
    for (const [name, keys] of byName) {
      const reach = reachOf(name, record.kind);
      if (reach === "none") continue;
      for (const key of keys) {
        const slot = held.get(key);
        const query = parsed.get(key);
        if (slot === undefined || query === undefined) continue;
        const touched =
          reach === "past_page"
            ? reachesPast(query, slot, record)
            : reaches(reach, query, record.run, slot.inflight || slot.awaitingApproval);
        if (!touched) continue;
        if (slot.asOf !== null && record.seq < slot.asOf) continue;
        slot.stale = true;
        slot.staleAt = Math.max(slot.staleAt, record.seq);
        if (slot.watchers > 0) schedule(key, query, slot);
      }
    }
  }

  function reconnected(): void {
    for (const slot of held.values()) slot.stale = true;
    resumed();
  }

  function resumed(): void {
    pending.clear();
    late.clear();
    if (patience !== null) clearTimeout(patience.timer);
    patience = null;
    for (const [key, slot] of held) {
      if (slot.inflight) slot.stale = true;
      slot.inflight = false;
      slot.reported = false;
      const query = parsed.get(key);
      if (slot.stale && query !== undefined && slot.watchers > 0) dispatch(key, query, slot);
      else release(key, slot);
    }
  }

  return { ask, refresh, answered, invalidate, reconnected, resumed };
}
