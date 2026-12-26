// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, For, Show } from "solid-js";
import type { RunBelief } from "../../core/belief";
import { fill, say } from "../../core/lang";
import { outcomeOf } from "../../core/results";
import { toFragment } from "../../core/route";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import type { RoundsAnswer, Seq } from "../../wire";
import { proofOf, recordedPair, references, scopeOf, verificationOf } from "../verification";

export default function Verification(props: {
  readonly state: RunBelief | undefined;
  readonly rounds: RoundsAnswer | undefined;
}) {
  const lang = storeValue(ui().lang);
  const run = createMemo(() => {
    const state = props.state;
    return state !== undefined && outcomeOf(state) === "done" ? state : null;
  });
  const proof = createMemo(() => {
    const state = run();
    return state === null ? undefined : proofOf(state);
  });
  const line = createMemo(() => {
    const state = run();
    return state === null ? null : verificationOf(state, lang());
  });
  const pair = createMemo(() => {
    const state = run();
    return state === null ? null : recordedPair(state);
  });
  function callLink(at: Seq) {
    const state = run();
    if (
      state?.addr == null ||
      props.rounds?.run !== state.run ||
      !props.rounds.turns.some((turn) => turn.calls.some((call) => call.at === at))
    )
      return null;
    return toFragment({
      kind: "talk",
      address: state.addr,
      item: { kind: "call", run: state.run, at },
    });
  }
  return (
    <Show when={line()}>
      {(summary) => (
        <section
          class="flex min-w-0 flex-col gap-tight text-note wrap-anywhere"
          aria-label={say(lang(), "proof_title")}
          data-proof=""
        >
          <div class="flex flex-wrap items-center gap-x-base gap-y-tight">
            <h2 class="font-label">{say(lang(), "proof_title")}</h2>
            <span class={summary().alert ? "text-alert" : "text-text"}>{summary().label}</span>
          </div>
          <Show when={proof()}>
            {(report) => (
              <>
                <Show when={report().check}>
                  {(check) => (
                    <>
                      <div class="flex flex-wrap items-center gap-x-base gap-y-tight">
                        <span>{scopeOf(check(), lang(), true)}</span>
                        <span class="font-mono">
                          #{check().called}
                          <Show when={check().answered != null}> → #{check().answered}</Show>
                        </span>
                        <Show when={check().exit_code != null}>
                          <span>
                            {fill(say(lang(), "proof_code"), { code: String(check().exit_code) })}
                          </span>
                        </Show>
                        <Show when={callLink(check().called)}>
                          {(href) => (
                            <a href={href()} class="text-accent underline">
                              {say(lang(), "proof_check")}
                            </a>
                          )}
                        </Show>
                      </div>
                      <p class="text-text-quiet">{say(lang(), "proof_detail")}</p>
                      <Show when={check().changed_after}>
                        <p class="text-alert">{say(lang(), "proof_between")}</p>
                      </Show>
                    </>
                  )}
                </Show>
                <div class="flex flex-wrap gap-x-base gap-y-tight text-text-quiet">
                  <For each={references(report(), lang())} keyed={(ref) => ref}>
                    {(ref) => <span>{ref()}</span>}
                  </For>
                  <Show when={report().incomplete}>
                    <span>{say(lang(), "proof_partial")}</span>
                  </Show>
                </div>
                <Show when={pair()}>
                  {(range) => (
                    <details>
                      <summary class="cursor-pointer text-accent">
                        {say(lang(), "proof_commits")}
                      </summary>
                      <p class="font-mono">
                        #{range().first} · {range().base}
                      </p>
                      <p class="font-mono">
                        #{range().last} · {range().head}
                      </p>
                    </details>
                  )}
                </Show>
              </>
            )}
          </Show>
        </section>
      )}
    </Show>
  );
}
