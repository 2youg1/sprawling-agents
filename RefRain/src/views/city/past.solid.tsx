// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, createSignal, Match, Show, Switch } from "solid-js";
import { fill, say } from "../../core/lang";
import { bandsOf, resultPage, resultsOf, type ResultTab } from "../../core/results";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import type { CityAnswer, Query, RunSummary, Seq } from "../../wire";
import Button from "../parts/button.solid";
import Page from "../parts/page.solid";
import type { Choice } from "../parts/segmented";
import Unanswered from "../parts/unanswered.solid";
import { PAST_PAGE, pastStart, readPast } from "./past";
import { ResultFilter } from "./results.solid";
import { resultsLookOf } from "./results";
import Look from "./results.look.solid";

function Earlier(props: { readonly before: Seq }) {
  const u = ui();
  const lang = storeValue(u.lang);
  return (
    <Button
      label={say(lang(), "results_past")}
      onPress={() => u.go({ kind: "city", resultsBefore: props.before })}
    />
  );
}

export function PastStart(props: { readonly city: CityAnswer | undefined }) {
  const lang = storeValue(ui().lang);
  const start = createMemo(() => pastStart(props.city));
  return (
    <Show when={start()}>
      {(earlier) => (
        <div class="mx-auto flex w-full max-w-page flex-wrap items-center gap-base border-t border-edge pt-base">
          <Earlier before={earlier().before} />
          <span class="text-note text-text-quiet">
            {fill(say(lang(), "results_past_remaining"), { n: String(earlier().count) })}
          </span>
        </div>
      )}
    </Show>
  );
}

export default function PastResults(props: {
  readonly before: Seq;
  readonly recent: readonly RunSummary[];
}) {
  const u = ui();
  const lang = storeValue(u.lang);
  const query = createMemo<Query>(() => ({
    past_runs: { before: props.before, limit: PAST_PAGE },
  }));
  const reply = storeValue(() => u.conn.asking.ask(query()));
  const read = createMemo(() => readPast(reply(), props.before, props.recent));
  const failure = () => {
    const held = read();
    return held.kind === "unavailable" ? held : null;
  };
  const page = () => {
    const held = read();
    return held.kind === "held" ? held.value : null;
  };
  const [choice, setChoice] = createSignal<{ before: Seq; tab: ResultTab } | null>(null);
  const tab = (): ResultTab => {
    const selected = choice();
    return selected?.before === props.before ? selected.tab : "all";
  };
  const groups = createMemo(() => resultsOf(page()?.runs ?? [], PAST_PAGE));
  const all = createMemo(() => resultPage(groups(), "all").total);
  const tabs = createMemo<readonly Choice<ResultTab>[]>(() => [
    {
      value: "all",
      label: fill(say(lang(), "results_tab"), {
        name: say(lang(), "results_all"),
        n: String(all()),
      }),
    },
    ...groups()
      .filter((group) => group.total > 0 || tab() === group.outcome)
      .map((group) => ({
        value: group.outcome,
        label: fill(say(lang(), "results_tab"), {
          name: say(
            lang(),
            group.outcome === "done" ? "results_past_done" : `results_${group.outcome}`,
          ),
          n: String(group.total),
        }),
      })),
  ]);
  const selected = createMemo(() => resultPage(groups(), tab()));
  const bands = createMemo(() => bandsOf(selected().runs, u.now()));
  return (
    <Page
      title={say(lang(), "results_past")}
      aside={
        <Button
          label={say(lang(), "results_past_latest")}
          onPress={() => u.go({ kind: "city", resultsBefore: null })}
        />
      }
    >
      <section
        aria-label={say(lang(), "results_past")}
        class="mx-auto flex w-full min-w-0 max-w-page flex-col gap-base"
      >
        <Switch
          fallback={
            <p class="text-note text-text-quiet" role="status">
              {say(lang(), "results_past_loading")}
            </p>
          }
        >
          <Match when={failure()}>
            {(lost) => <Unanswered query={lost().query} reason={lost().reason} asked={query()} />}
          </Match>
          <Match when={page()}>
            {(history) => (
              <>
                <Show
                  when={all() > 0}
                  fallback={
                    <p class="text-note text-text-quiet" role="status">
                      {say(lang(), "results_past_empty")}
                    </p>
                  }
                >
                  <ResultFilter
                    label={say(lang(), "results_which")}
                    options={tabs()}
                    held={tab()}
                    onPick={(value) => setChoice({ before: props.before, tab: value })}
                  />
                  <p class="text-note text-text-quiet" role="status">
                    {fill(say(lang(), "results_past_status"), {
                      at: String(props.before),
                      shown: String(selected().total),
                      total: String(all()),
                    })}
                  </p>
                  <Look {...resultsLookOf(bands(), lang(), u.now(), true)} />
                </Show>
                <Show
                  when={history().earlier !== null}
                  fallback={
                    <p class="text-note text-text-quiet">{say(lang(), "results_past_end")}</p>
                  }
                >
                  <div>
                    <Earlier before={history().earlier ?? props.before} />
                  </div>
                </Show>
              </>
            )}
          </Match>
        </Switch>
      </section>
    </Page>
  );
}
