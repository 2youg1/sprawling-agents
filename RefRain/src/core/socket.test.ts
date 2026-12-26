// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { afterEach, describe, expect, test } from "bun:test";
import { get } from "./store";

import { landingOf } from "./landing";
import { plainDial } from "./line";
import { openConnection } from "./socket";
import { Address, CITY_RUN, IdemKey, RunId, Seq, WIRE_HASH, WIRE_V } from "../wire";
import type { AxError } from "../wire";

class FakeSocket {
  static readonly opened: FakeSocket[] = [];
  static readonly OPEN = 1;
  readonly readyState = 1;
  closed = false;
  sent: string[] = [];
  onopen: (() => void) | null = null;
  onmessage: ((message: { data: string }) => void) | null = null;
  onclose: (() => void) | null = null;
  onerror: (() => void) | null = null;

  constructor() {
    FakeSocket.opened.push(this);
  }

  send(text: string): void {
    this.sent.push(text);
  }

  close(): void {
    this.closed = true;
    this.onclose?.();
  }
}

interface Booked {
  readonly run: () => void;
  cancelled: boolean;
}

const booked: Booked[] = [];

function install(): void {
  FakeSocket.opened.length = 0;
  booked.length = 0;
  Object.assign(globalThis, {
    WebSocket: FakeSocket,
    requestAnimationFrame: (run: () => void): number => {
      run();
      return 0;
    },
    setTimeout: (run: () => void): number => {
      booked.push({ run, cancelled: false });
      return booked.length - 1;
    },
    clearTimeout: (id: number): void => {
      const entry = booked[id];
      if (entry !== undefined) {
        entry.cancelled = true;
      }
    },
  });
}

const realTimers = {
  setTimeout: globalThis.setTimeout,
  clearTimeout: globalThis.clearTimeout,
  requestAnimationFrame: globalThis.requestAnimationFrame,
  WebSocket: globalThis.WebSocket,
  document: globalThis.document,
};

function waitForPaint(): (() => void)[] {
  const painting: (() => void)[] = [];
  Object.assign(globalThis, {
    requestAnimationFrame: (run: () => void): number => painting.push(run),
  });
  return painting;
}

afterEach(() => {
  Object.assign(globalThis, realTimers);
});

describe("the browser half", () => {
  test.each(["live", "backfill"])(
    "a %s opening identifies the dispatch even after an acknowledgement",
    (route) => {
      install();
      const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
      const socket = FakeSocket.opened[0];
      const hear = (frame: object): void => socket?.onmessage?.({ data: JSON.stringify(frame) });
      socket?.onopen?.();
      hear({
        welcome: {
          wire_v: WIRE_V,
          schema: WIRE_HASH,
          resume_from: 10,
          city: null,
          epoch: "a".repeat(64),
        },
      });
      const key = IdemKey.make(`idem1-${"1".repeat(32)}`);
      const another = IdemKey.make(`idem1-${"2".repeat(32)}`);
      const run = RunId.make("00000000-0000-4000-8000-000000000001");
      const addr = Address.make("shop/ours");
      const record = {
        seq: 11,
        prev: "0".repeat(64),
        t: 1,
        v: 1,
        who: "city",
        run,
        addr,
        kind: "run_started",
        data: { idem: key, task: "changed", goal: "" },
      };
      hear({ accepted: key });
      expect(get(conn.receipts).get(key)).toEqual({ kind: "accepted" });
      if (route === "live") hear({ event: record });
      else {
        hear({ lagged: { from: 11, to: 11 } });
        hear({
          answered: {
            ask_id: 1,
            as_of: 11,
            outcome: { answer: { history_range: { from: 11, to: 11, records: [record] } } },
          },
        });
      }
      hear({ accepted: key });
      hear({ event: { ...record, seq: 12, addr: "shop/other" } });
      expect(get(conn.receipts).get(key)).toEqual({
        kind: "accepted",
        opening: { run, addr, seq: Seq.make(11) },
      });
      hear({ event: { ...record, seq: 13, kind: "steer_received", data: { idem: another } } });
      expect(get(conn.receipts).get(another)).toEqual({ kind: "accepted" });
      hear({ event: { ...record, seq: 14, data: { idem: "wrong" } } });
      const unreadable = IdemKey.make(`idem1-${"4".repeat(32)}`);
      hear({
        event: {
          ...record,
          seq: 15,
          run: "00000000-0000-4000-8000-000000000003",
          data: { idem: unreadable, task: 42 },
        },
      });
      expect(get(conn.receipts).size).toBe(2);
    },
  );

  test.each(["valid", "previous", "unreadable", "city"])(
    "checks backfilled openings after a live closing record (%s)",
    (source) => {
      install();
      const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
      const socket = FakeSocket.opened[0];
      const hear = (frame: object): void => socket?.onmessage?.({ data: JSON.stringify(frame) });
      socket?.onopen?.();
      hear({ welcome: { wire_v: WIRE_V, schema: WIRE_HASH, resume_from: 9, city: null } });
      const key = IdemKey.make(`idem1-${"3".repeat(32)}`);
      const run = RunId.make("00000000-0000-4000-8000-000000000003");
      const addr = Address.make("shop/quick");
      const opening = {
        seq: 11,
        prev: "0".repeat(64),
        t: 1,
        v: 1,
        who: "city",
        run: source === "city" ? CITY_RUN : run,
        addr,
        kind: "run_started",
        data: { idem: key, task: source === "unreadable" ? 42 : "done" },
      };
      const from = Address.make("shop");
      const landing = () =>
        landingOf({ from, key }, get(conn.receipts), get(conn.belief).sessions[from] ?? null);
      const begin = (seq: number) =>
        hear({
          event: {
            ...opening,
            seq,
            run: CITY_RUN,
            addr: from,
            kind: "session_opened",
            data: { carried: false },
          },
        });
      begin(10);
      hear({ lagged: { from: 11, to: 11 } });
      hear({
        event: { ...opening, seq: 12, run, kind: "run_frozen", data: { completion: "done" } },
      });
      if (source === "previous") begin(13);
      hear({
        answered: {
          ask_id: 1,
          as_of: 12,
          outcome: { answer: { history_range: { from: 11, to: 11, records: [opening] } } },
        },
      });
      expect(get(conn.belief).runs[run]?.doing).toEqual({ kind: "frozen", completion: "done" });
      if (source === "unreadable" || source === "city") {
        expect(get(conn.receipts).has(key)).toBe(false);
      }
      if (source === "valid") {
        expect(landing()).toEqual({ kind: "elsewhere", run, addr });
        begin(13);
      }
      expect(landing()).toEqual({ kind: "pending" });
    },
  );

  test("only the current history page can report a refusal", () => {
    install();
    const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
    const socket = FakeSocket.opened[0];
    const hear = (frame: object): void => socket?.onmessage?.({ data: JSON.stringify(frame) });
    socket?.onopen?.();
    hear({ welcome: { wire_v: WIRE_V, schema: WIRE_HASH, resume_from: 10, city: null } });
    hear({ lagged: { from: 11, to: 12 } });
    hear({ lagged: { from: 15, to: 16 } });
    hear({ lagged: { from: 20, to: 21 } });
    expect(socket?.sent.at(-1)).toContain('"ask_id":1');

    const refusal: AxError = {
      code: "E_STORAGE_FATAL",
      action: "read history",
      subject: "the segment",
      recovery: "ask again",
      nearby: [],
      retry: "no",
    };
    hear({ answered: { ask_id: 1, as_of: 22, outcome: { refusal } } });
    expect(get(conn.belief).refusal).toBeNull();
    expect(get(conn.belief).notices).toHaveLength(0);

    hear({ lagged: { from: 22, to: 23 } });
    expect(socket?.sent.at(-1)).toContain('"ask_id":2');
    hear({ answered: { ask_id: 2, as_of: 24, outcome: { refusal } } });
    expect(get(conn.belief).refusal).toEqual(refusal);
  });

  test.each(["close", "quit", "unreadable"] as const)(
    "keeps a city receipt that arrives before %s, even before paint",
    (ending) => {
      install();
      const painting = waitForPaint();
      const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
      const first = FakeSocket.opened[0];
      first?.onopen?.();
      first?.onmessage?.({
        data: JSON.stringify({ welcome: { wire_v: WIRE_V, schema: WIRE_HASH } }),
      });
      const request = IdemKey.make(`idem1-${"1".repeat(32)}`);
      expect(conn.command({ doctor_refresh: { idem: request } })).toBe(true);
      first?.onmessage?.({ data: JSON.stringify({ accepted: request }) });
      expect(get(conn.receipts).has(request)).toBe(false);
      if (ending === "quit") expect(conn.closeCity("interrupt")).toBe(true);
      if (ending === "unreadable") first?.onmessage?.({ data: '{"event":' });
      else first?.onclose?.();
      const phase = { close: "backoff", quit: "closed", unreadable: "refused" } as const;

      expect(get(conn.state).kind).toBe(phase[ending]);
      expect(get(conn.receipts).get(request)).toEqual({ kind: "accepted" });
      expect(painting).toHaveLength(1);
    },
  );

  test("a draft can check received session changes without applying a later batch early", () => {
    install();
    const painting = waitForPaint();
    const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
    const socket = FakeSocket.opened[0];
    socket?.onopen?.();
    const hear = (value: unknown) => socket?.onmessage?.({ data: JSON.stringify(value) });
    hear({ welcome: { wire_v: WIRE_V, schema: WIRE_HASH } });
    const addr = "docs/worker";
    const event = {
      v: 1,
      kind: "session_opened",
      who: addr,
      addr,
      run: "00000000-0000-4000-8000-000000000003",
      prev: "0".repeat(64),
      t: 10,
      data: { carried: false },
    };
    hear({ event: { ...event, seq: 1 } });
    expect(get(conn.belief).sessions[addr]).toBeUndefined();
    conn.flushReceived();
    expect(get(conn.belief).sessions[addr]).toBe(Seq.make(1));
    hear({ event: { ...event, seq: 2 } });
    expect(painting).toHaveLength(2);
    painting[0]?.();
    expect(get(conn.belief).sessions[addr]).toBe(Seq.make(1));
    painting[1]?.();
    expect(get(conn.belief).sessions[addr]).toBe(Seq.make(2));
  });

  test("retries after consuming the old connection's frames and closes that connection", () => {
    install();
    const painting = waitForPaint();
    const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
    const first = FakeSocket.opened[0];
    const welcome = JSON.stringify({ welcome: { wire_v: WIRE_V, schema: WIRE_HASH } });
    first?.onopen?.();
    first?.onmessage?.({ data: welcome });
    const received = IdemKey.make(`idem1-${"1".repeat(32)}`);
    const superseded = IdemKey.make(`idem1-${"2".repeat(32)}`);
    const current = IdemKey.make(`idem1-${"3".repeat(32)}`);
    expect(conn.command({ doctor_refresh: { idem: received } })).toBe(true);
    expect(conn.command({ doctor_refresh: { idem: superseded } })).toBe(true);
    first?.onmessage?.({ data: JSON.stringify({ accepted: received }) });

    conn.retry();
    expect(get(conn.receipts).get(received)).toEqual({ kind: "accepted" });
    expect(first?.closed).toBe(true);
    const second = FakeSocket.opened[1];
    second?.onopen?.();
    second?.onmessage?.({ data: welcome });
    expect(conn.command({ doctor_refresh: { idem: current } })).toBe(true);
    first?.onmessage?.({ data: JSON.stringify({ accepted: superseded }) });
    second?.onmessage?.({ data: JSON.stringify({ accepted: current }) });

    painting.shift()?.();
    expect(get(conn.receipts).size).toBe(1);
    painting.shift()?.();
    expect([...get(conn.receipts).keys()]).toEqual([received, current]);
  });

  test("fetches the records written while it was away rather than a snapshot", () => {
    install();
    const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
    const first = FakeSocket.opened[0];
    first?.onopen?.();
    const welcome = { wire_v: WIRE_V, schema: WIRE_HASH, resume_from: 10, city: null };
    first?.onmessage?.({ data: JSON.stringify({ welcome }) });
    const metrics = {
      approvals_waiting: 0,
      buildings: 0,
      discards_outstanding: 0,
      events: 10,
      runs_active: 0,
      runs_frozen: 0,
      signals_waiting: 0,
    };
    const record = {
      seq: 10,
      prev: "0".repeat(64),
      t: 1,
      v: 1,
      who: "city",
      run: "00000000-0000-4000-8000-000000000001",
      kind: "log_truncated",
      data: {},
    };
    first?.onmessage?.({ data: JSON.stringify({ event: record }) });
    const stop = conn.asking.ask("metrics").subscribe(() => undefined);
    first?.onmessage?.({
      data: JSON.stringify({
        answered: { ask_id: 1, as_of: 11, outcome: { answer: { metrics } } },
      }),
    });
    const before = booked.length;
    first?.onclose?.();
    booked[before]?.run();
    const second = FakeSocket.opened[1];
    second?.onopen?.();
    second?.onmessage?.({ data: JSON.stringify({ welcome: { ...welcome, resume_from: 60 } }) });

    const asked: unknown[] | undefined = second?.sent
      .slice(1)
      .map((text): unknown => JSON.parse(text));
    stop();

    expect(asked).toEqual([
      { ask: { ask_id: 2, query: { history_range: { from: 11, to: 60, limit: 200 } } } },
    ]);
  });
  test("rebuilds from a snapshot when the ledger's epoch changed", () => {
    install();
    const conn = openConnection(plainDial("ws://city.invalid/ws"), "en");
    const first = FakeSocket.opened[0];
    first?.onopen?.();
    const welcome = {
      wire_v: WIRE_V,
      schema: WIRE_HASH,
      resume_from: 10,
      city: null,
      epoch: "a".repeat(64),
    };
    first?.onmessage?.({ data: JSON.stringify({ welcome }) });
    const request = IdemKey.make(`idem1-${"3".repeat(32)}`);
    first?.onmessage?.({ data: JSON.stringify({ accepted: request }) });
    expect(get(conn.receipts).has(request)).toBe(true);
    const record = {
      seq: 10,
      prev: "0".repeat(64),
      t: 1,
      v: 1,
      who: "city",
      run: "00000000-0000-4000-8000-000000000001",
      kind: "log_truncated",
      data: {},
    };
    first?.onmessage?.({ data: JSON.stringify({ event: record }) });
    const stop = conn.asking.ask("metrics").subscribe(() => undefined);
    const before = booked.length;
    first?.onclose?.();
    booked[before]?.run();
    const second = FakeSocket.opened[1];
    second?.onopen?.();
    const renewed = { ...welcome, resume_from: 60, epoch: "b".repeat(64) };
    second?.onmessage?.({ data: JSON.stringify({ welcome: renewed }) });

    expect(get(conn.receipts).has(request)).toBe(false);
    const asked: unknown[] | undefined = second?.sent
      .slice(1)
      .map((text): unknown => JSON.parse(text));
    stop();

    expect(asked).toEqual([{ ask: { ask_id: 2, query: "metrics" } }]);
  });
});
