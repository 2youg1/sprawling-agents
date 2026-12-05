// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { say } from "../../core/lang";
import { lookOf, presser } from "./copy";
import type { Board, Copied, Hands } from "./copy";

function board() {
  const writes: { text: string; land: () => void; refuse: (e: Error) => void }[] = [];
  const clip: Board = {
    writeText: (text) =>
      new Promise<void>((land, refuse) => {
        writes.push({ text, land, refuse });
      }),
  };
  return { clip, writes };
}

function clock() {
  const waits: { run: () => void; ms: number; live: boolean }[] = [];
  const later: Hands["later"] = (run, ms) => {
    const wait = { run, ms, live: true };
    waits.push(wait);
    return () => {
      wait.live = false;
    };
  };
  const fire = (): void => {
    for (const wait of waits.splice(0)) if (wait.live) wait.run();
  };
  return { later, waits, fire };
}

const settle = (): Promise<void> => new Promise((done) => setTimeout(done, 0));

function rig(clip: Board | undefined) {
  const shown: Copied[] = [];
  const time = clock();
  const press = presser({ board: () => clip, later: time.later, show: (now) => shown.push(now) });
  return { shown, time, press };
}

describe("a copy key's receipt", () => {
  test("a slow first write that lands after a second press is dropped", async () => {
    const { clip, writes } = board();
    const { shown, press } = rig(clip);
    press("first");
    press("second");
    writes[1]?.land();
    await settle();
    writes[0]?.refuse(new Error("late"));
    await settle();
    expect(shown).toEqual([{ kind: "copied" }]);
  });
});

describe("what a look of the copy key is given", () => {
  const press = (): void => undefined;

  test("a bare key names itself for a screen reader, and a refusal replaces the note with the reason", () => {
    const refused: Copied = { kind: "refused", why: { kind: "absent" } };
    const look = lookOf(
      { text: () => "a whole file", note: "the file", form: "bare" },
      refused,
      "en",
      press,
    );
    expect(look.key["aria-label"]).toBe(say("en", "copy_refused"));
    expect(look.note).toBe(say("en", "copy_no_clipboard"));
    expect(look.said).toBe(say("en", "copy_refused"));
    expect(look.refused).toBe(true);
  });
});
