// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { For, Match, Show, Switch, createMemo, createSignal } from "solid-js";
import { readAnswer, sameEvidencePage } from "../../core/answered";
import { fill, say, type Key } from "../../core/lang";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import type { EvidenceKind, Query, RunId, Seq } from "../../wire";
import Button from "../parts/button.solid";
import EmptyState from "../parts/empty.solid";
import Unanswered from "../parts/unanswered.solid";

const WORD: Record<EvidenceKind, Key> = {
  screenshot: "evidence_screenshot",
  finished: "evidence_finished",
};

export default function Evidence(props: { readonly run: RunId }) {
  const u = ui();
  const lang = storeValue(u.lang);
  const [cursor, setCursor] = createSignal<{ run: RunId; before: Seq } | null>(null);
  const before = createMemo(() => {
    const at = cursor();
    return at?.run === props.run ? at.before : null;
  });
  const query = createMemo<Query>(() => ({ evidence: { run: props.run, before: before() } }));
  const answer = storeValue(() => u.conn.asking.ask(query()));
  const read = createMemo(() =>
    readAnswer(answer(), (held) => {
      return "evidence" in held && sameEvidencePage(props.run, before(), held.evidence)
        ? held.evidence
        : undefined;
    }),
  );
  const blocked = () => {
    const held = read();
    return held.kind === "unavailable" ? held : undefined;
  };
  const page = () => {
    const held = read();
    return held.kind === "held" ? held.value : undefined;
  };
  let region: HTMLElement | undefined;
  function go(at: Seq | null) {
    region?.focus();
    setCursor(at === null ? null : { run: props.run, before: at });
  }
  return (
    <section
      ref={(node) => {
        region = node;
      }}
      tabindex={-1}
      aria-label={say(lang(), "run_evidence")}
      class="flex min-w-0 flex-col gap-base"
    >
      <Show when={before()}>
        {(at) => (
          <p class="text-note text-text-quiet">
            {fill(say(lang(), "run_evidence_before"), { at: String(at()) })}
          </p>
        )}
      </Show>
      <Switch fallback={<p class="text-text-faint">…</p>}>
        <Match when={blocked()}>
          {(failure) => (
            <Unanswered query={failure().query} reason={failure().reason} asked={query()} />
          )}
        </Match>
        <Match when={page()}>
          {(held) => (
            <>
              <div class="text-note text-text-quiet" role="status">
                <Show
                  when={held().items.length > 0}
                  fallback={
                    <EmptyState
                      seat="inset"
                      missing={
                        before() !== null || held().earlier != null
                          ? "run_no_evidence_here"
                          : "run_no_evidence"
                      }
                    />
                  }
                >
                  {fill(say(lang(), "run_evidence_count"), { n: String(held().items.length) })}
                </Show>
              </div>
              <ul class="text-note">
                <For each={held().items} keyed={(item) => item.at}>
                  {(item) => (
                    <li class="flex min-w-0 flex-col gap-tight border-b border-edge py-snug wrap-anywhere">
                      <span class="flex flex-wrap gap-x-base gap-y-tight">
                        <span>{say(lang(), WORD[item().kind])}</span>
                        <span class="figure text-text-quiet">#{item().at}</span>
                        <Show when={item().picture}>
                          {(picture) => (
                            <span class="figure text-text-quiet">
                              {picture().width}×{picture().height} {picture().media_type}
                            </span>
                          )}
                        </Show>
                      </span>
                      <span class="min-w-0 font-mono text-text-quiet">{item().locator}</span>
                    </li>
                  )}
                </For>
              </ul>
            </>
          )}
        </Match>
      </Switch>
      <div class="flex flex-wrap gap-base">
        <Show when={page()?.earlier}>
          {(at) => (
            <Button label={say(lang(), "rec_earlier")} tone="secondary" onPress={() => go(at())} />
          )}
        </Show>
        <Show when={before() !== null}>
          <Button label={say(lang(), "rec_newest")} tone="quiet" onPress={() => go(null)} />
        </Show>
      </div>
    </section>
  );
}
