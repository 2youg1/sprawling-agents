// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Result, Schema } from "effect";
import { writable } from "./store";
import type { Readable } from "./store";

import type { Lang } from "./lang";
import { createAsking } from "./asking";
import type { Asking } from "./asking";
import { createBelief } from "./belief";
import { openingOf } from "./reading";
import { createWatching } from "./watching";
import type { Watching } from "./watching";
import type { Belief } from "./belief";
import { NO_TAIL, appended } from "./live_output";
import type { Tail } from "./live_output";
import { encodeFrame, inspectFrame } from "./frames";
import { createUnsent, isSpeech } from "./unsent";
import { langOf, say } from "./lang";
import { createGapWalk } from "./gap_walk";
import {
  advance,
  connect as start,
  isLive,
  isStopped,
  newLink,
  unreadableRecord,
  unsentCommand,
} from "./link";
import { closeCity } from "./access";
import type { Link, LinkAction, LinkEvent, LinkState } from "./link";
import type { Dial, Line } from "./line";
import { AskId, CITY_RUN, IdemKey } from "../wire";
import type {
  Address,
  AxError,
  CloseMode,
  Command,
  EventRecord,
  Query,
  RunId,
  Seq,
  ServerFrame,
} from "../wire";

export interface Connection {
  readonly state: Readable<LinkState>;
  readonly belief: Readable<Belief>;
  readonly flushReceived: () => void;
  readonly asking: Asking;

  readonly live: Readable<Readonly<Partial<Record<RunId, Tail>>>>;

  readonly unsent: Readable<number>;
  readonly receipts: Readable<ReadonlyMap<IdemKey, CommandReceipt>>;

  readonly command: (command: Command) => boolean;
  readonly retry: () => void;

  readonly closeCity: (mode: CloseMode) => boolean;

  readonly closing: Readable<CloseMode | null>;
  readonly dismissRefusal: () => void;

  readonly markNoticesSeen: () => void;
  readonly monitor: Pick<Watching, "samples" | "watch" | "watchSummary" | "setBeat">;
}

export type CommandReceipt =
  | {
      readonly kind: "accepted";
      readonly opening?: { readonly run: RunId; readonly addr: Address; readonly seq: Seq };
    }
  | { readonly kind: "refused"; readonly error: AxError };

const RECEIPTS_KEPT = 128;

export function bearing(token: string | null): Readonly<Record<string, string>> {
  return token === null ? {} : { authorization: `Bearer ${token}` };
}

function hidden(): boolean {
  return typeof document !== "undefined" && document.visibilityState === "hidden";
}

export function openConnection(dial: Dial, lang: Lang): Connection {
  let link: Link = newLink(lang);
  let line: Line | null = null;

  const now = () => Date.now();
  const state = writable<LinkState>(link.state);
  const store = createBelief(now);
  const unsent = createUnsent();
  const live = writable<Readonly<Partial<Record<RunId, Tail>>>>({});
  const closing = writable<CloseMode | null>(null);
  const receipts = writable<ReadonlyMap<IdemKey, CommandReceipt>>(new Map());

  function receipt(key: IdemKey, next: CommandReceipt): void {
    receipts.update((held) => {
      const prior = held.get(key);
      if (
        prior !== undefined &&
        (prior.kind !== "accepted" ||
          prior.opening !== undefined ||
          next.kind !== "accepted" ||
          next.opening === undefined)
      )
        return held;
      const entries = new Map(held);
      entries.delete(key);
      entries.set(key, next);
      if (entries.size > RECEIPTS_KEPT) {
        const first = entries.keys().next();
        if (!first.done) entries.delete(first.value);
      }
      return entries;
    });
  }

  let queue: { readonly frames: ServerFrame[]; readonly paint: () => void } | null = null;

  let lastAsk = 0;
  let frameNumber = 0;

  let reconnect: ReturnType<typeof setTimeout> | null = null;

  function sendAsk(query: Query): AskId | null {
    lastAsk = lastAsk >= 0xffff_ffff ? 1 : lastAsk + 1;
    const askId = AskId.make(lastAsk);
    return sendText(encodeFrame({ ask: { ask_id: askId, query } })) ? askId : null;
  }

  function sendText(text: string): boolean {
    return line?.send(text) ?? false;
  }
  const watching = createWatching(sendText);

  const asking = createAsking(
    (query: Query) => (isLive(link) ? sendAsk(query) : null),
    now,

    (phrase, error) => {
      const lang = langOf(document.documentElement.lang);
      store.refused({ ...error, recovery: say(lang, phrase) });
    },
  );
  function apply(record: EventRecord): string | null {
    const bad = store.apply(record);
    const { kind, data, run, addr } = record;
    if (
      bad === null &&
      (kind === "run_started" || kind === "steer_received") &&
      Schema.is(IdemKey)(data.idem)
    ) {
      if (kind === "run_started") {
        if (run === CITY_RUN) return "run_started.run";
        const [, unreadable] = openingOf(record);
        if (unreadable !== null) return unreadable;
      }
      receipt(
        data.idem,
        kind === "run_started" && addr != null
          ? { kind: "accepted", opening: { run, addr, seq: record.seq } }
          : { kind: "accepted" },
      );
    }
    return bad;
  }

  const walk = createGapWalk(
    sendAsk,
    {
      apply,
      refused: store.refused,
      forget() {
        store.forget();
        receipts.set(new Map());
      },
    },
    asking,
    lang,
  );

  function perform(action: LinkAction): void {
    switch (action.kind) {
      case "nothing":
        return;
      case "open":
        open();
        return;
      case "send":
        sendText(encodeFrame(action.frame));
        return;
      case "welcomed":
        store.refused(null);
        store.named(action.welcome.city ?? null);
        walk.welcomed(action.welcome.epoch ?? null, action.welcome.resume_from ?? null);
        unsent.release((command) => sendText(encodeFrame({ command })));
        watching.reconnected();
        return;
      case "deliver": {
        const bad = walk.fold(action.event);
        if (action.event.kind === "tool_result") {
          live.update(({ [action.event.run]: _settled, ...rest }) => rest);
        }
        asking.invalidate(action.event);
        if (bad !== null) store.refused(unreadableRecord(lang, bad));
        return;
      }
      case "accepted":
        receipt(action.request, { kind: "accepted" });
        return;
      case "answered": {
        const { ask_id, as_of, outcome } = action.answered;
        if (walk.answered(ask_id, outcome)) return;
        if ("answer" in outcome && "city" in outcome.answer) {
          store.adoptCity(as_of, outcome.answer.city);
        }
        asking.answered(ask_id, as_of, outcome, store.refused);
        return;
      }
      case "saying":
        store.say(action.delta);
        return;
      case "logged":
        store.logged(action.line);
        return;
      case "writing": {
        const { piece } = action;
        live.update((tails) => ({
          ...tails,
          [piece.run]: appended(tails[piece.run] ?? NO_TAIL, piece),
        }));
        return;
      }
      case "lagged":
        walk.lagged(action.from, action.to);
        return;
      case "sampled":
        watching.sampled(action.sample);
        return;
      case "wait":
        reconnect = setTimeout(() => {
          reconnect = null;
          step({ kind: "wait_elapsed" });
        }, action.ms);
        return;
      case "report":
        if (action.error.request != null) {
          receipt(action.error.request, { kind: "refused", error: action.error });
        }
        store.refused(action.error);
        return;
      case "close":
        line?.close();
        return;
    }
  }

  function step(event: LinkEvent): void {
    const was = link;
    const [next, action] = advance(link, event);
    link = next;
    if (next.state !== was.state) {
      state.set(next.state);
    }
    perform(action);
    if (isStopped(link)) {
      if (reconnect !== null) {
        clearTimeout(reconnect);
        reconnect = null;
      }
      closeLine();
    }
  }

  function drain(): void {
    const received = queue;
    if (received === null) return;
    queue = null;
    store.batch(() => {
      for (const frame of received.frames) {
        step({ kind: "received", frame });
      }
    });
  }

  function afterFrames(event: LinkEvent): void {
    store.batch(() => {
      drain();
      step(event);
    });
  }

  function closeLine(): void {
    const previous = line;
    line = null;
    previous?.close();
  }

  function open(): void {
    closeLine();
    frameNumber = 0;
    const mine = () => line === opened;
    const opened: Line = dial({
      opened: (credential) => {
        if (mine()) step({ kind: "opened", credential });
      },
      heard: (text) => {
        if (mine()) heard(text);
      },
      closed: () => {
        if (!mine()) return;
        line = null;
        afterFrames({ kind: "closed" });
      },
    });
    line = opened;
  }

  function heard(text: string): void {
    frameNumber += 1;
    const decoded = inspectFrame(text);
    if (Result.isFailure(decoded)) {
      afterFrames({ kind: "undecodable", frame: frameNumber, failure: decoded.failure });
      return;
    }
    const frame = decoded.success;

    if ("welcome" in frame || "refusal" in frame) {
      afterFrames({ kind: "received", frame });
      return;
    }
    if (queue !== null) {
      queue.frames.push(frame);
      return;
    }
    const paint = (): void => {
      if (queue?.paint === paint) drain();
    };
    queue = { frames: [frame], paint };
    if (hidden()) setTimeout(paint, 0);
    else requestAnimationFrame(paint);
  }

  function visibilityChanged(): void {
    drain();
    if (hidden() || reconnect === null) return;
    step(unbook({ kind: "wait_elapsed" }));
  }

  function unbook(event: LinkEvent): LinkEvent {
    if (reconnect !== null) clearTimeout(reconnect);
    reconnect = null;
    return event;
  }
  if (typeof document !== "undefined")
    document.addEventListener("visibilitychange", visibilityChanged);

  const [begun, first] = start(link);
  link = begun;
  state.set(begun.state);
  perform(first);

  return {
    state,
    belief: store.belief,
    flushReceived: drain,
    asking,
    unsent: unsent.count,
    receipts,
    live,
    command(command) {
      switch (link.state.kind) {
        case "live":
          return sendText(encodeFrame({ command }));

        case "idle":
        case "refused":
        case "closed":
          return false;
        case "opening":
        case "handshaking":
        case "backoff":
          if (!isSpeech(command)) {
            store.refused(unsentCommand(lang, Object.keys(command).join()));
            return false;
          }
          unsent.hold(command);
          return true;
      }
    },
    retry() {
      closing.set(null);
      afterFrames(unbook({ kind: "retry" }));
    },
    closeCity(mode) {
      if (!isLive(link) || !sendText(encodeFrame({ command: closeCity(mode) }))) return false;
      step({ kind: "closing", mode });
      closing.set(mode);
      return true;
    },
    closing,
    dismissRefusal() {
      store.refused(null);
    },
    markNoticesSeen() {
      store.noticesSeen();
    },
    monitor: watching,
  };
}
