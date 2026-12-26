// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, createSignal, flush, For, Show } from "solid-js";
import { fill, say } from "../../core/lang";
import { FIRST, bandsOf, type ResultTab } from "../../core/results";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import Button from "../parts/button.solid";
import Segmented from "../parts/segmented.solid";
import type { Choice, SegmentedProps } from "../parts/segmented";
import { ago } from "../../core/time";
import { approvalTarget } from "../mailbox/returning";
import { cityResults, resultsLookOf } from "./results";
import Look from "./results.look.solid";
import "./results.solid.css";

export function ResultFilter(props: SegmentedProps<ResultTab>) {
  function choose(value: string): void {
    const choice = props.options.find((option) => option.value === value);
    if (choice) props.onPick(choice.value);
  }
  return (
    <div class="@container mt-snug">
      <div class="refrain-result-tabs">
        <Segmented {...props} />
      </div>
      <select
        class="refrain-result-select h-control max-w-full rounded-control border border-edge-input bg-raised px-base text-body text-text"
        aria-label={props.label}
        value={props.held ?? "all"}
        onChange={(event) => choose(event.currentTarget.value)}
      >
        <For each={props.options} keyed={(option) => option.value}>
          {(option) => <option value={option().value}>{option().label}</option>}
        </For>
      </select>
    </div>
  );
}

export default function CityResults() {
  const u = ui();
  const lang = storeValue(u.lang);
  const belief = storeValue(u.conn.belief);
  const [tab, setTab] = createSignal<ResultTab>("all");
  const [limit, setLimit] = createSignal(FIRST);
  const runs = createMemo(() => Object.values(belief().runs));
  const pending = storeValue(u.approvals);
  const target = approvalTarget(u);
  const page = createMemo(() => cityResults(runs(), pending(), tab(), limit()));
  const tabs = createMemo<readonly Choice<ResultTab>[]>(() => [
    {
      value: "all",
      label: fill(say(lang(), "results_tab"), {
        name: say(lang(), "results_all"),
        n: pending() === undefined ? "…" : String(page().listed),
      }),
    },
    ...page()
      .counts.filter(
        (group) =>
          (group.outcome !== "ended" && group.outcome !== "interrupted") ||
          group.total > 0 ||
          tab() === group.outcome,
      )
      .map((group) => ({
        value: group.outcome,
        label: fill(say(lang(), "results_tab"), {
          name: say(lang(), `results_${group.outcome}`),
          n: group.outcome === "waiting" && pending() === undefined ? "…" : String(group.total),
        }),
      })),
  ]);
  const bands = createMemo(() => bandsOf(page().runs, u.now()));
  let list: HTMLDivElement | undefined;
  function pick(next: ResultTab): void {
    if (next === tab()) return;
    setTab(next);
    setLimit(FIRST);
  }
  function expand(): void {
    const seen = new Set([
      ...page().runs.map((run) => String(run.run)),
      ...page().cards.map((group) => `approval-${group.first.id}`),
    ]);
    setLimit((last) => last + FIRST);
    queueMicrotask(() => {
      flush();
      const links = list?.querySelectorAll<HTMLElement>("[data-result]") ?? [];
      for (const link of links) {
        if (!seen.has(link.dataset.result ?? "")) {
          link.focus();
          return;
        }
      }
    });
  }
  return (
    <div class="mx-auto w-full max-w-page">
      <p class="text-note text-text-quiet">
        {fill(say(lang(), "results_city"), {
          runs: String(runs().length),
          rest: String(page().rest),
        })}
      </p>
      <ResultFilter
        label={say(lang(), "results_which")}
        options={tabs()}
        held={tab()}
        onPick={pick}
      />
      <p class="mt-snug text-note text-text-quiet" role="status">
        <Show when={!page().loading} fallback={say(lang(), "results_queue_unknown")}>
          {fill(say(lang(), "results_shown"), {
            shown: String(page().shown),
            total: String(page().total),
          })}
        </Show>
      </p>
      <div
        class="mt-wide flex flex-col gap-wide"
        ref={(node) => {
          list = node;
        }}
      >
        <Show when={page().cards.length > 0}>
          <section aria-label={say(lang(), "results_waiting")}>
            <h2 class="mb-tight border-b border-edge pb-tight text-note text-text-quiet">
              {say(lang(), "results_open_approval")}
            </h2>
            <ul>
              <For each={page().cards} keyed={(group) => group.first.id}>
                {(group) => (
                  <li class="border-b border-l-2 border-b-edge border-l-alert">
                    <button
                      type="button"
                      data-control=""
                      data-result={`approval-${group().first.id}`}
                      class="flex w-full min-w-0 flex-col gap-tight px-tight py-snug text-left text-note transition-colors ease-leave hover:wash hover:ease-arrive"
                      onClick={(event) => {
                        target.set({ id: group().first.id, opener: event.currentTarget });
                      }}
                    >
                      <span class="line-clamp-2 wrap-anywhere text-body text-text">
                        {group().first.action_desc}
                      </span>
                      <span class="flex flex-wrap items-center gap-x-base gap-y-tight wrap-anywhere text-text-quiet">
                        <span class="text-alert">{say(lang(), "results_open_approval")}</span>
                        <span>{group().first.actor}</span>
                        <span>
                          {fill(say(lang(), "results_requested"), {
                            age: ago(lang(), group().first.created, u.now()),
                          })}
                        </span>
                        <Show when={group().items.length > 1}>
                          <span>
                            {fill(say(lang(), "wait_same"), { n: String(group().items.length) })}
                          </span>
                        </Show>
                        <Show when={group().first.tainted}>
                          <span>{say(lang(), "wait_tainted")}</span>
                        </Show>
                      </span>
                    </button>
                  </li>
                )}
              </For>
            </ul>
          </section>
        </Show>
        <Show when={page().runs.length > 0 || (page().cards.length === 0 && !page().loading)}>
          <Look {...resultsLookOf(bands(), lang(), u.now())} />
        </Show>
      </div>
      <Show when={page().more > 0}>
        <div class="mt-snug">
          <Button
            label={fill(say(lang(), "results_more"), { n: String(page().more) })}
            onPress={expand}
          />
        </div>
      </Show>
    </div>
  );
}
