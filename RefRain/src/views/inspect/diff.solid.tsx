// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createMemo, createSignal, Match, Show, Switch } from "solid-js";
import { readAnswer, sameEndpoints, samePatch } from "../../core/answered";
import { say } from "../../core/lang";
import { storeValue } from "../../core/solid_store";
import { ui } from "../../ui";
import type { Address, Call, RoundsAnswer } from "../../wire";
import { shortOid, type CodeLine } from "../changes";
import { bracketOf, checkpointGap } from "../checkpoints";
import Unanswered from "../parts/unanswered.solid";
import Crumb from "./crumb.solid";
import Patch from "./patch.solid";

export interface DiffProps {
  readonly call: Call;
  readonly rounds: RoundsAnswer;
  readonly frozen: boolean;
  readonly talk: Address;
}

const WAITING = "…";
const BETWEEN_COMMITS = " ← ";

export default function Diff(props: DiffProps) {
  const u = ui();
  const lang = storeValue(u.lang);
  const path = createMemo(() => {
    const render = props.call.render;
    const located =
      render !== null && render !== undefined && typeof render === "object"
        ? render.diff.locations[0]
        : undefined;
    return located ?? props.call.subject ?? "";
  });
  const bracket = createMemo(() => bracketOf(props.rounds, props.call.at));
  const question = createMemo(() => {
    const { base, head } = bracket();
    return base === null || head === null || base === head || path() === ""
      ? null
      : { hunks: { oid_a: base, oid_b: head, path: path() } };
  });
  const patchAnswer = storeValue(() => {
    const asked = question();
    return asked === null ? undefined : u.conn.asking.ask(asked);
  });
  const read = createMemo(() =>
    readAnswer(patchAnswer(), (held) => {
      const asked = question();
      return asked !== null && "hunks" in held && samePatch(asked.hunks, held.hunks)
        ? held.hunks
        : undefined;
    }),
  );
  const since = createMemo(() => {
    const asked = question();
    return asked === null ? null : { changes: { base: asked.hunks.oid_b, head: null } };
  });
  const sinceAnswer = storeValue(() => {
    const query = since();
    return query === null ? undefined : u.conn.asking.ask(query);
  });
  const shown = () => {
    const query = since();
    const answer = sinceAnswer();
    return query !== null &&
      read().kind === "held" &&
      answer !== undefined &&
      "changes" in answer &&
      sameEndpoints(query.changes, answer.changes) &&
      !answer.changes.files.some((file) => file.path === path())
      ? "current"
      : "past";
  };
  const [cursor, setCursor] = createSignal<CodeLine | null>(null);
  const line = () => {
    const chosen = cursor();
    return chosen === null ? 1 : ((chosen.kind === "removed" ? chosen.old : chosen.new) ?? 1);
  };
  const commitPair = () => {
    const { base, head } = bracket();
    return base === null || head === null ? undefined : { base, head };
  };
  const missing = () => {
    const { base, head } = bracket();
    if (path() === "") return "run_patch_path_unknown";
    if (base !== null && base === head) return "run_no_changes";
    if (base !== null && !props.frozen) return "run_patch_needs_checkpoint";
    return checkpointGap(props.rounds);
  };
  const denied = () => {
    const asked = question();
    const answer = read();
    return asked !== null && answer.kind === "unavailable" ? { ...answer, asked } : undefined;
  };
  const held = () => {
    const answer = read();
    return answer.kind === "held" ? answer.value : undefined;
  };

  return (
    <div class="flex min-h-0 flex-1 flex-col">
      <Show when={path() !== ""}>
        <Crumb path={path()} line={line()} shown={shown()}>
          <Show when={commitPair()}>
            {(pair) => (
              <span class="font-mono">
                {shortOid(pair().head)}
                {BETWEEN_COMMITS}
                {shortOid(pair().base)}
              </span>
            )}
          </Show>
        </Crumb>
      </Show>
      <div class="min-h-0 flex-1 overflow-auto bg-page">
        <Switch fallback={<p class="px-wide py-snug text-note text-text-faint">{WAITING}</p>}>
          <Match when={question() === null}>
            <p class="px-wide py-snug text-note text-text-faint">{say(lang(), missing())}</p>
          </Match>
          <Match when={denied()}>
            {(lost) => (
              <div class="px-wide py-snug">
                <Unanswered {...lost()} />
              </div>
            )}
          </Match>
          <Match when={held()}>
            {(patch) => (
              <Patch
                patch={patch()}
                talk={props.talk}
                cursor={cursor()?.number ?? null}
                onCursor={setCursor}
              />
            )}
          </Match>
        </Switch>
      </div>
    </div>
  );
}
