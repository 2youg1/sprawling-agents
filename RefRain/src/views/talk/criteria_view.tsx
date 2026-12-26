// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createEffect, createMemo, Show } from "solid-js";
import { heldIn } from "../../core/belief/rooms";
import { fill, say } from "../../core/lang";
import { find, parse } from "../../core/slash";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import { type criteriaAt, lastCriteria, takesCriteria } from "./criteria";
import type { SpeechTarget } from "./speech";
import Button from "../parts/button.solid";

interface CriteriaProps {
  readonly task: string;
  readonly focus: () => void;
  readonly target: SpeechTarget | undefined;
  readonly draft: ReturnType<typeof criteriaAt>;
}

export default function Criteria(props: CriteriaProps) {
  const u = ui();
  let input: HTMLTextAreaElement | undefined;
  const lang = storeValue(u.lang);
  const policy = storeValue(u.policy);
  const belief = storeValue(u.conn.belief);
  const visible = createMemo(() => {
    if (!takesCriteria(props.target, policy().mode)) return false;
    const parsed = parse(props.task.trim());
    return parsed === null || find(parsed.verb) === undefined;
  });
  const last = createMemo(() => {
    const target = props.target;
    return target === undefined ? null : lastCriteria(heldIn(belief(), target.room));
  });
  const text = storeValue(() => props.draft.text);
  const needsReview = storeValue(() => props.draft.needsReview);
  createEffect(
    () => (visible() ? props.draft : undefined),
    (draft) => {
      if (draft === undefined) return;
      const check = () => {
        draft.review();
      };
      check();
      window.addEventListener("storage", check);
      return () => window.removeEventListener("storage", check);
    },
  );
  const unkept = storeValue(() => props.draft.unkept);
  const cleanupFailed = storeValue(() => props.draft.cleanupFailed);
  function decide(keep: boolean): void {
    props.draft.decide(keep);
    props.focus();
  }
  const label = () => say(lang(), "talk_criteria");
  const goal = () => text().trim();
  return (
    <>
      <Show when={cleanupFailed()}>
        <p role="alert" class="mb-snug text-note text-alert">
          {say(lang(), "talk_criteria_cleanup")}
        </p>
      </Show>
      <Show when={visible()}>
        <div class="mb-snug min-w-0 text-note text-text-quiet">
          <details>
            <summary class="cursor-pointer truncate hover:text-text">
              {goal() === ""
                ? label()
                : fill(say(lang(), "talk_criteria_summary"), { goal: goal() })}
            </summary>
            <div class="mt-tight flex min-w-0 flex-col gap-tight rounded-panel border border-edge-panel p-snug">
              <label>
                {label()}
                <textarea
                  ref={(element) => {
                    input = element;
                  }}
                  rows={2}
                  class="mt-tight block max-h-composer w-full resize-none overflow-y-auto rounded-control border border-edge-input bg-raised px-base py-snug text-body text-text"
                  value={text()}
                  onInput={(event) => props.draft.write(event.currentTarget.value)}
                />
              </label>
              <Show when={goal() === "" ? last() : null}>
                {(last) => (
                  <div>
                    <Button
                      label={say(lang(), "talk_criteria_reuse")}
                      tone="quiet"
                      onPress={() => {
                        props.draft.write(last());
                        input?.focus();
                      }}
                    />
                  </div>
                )}
              </Show>
              <Show when={goal() !== ""} fallback={<p>{say(lang(), "talk_criteria_empty")}</p>}>
                <p>{say(lang(), "talk_criteria_brief")}</p>
                <Show when={props.task.trim() !== ""}>
                  <p class="max-h-composer overflow-y-auto whitespace-pre-wrap wrap-anywhere text-text">
                    {props.task.trim()}
                  </p>
                </Show>
              </Show>
            </div>
          </details>
          <Show when={needsReview()}>
            <div class="mt-tight flex flex-col gap-tight">
              <p
                role="alert"
                class="max-h-composer overflow-y-auto whitespace-pre-wrap wrap-anywhere text-alert"
              >
                {fill(say(lang(), "talk_criteria_changed"), { goal: goal() })}
              </p>
              <div class="flex flex-wrap gap-tight">
                <Button label={say(lang(), "talk_criteria_omit")} onPress={() => decide(false)} />
                <Button label={say(lang(), "talk_criteria_keep")} onPress={() => decide(true)} />
              </div>
            </div>
          </Show>
          <Show when={unkept() && !cleanupFailed()}>
            <p role="status" class="text-alert">
              {say(lang(), "talk_criteria_unkept")}
            </p>
          </Show>
        </div>
      </Show>
    </>
  );
}
