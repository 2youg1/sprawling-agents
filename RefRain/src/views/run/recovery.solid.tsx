// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, createSignal, For, Match, onCleanup, Show, Switch } from "solid-js";
import { readAnswer } from "../../core/answered";
import type { RunBelief } from "../../core/belief";
import { say } from "../../core/lang";
import { outcomeOf } from "../../core/results";
import { toFragment } from "../../core/route";
import { storeValue } from "../../core/solid_store";
import { get } from "../../core/store";
import { ui } from "../../ui";
import {
  Seq,
  type Address,
  type GitOid,
  type Query,
  type RoundsAnswer,
  type RunId,
} from "../../wire";
import Button from "../parts/button.solid";
import Copy from "../parts/copy.solid";
import Unanswered from "../parts/unanswered.solid";
import { composerArrival } from "../shell/focus";
import { emptyDraftStorage } from "../talk/attachment_storage";
import { attachmentsAt, attachmentStorageAt } from "../talk/attachments";
import { draftPlace } from "../talk/draft";
import { speechAt } from "../talk/speech";
import {
  canPrepareRecovery,
  handoffText,
  inspectText,
  receiptText,
  recoveryOf,
  type Recovery,
} from "./recovery";

interface RecoveryProps {
  readonly run: RunId;
  readonly state: RunBelief | undefined;
  readonly awaitingSummary: boolean;
  readonly rounds: RoundsAnswer | undefined;
  readonly range: { readonly base: GitOid | null; readonly head: GitOid | null } | null;
  readonly onChanges: () => void;
}

function Draft(props: { readonly report: Recovery; readonly room: Address | null }) {
  const u = ui();
  const lang = storeValue(u.lang);
  const belief = storeValue(u.conn.belief);
  const words = createMemo(() => handoffText(lang(), props.report));
  const [waiting, setWaiting] = createSignal(false);
  const [kept, setKept] = createSignal(false);
  let active = true;
  onCleanup(() => {
    active = false;
  });
  const busy = () => belief().live.some((entry) => entry.addr === props.room);
  const sameSession = () => {
    const room = props.room;
    return canPrepareRecovery(
      props.report,
      room,
      room === null ? null : (belief().sessions[room] ?? null),
    );
  };
  async function prepare(): Promise<void> {
    const room = props.room;
    if (room === null || !sameSession() || waiting() || busy()) return;
    const link = get(u.conn.state);
    const initial = get(u.conn.belief);
    const place = draftPlace(room, initial.sessions[room] ?? null);
    const message = words();
    const route = u.bar.hash;
    setWaiting(true);
    const clear = await emptyDraftStorage(place);
    if (active) u.conn.flushReceived();
    if (!active) return;
    setWaiting(false);
    const now = get(u.conn.belief);
    const criteria = `criteria:${place}`;
    const empty = (key: string) => u.prefs.draft(key) === "" && u.prefs.storedDraft(key) === "";
    if (
      u.bar.hash !== route ||
      room !== props.room ||
      words() !== message ||
      link.kind !== "live" ||
      get(u.conn.state) !== link ||
      now.city !== initial.city ||
      now.live.some((entry) => entry.addr === room) ||
      draftPlace(room, now.sessions[room] ?? null) !== place ||
      !canPrepareRecovery(props.report, room, now.sessions[room] ?? null) ||
      !clear ||
      get(attachmentsAt(place)).length > 0 ||
      get(attachmentStorageAt(place)) ||
      get(speechAt(place)).kind !== "idle" ||
      !empty(place) ||
      !empty(criteria) ||
      !u.prefs.rewriteDraft(place, { before: "", stored: message, effective: message })
    ) {
      setKept(true);
      return;
    }
    const destination = { kind: "talk", address: room } as const;
    composerArrival.request(u.bar, destination);
    u.go(destination);
  }

  return (
    <details class="min-w-0">
      <summary class="cursor-pointer text-note text-accent">
        {say(lang(), "recovery_draft")}
      </summary>
      <p class="mt-snug text-note text-text-quiet">{say(lang(), "recovery_preview")}</p>
      <p
        class="my-snug rounded-control border border-edge bg-page p-base text-note whitespace-pre-wrap wrap-anywhere"
        data-handoff=""
      >
        {words()}
      </p>
      <div class="flex flex-wrap items-center gap-snug">
        <Copy text={words} note={say(lang(), "recovery_copy")} />
        <Show when={sameSession()}>
          <Show when={!busy()} fallback={<span>{say(lang(), "recovery_busy")}</span>}>
            <Button
              tone="secondary"
              label={say(lang(), "recovery_place")}
              loading={waiting()}
              onPress={() => {
                void prepare();
              }}
            />
          </Show>
        </Show>
      </div>
      <Show when={kept()}>
        <p role="status" class="mt-snug text-note text-alert">
          {say(lang(), "recovery_kept")}
        </p>
      </Show>
    </details>
  );
}

function Inspector(props: RecoveryProps) {
  const u = ui();
  const lang = storeValue(u.lang);
  const room = () => props.state?.addr ?? null;
  const seq = () =>
    props.state?.outcome?.cause === "process_died" ? props.state.outcome.seq : undefined;
  const query = createMemo<Query>(() => {
    const end = seq();
    const before = end === undefined || !Number.isSafeInteger(end + 1) ? null : Seq.make(end + 1);
    return { run_history: { run: props.run, before, limit: 500 } };
  });
  const answer = storeValue(() => u.conn.asking.ask(query()));
  const read = createMemo(() =>
    readAnswer(answer(), (held) => ("history" in held ? held.history : undefined)),
  );
  const report = createMemo(() => {
    const page = read();
    return page.kind === "held" ? recoveryOf(props.run, page.value, seq()) : null;
  });
  const refused = () => {
    const page = read();
    return page.kind === "unavailable" ? page.query : undefined;
  };
  function callLink(at: Seq) {
    const address = room();
    return address !== null &&
      props.rounds?.turns.some((turn) => turn.calls.some((call) => call.at === at))
      ? toFragment({ kind: "talk", address, item: { kind: "call", run: props.run, at } })
      : null;
  }

  function receiptLink(value: Recovery) {
    return value.recent?.kind === "tool_result" ? callLink(value.recent.called) : null;
  }

  return (
    <section
      aria-label={say(lang(), "recovery_title")}
      data-recovery=""
      class="my-base flex min-w-0 flex-col gap-snug rounded-control border border-edge bg-raised p-base text-note wrap-anywhere"
    >
      <h2 class="text-label font-label">{say(lang(), "recovery_title")}</h2>
      <p>{say(lang(), "recovery_caution")}</p>
      <Switch fallback={<p role="status">{say(lang(), "recovery_unconfirmed")}</p>}>
        <Match when={read().kind === "asking"}>
          <p role="status">{say(lang(), "recovery_recent")}</p>
        </Match>
        <Match when={refused()}>{(held) => <Unanswered query={held()} asked={query()} />}</Match>
        <Match when={report()}>
          {(held) => (
            <>
              <Show when={held().partial}>
                <p class="text-alert">{say(lang(), "recovery_partial")}</p>
              </Show>
              <p>
                {say(lang(), "recovery_last")} ·{" "}
                <Show when={receiptLink(held())} fallback={receiptText(lang(), held().recent)}>
                  {(href) => (
                    <a class="underline" href={href()}>
                      {receiptText(lang(), held().recent)}
                    </a>
                  )}
                </Show>
              </p>
              <Show
                when={held().inspect.length > 0}
                fallback={
                  <Show when={!held().partial}>
                    <p>{say(lang(), "recovery_no_pending")}</p>
                  </Show>
                }
              >
                <h3 class="font-label">{say(lang(), "recovery_attention")}</h3>
                <ul class="flex flex-col gap-tight">
                  <For each={held().inspect} keyed={(call) => call.at}>
                    {(call) => (
                      <li class="text-alert">
                        <Show when={callLink(call().at)} fallback={inspectText(lang(), call())}>
                          {(href) => (
                            <a class="underline" href={href()}>
                              {inspectText(lang(), call())}
                            </a>
                          )}
                        </Show>
                      </li>
                    )}
                  </For>
                </ul>
              </Show>
              <Show when={held().checkpoint}>
                {(hash) => (
                  <div class="flex flex-wrap items-center gap-snug">
                    <p class="min-w-0">
                      {say(lang(), "recovery_checkpoint")} · <span class="font-mono">{hash()}</span>
                    </p>
                    <Show
                      when={
                        held().base !== null &&
                        props.range?.base === held().base &&
                        props.range?.head === hash()
                      }
                      fallback={
                        <span class="text-text-quiet">{say(lang(), "recovery_unpinned")}</span>
                      }
                    >
                      <Show
                        when={held().base !== hash()}
                        fallback={<span>{say(lang(), "recovery_same")}</span>}
                      >
                        <Button
                          tone="quiet"
                          label={say(lang(), "recovery_diff")}
                          onPress={props.onChanges}
                        />
                      </Show>
                    </Show>
                  </div>
                )}
              </Show>
              <Draft report={held()} room={room()} />
            </>
          )}
        </Match>
      </Switch>
    </section>
  );
}

export default function RunRecovery(props: RecoveryProps) {
  const interrupted = () => {
    const state = props.state;
    const closing = props.rounds?.closing;
    return (
      (state !== undefined && state.run === props.run && outcomeOf(state) === "interrupted") ||
      (!props.awaitingSummary &&
        props.rounds?.run === props.run &&
        closing?.completion === "cancelled" &&
        closing.cause === "process_died")
    );
  };
  return (
    <Show when={interrupted()}>
      <Inspector {...props} />
    </Show>
  );
}
