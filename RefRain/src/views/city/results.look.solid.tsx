// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { For, Match, Show, Switch } from "solid-js";
import Glyph from "../parts/glyph.solid";
import { OUTCOME_GLYPH, OUTCOME_INK } from "../shared/outcome";
import Produced from "../talk/produced.solid";
import type { ResultRowLook, ResultsLook } from "./results";

function Row(props: { readonly row: ResultRowLook }) {
  const outcome = () => props.row.outcome;
  const tail = () => props.row.tail;
  const produced = () => {
    const last = tail();
    return last.kind === "produced" ? last : null;
  };
  const words = () => {
    const last = tail();
    return last.kind === "asks" || last.kind === "stopped" ? last : null;
  };
  return (
    <li
      class={[
        "border-b border-l-2 border-b-edge",
        outcome() === "waiting" ? "border-l-alert" : "border-l-transparent",
      ]}
    >
      <a
        data-result={props.row.key}
        href={props.row.wire.href}
        class="flex min-w-0 flex-col gap-tight px-tight py-snug text-note transition-colors ease-leave hover:wash hover:ease-arrive"
      >
        <span class="line-clamp-2 wrap-anywhere text-body text-text">{props.row.title}</span>
        <span class="flex flex-wrap items-center gap-x-base gap-y-tight wrap-anywhere text-text-quiet">
          <Show when={outcome()}>
            {(kind) => (
              <span class={["inline-flex items-center gap-tight", OUTCOME_INK[kind()]]}>
                <Glyph name={OUTCOME_GLYPH[kind()]} size="sm" />
                {props.row.status}
              </span>
            )}
          </Show>
          <span class="font-mono">{props.row.at}</span>
          <span class="min-w-0 font-mono">{props.row.addr}</span>
          <Switch>
            <Match when={produced()}>
              {(made) => (
                <>
                  <Produced range={props.row.range} />
                  <Show when={made().pr !== null}>
                    <span class="min-w-0">{made().pr}</span>
                  </Show>
                </>
              )}
            </Match>
            <Match when={words()}>
              {(detail) => (
                <span class={["line-clamp-2 min-w-0", detail().kind === "asks" && "text-text"]}>
                  {detail().text}
                </span>
              )}
            </Match>
          </Switch>
        </span>
        <Show when={props.row.verification}>
          {(line) => (
            <span
              data-verification=""
              class="flex min-w-0 flex-wrap items-center gap-x-base gap-y-tight wrap-anywhere text-text-quiet"
            >
              <span class={line().alert ? "text-alert" : "text-text"}>{line().label}</span>
              <Show when={line().note}>{(note) => <span>{note()}</span>}</Show>
            </span>
          )}
        </Show>
      </a>
    </li>
  );
}

export default function ResultsLookView(look: ResultsLook) {
  return (
    <div class="flex flex-col gap-wide">
      <Show when={look.none !== null}>
        <p class="text-note text-text-faint">{look.none}</p>
      </Show>
      <For each={look.bands} keyed={(band) => band.key}>
        {(band) => (
          <section aria-label={band().heading}>
            <h2 class="mb-tight flex items-center gap-base border-b border-edge pb-tight text-note text-text-quiet">
              {band().heading}
              <span class="text-text-faint">{band().count}</span>
            </h2>
            <ul>
              <For each={band().rows} keyed={(row) => row.key}>
                {(row) => <Row row={row()} />}
              </For>
            </ul>
          </section>
        )}
      </For>
    </div>
  );
}
