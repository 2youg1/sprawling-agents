// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, createSignal, flush, For, Show } from "solid-js";
import { fill, say } from "../../core/lang";
import { FIRST, bandsOf, resultPage, resultsOf, type ResultTab } from "../../core/results";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import Button from "../parts/button.solid";
import Segmented from "../parts/segmented.solid";
import type { Choice, SegmentedProps } from "../parts/segmented";
import { resultsLookOf } from "./results";
import Look from "./results.look.solid";
import "./results.solid.css";

function ResultFilter(props: SegmentedProps<ResultTab>) {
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
  const groups = createMemo(() => resultsOf(runs(), limit()));
  const listed = createMemo(() => groups().reduce((sum, group) => sum + group.total, 0));
  const tabs = createMemo<readonly Choice<ResultTab>[]>(() => [
    {
      value: "all",
      label: fill(say(lang(), "results_tab"), {
        name: say(lang(), "results_all"),
        n: String(listed()),
      }),
    },
    ...groups()
      .filter(
        (group) =>
          (group.outcome !== "ended" && group.outcome !== "interrupted") ||
          group.total > 0 ||
          tab() === group.outcome,
      )
      .map((group) => ({
        value: group.outcome,
        label: fill(say(lang(), "results_tab"), {
          name: say(lang(), `results_${group.outcome}`),
          n: String(group.total),
        }),
      })),
  ]);
  const page = createMemo(() => resultPage(groups(), tab()));
  const bands = createMemo(() => bandsOf(page().runs, u.now()));
  let list: HTMLDivElement | undefined;
  function pick(next: ResultTab): void {
    if (next === tab()) return;
    setTab(next);
    setLimit(FIRST);
  }
  function expand(): void {
    const seen = new Set(page().runs.map((run) => String(run.run)));
    setLimit((last) => last + FIRST);
    queueMicrotask(() => {
      flush();
      const links = list?.querySelectorAll<HTMLAnchorElement>("a[data-result]") ?? [];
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
          rest: String(runs().length - listed()),
        })}
      </p>
      <ResultFilter
        label={say(lang(), "results_which")}
        options={tabs()}
        held={tab()}
        onPick={pick}
      />
      <p class="mt-snug text-note text-text-quiet" role="status">
        {fill(say(lang(), "results_shown"), {
          shown: String(page().runs.length),
          total: String(page().total),
        })}
      </p>
      <div
        class="mt-wide"
        ref={(node) => {
          list = node;
        }}
      >
        <Look {...resultsLookOf(bands(), lang(), u.now())} />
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
