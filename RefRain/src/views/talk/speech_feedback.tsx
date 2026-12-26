// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, For, Match, Show, Switch } from "solid-js";
import { fill, say } from "../../core/lang";
import type { Key, Lang } from "../../core/lang";
import { DiagnosticView } from "../diagnostic_view";
import Button from "../parts/button.solid";
import { failedLook } from "./refused";
import type { SpeechResult, SpeechState } from "./speech";

const failureWords: Readonly<Partial<Record<SpeechResult, Key>>> = {
  "image-unavailable": "talk_attachment_image_unavailable",
  "image-failed": "talk_attachment_image_failed",
  offline: "talk_attachment_offline",
};

export interface SpeechFeedbackProps {
  readonly state: SpeechState;
  readonly problem: SpeechResult | null;
  readonly lang: Lang;
  readonly recheck: () => void;
  readonly onDraft?: ((text: string) => void) | undefined;
}

function Original(props: { readonly lang: Lang; readonly words: string; readonly goal: string }) {
  return (
    <div class="whitespace-pre-wrap wrap-anywhere">
      <p>{props.words}</p>
      <Show when={props.goal !== ""}>
        <p>{fill(say(props.lang, "talk_criteria_summary"), { goal: props.goal })}</p>
      </Show>
    </div>
  );
}

export function SpeechFeedback(props: SpeechFeedbackProps) {
  const failures = () => ("failures" in props.state ? props.state.failures : undefined);
  const awaiting = () => {
    if (props.state.kind !== "unknown") return;
    const { command, words } = props.state.flight;
    return { words, goal: "dispatch" in command ? command.dispatch.goal : "" };
  };
  const problem = () => (props.problem === null ? undefined : failureWords[props.problem]);
  return (
    <>
      <Show when={failures()}>
        {(rejected) => (
          <div class="max-h-composer overflow-y-auto">
            <For each={rejected()}>
              {(notice) => {
                const card = createMemo(() =>
                  failedLook(props.lang, say(props.lang, "talk_failed_refused"), notice.error, {
                    settings: "decided",
                    onRetry: undefined,
                  }),
                );
                return (
                  <div
                    class="mb-snug flex flex-col gap-tight rounded-panel border border-edge-panel p-snug"
                    role="alert"
                  >
                    <p class="text-text">{card().head}</p>
                    <details>
                      <summary class="cursor-pointer">
                        {say(props.lang, "talk_refused_original")}
                      </summary>
                      <Original lang={props.lang} words={notice.words} goal={notice.goal} />
                    </details>
                    <For each={card().lines}>
                      {(line) => <p class="text-text-quiet">{line.text}</p>}
                    </For>
                    <For each={card().ways}>
                      {(way) => (
                        <Show when={way.kind === "link" ? way : undefined}>
                          {(link) => (
                            <a class="text-text underline" href={link().href}>
                              {link().text}
                            </a>
                          )}
                        </Show>
                      )}
                    </For>
                    <DiagnosticView
                      error={notice.error}
                      lang={props.lang}
                      onDraft={props.onDraft}
                    />
                  </div>
                );
              }}
            </For>
          </div>
        )}
      </Show>
      <Show when={"tabOnly" in props.state && props.state.tabOnly}>
        <p role="alert" class="text-alert">
          {say(props.lang, "talk_check_tab_only")}
        </p>
      </Show>
      <Switch>
        <Match when={props.state.kind === "pending" || props.state.kind === "preparing"}>
          <p role="status">{say(props.lang, "talk_delivery_pending")}</p>
        </Match>
        <Match when={awaiting()}>
          {(message) => (
            <>
              <div class="max-h-composer overflow-y-auto">
                <p role="status">{say(props.lang, "talk_check_message")}</p>
                <Original lang={props.lang} words={message().words} goal={message().goal} />
              </div>
              <Button
                label={say(props.lang, "talk_recheck_receipt")}
                tone="quiet"
                glyph="search"
                onPress={props.recheck}
              />
            </>
          )}
        </Match>
        <Match when={problem()}>{(key) => <p role="status">{say(props.lang, key())}</p>}</Match>
      </Switch>
    </>
  );
}
