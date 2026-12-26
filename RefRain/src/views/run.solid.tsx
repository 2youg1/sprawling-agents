// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Match, Show, Switch, createEffect, createMemo, createSignal, untrack } from "solid-js";
import { readAnswer } from "../core/answered";
import { adopted } from "../core/belief/adopted";
import { cancel, steer } from "../core/commands";
import { sendingInto } from "../core/doing";
import { fill, say, type Key } from "../core/lang";
import { NO_TAIL } from "../core/live_output";
import { RUN_LENSES, roomOf, type RunLens } from "../core/route";
import { STOP } from "../core/slash";
import { storeValue } from "../core/solid_store";
import { ui } from "../ui";
import type { RunId } from "../wire";
import { shortOid } from "./changes";
import Changes from "./changes.solid";
import { checkpointGap, runRange } from "./checkpoints";
import { recordedPair } from "./verification";
import RunMonitor from "./monitor/run_monitor";
import Button from "./parts/button.solid";
import EmptyState from "./parts/empty.solid";
import Tabs from "./parts/tabs.solid";
import Unanswered from "./parts/unanswered.solid";
import RunContext from "./run/context.solid";
import Evidence from "./run/evidence.solid";
import Head from "./run/head.solid";
import type { Share } from "./run/lanes";
import Prompt from "./run/prompt.solid";
import Verification from "./run/verification.solid";
import River from "./run/river.solid";
import { useRounds } from "./shared/rounds";
import RunRecovery from "./run/recovery.solid";
import { requestText } from "./run/recovery";
import Composer from "./talk/composer_view";
import Thread from "./talk/thread";

const WORDS: Record<RunLens, Key> = {
  time: "run_time",
  turns: "run_turns",
  monitor: "run_monitor",
  prompt: "run_prompt",
  context: "run_context",
  changes: "run_changes",
  evidence: "run_evidence",
};

export default function Run(props: { readonly run: RunId; readonly lens?: RunLens | undefined }) {
  const u = ui();
  const lang = storeValue(u.lang);
  const belief = storeValue(u.conn.belief);
  const tails = storeValue(u.conn.live);
  const [chosen, setChosen] = createSignal<RunLens | null>(untrack(() => props.lens ?? null));
  createEffect(
    () => props.lens,
    (lens) => {
      setChosen(lens ?? null);
    },
  );
  const lenses = createMemo(() => RUN_LENSES.map((id) => ({ id, label: say(lang(), WORDS[id]) })));
  const { rounds, blocked } = useRounds(() => props.run);
  const overview = () => ({ run_view: { run: props.run } });
  const summaryStore = storeValue(() => u.conn.asking.ask(overview()));
  const summary = createMemo(() =>
    readAnswer(summaryStore(), (value) =>
      "run" in value && value.run?.run === props.run ? value.run : undefined,
    ),
  );
  const mine = createMemo(() => belief().runs[props.run]);
  const shown = createMemo(() => {
    const value = summary();
    return value.kind === "held" ? adopted(value.value, mine()) : mine();
  });
  const turns = createMemo(() => rounds()?.turns ?? []);
  const live = createMemo(() => {
    const run = shown();
    return run !== undefined && run.doing.kind !== "frozen" && rounds()?.closing == null;
  });
  const room = createMemo(() => shown()?.addr ?? null);
  const changes = createMemo(() => {
    const run = shown();
    const proof = run?.proof == null ? undefined : recordedPair(run);
    return runRange(rounds(), live(), proof);
  });
  function needsRounds(lens: string) {
    return lens === "time" || lens === "monitor" || lens === "context" || lens === "changes";
  }
  function problem(lens: string) {
    if (needsRounds(lens) || (lens === "turns" && shown() === undefined)) {
      const failure = blocked();
      if (failure !== undefined) return failure;
    }
    if (shown() === undefined && (lens === "turns" || (lens === "changes" && changes() === null))) {
      const state = summary();
      if (state.kind === "unavailable") return { ...state, asked: overview() };
    }
    return undefined;
  }
  const firstLens = createMemo<RunLens>(() => {
    if (live()) return "time";
    const pair = changes();
    return pair !== null && pair.head !== pair.base ? "changes" : "turns";
  });
  const current = createMemo(() => chosen() ?? firstLens());
  const from = createMemo(() => rounds()?.opening?.at ?? turns()[0]?.t ?? shown()?.started ?? null);
  const to = createMemo(() => {
    if (rounds() === undefined) return null;
    const closing = rounds()?.closing;
    if (closing != null) return closing.at;
    const last = turns().at(-1)?.t ?? from();
    return last === null ? null : live() ? Math.max(last, u.now()) : last;
  });
  const range = createMemo(() => {
    const start = from();
    const end = to();
    return start === null || end === null || turns().length === 0 ? undefined : { start, end };
  });
  const tail = createMemo<Share | null>(() => {
    if (!live()) return null;
    switch (shown()?.doing.kind) {
      case "calling":
      case "awaiting_reply":
        return "tool";
      case "waiting":
        return "person";
      case "thinking":
        return "model";
      case "frozen":
      case "unknown":
      case undefined:
        return null;
    }
  });
  const roomWord = () => {
    const at = room();
    return at === null ? say(lang(), "talk_resident") : roomOf(at);
  };
  const stop = () => u.send(cancel(props.run));
  const send = (words: string) => u.send(steer(props.run, words));
  function draftSteer(words: string): void {
    u.prefs.setDraft(props.run, words);
    setChosen("turns");
  }
  function pick(id: string): void {
    const value = RUN_LENSES.find((lens) => lens === id);
    if (value !== undefined) setChosen(value);
  }

  return (
    <div class="flex min-h-0 w-full min-w-0 flex-1 flex-col gap-base px-wide py-wide">
      <div class="flex min-w-0 items-start justify-between gap-wide narrow:flex-wrap">
        <div class="flex min-w-0 flex-col gap-tight">
          <h1 tabindex={-1} class="truncate text-title font-title">
            {requestText(rounds()?.opening?.task ?? shown()?.task) || props.run}
          </h1>
          <Show when={requestText(rounds()?.opening?.goal)}>
            {(goal) => (
              <p class="text-note text-text-quiet">
                <span class="text-text-faint">{say(lang(), "run_goal")}</span> {goal()}
              </p>
            )}
          </Show>
          <p class="figure truncate text-note text-text-faint">{props.run}</p>
        </div>
        <Show when={live()}>
          <Button label={STOP} tone="secondary" onPress={stop} />
        </Show>
      </div>
      <Verification state={shown()} rounds={rounds()} />
      <Head
        turns={rounds()?.turns}
        doing={shown()?.doing}
        closing={rounds()?.closing ?? null}
        dispatchedBy={rounds()?.opening?.dispatched_by ?? null}
        room={room()}
        from={from()}
        to={to()}
      />
      <RunRecovery
        run={props.run}
        state={shown()}
        awaitingSummary={summaryStore() === undefined}
        rounds={rounds()}
        range={changes()}
        onChanges={() => {
          pick("changes");
          u.go({ kind: "run", run: props.run, lens: "changes" });
        }}
      />
      <Tabs
        label={say(lang(), "run_lenses")}
        lenses={lenses()}
        current={current()}
        onPick={pick}
        panel={(lens) => (
          <Switch>
            <Match when={problem(lens.id)}>{(failure) => <Unanswered {...failure()} />}</Match>
            <Match when={needsRounds(lens.id) && rounds() === undefined}>
              <p class="text-text-faint">…</p>
            </Match>
            <Match when={lens.id === "time"}>
              <Show when={range()} fallback={<EmptyState missing="run_no_turns" />}>
                {(at) => (
                  <River
                    turns={turns()}
                    from={at().start}
                    to={at().end}
                    tail={tail()}
                    frozen={!live()}
                  />
                )}
              </Show>
            </Match>
            <Match when={lens.id === "turns"}>
              <div class="mx-auto max-w-talk">
                <Show when={shown()} fallback={<p class="text-text-faint">…</p>}>
                  {(run) => <Thread run={run()} stream={mine()} />}
                </Show>
                <Show when={live()}>
                  <div class="mt-wide">
                    <Composer
                      placeholder={fill(say(lang(), "talk_placeholder_room"), { room: roomWord() })}
                      sending={sendingInto(shown()?.doing)}
                      draft={props.run}
                      hearing={u.hearing()}
                      onSend={send}
                      onStop={stop}
                    />
                  </div>
                </Show>
              </div>
            </Match>
            <Match when={lens.id === "monitor"}>
              <div class="flex h-[70vh] min-h-0 flex-col rounded-card border border-edge">
                <RunMonitor
                  turns={turns()}
                  tail={tails()[props.run] ?? NO_TAIL}
                  live={live()}
                  onDraft={draftSteer}
                  onSteer={send}
                />
              </div>
            </Match>
            <Match when={lens.id === "prompt"}>
              <Prompt run={props.run} />
            </Match>
            <Match when={lens.id === "context"}>
              <RunContext turns={turns()} />
            </Match>
            <Match when={lens.id === "changes"}>
              <Show when={changes()} fallback={<EmptyState missing={checkpointGap(rounds())} />}>
                {(pair) => (
                  <Show
                    when={pair().head !== pair().base}
                    fallback={<p class="text-text-faint">{say(lang(), "run_no_changes")}</p>}
                  >
                    <Show when={pair().head === null}>
                      <p class="pb-base text-note text-text-quiet">
                        {fill(say(lang(), "run_project_tree"), { base: shortOid(pair().base) })}
                      </p>
                    </Show>
                    <Changes base={pair().base} head={pair().head} />
                  </Show>
                )}
              </Show>
            </Match>
            <Match when={lens.id === "evidence"}>
              <Evidence run={props.run} />
            </Match>
          </Switch>
        )}
      />
    </div>
  );
}
