// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { ReleaseAnswer } from "../../wire";
import { lookOf } from "./answer";

const MINE = { version: "0.0.8", released: "2026-09-20" };
const NEWEST = { version: "0.0.9", released: "2026-10-02" };
const INSTALL = "cargo install sprawling --locked";
const BINSTALL = "cargo binstall sprawling --locked";
const CARGO = [INSTALL, BINSTALL];

const behind = (alternatives: readonly string[], command?: string): ReleaseAnswer => ({
  stands: {
    mine: MINE,
    newest: NEWEST,
    registries: [{ registry: "crates_io", reading: { read: { newest: NEWEST } } }],
    update: {
      alternatives: [...alternatives],
      channel: alternatives.length > 0 ? "cargo_or_binstall" : "npm",
      ...(command === undefined ? {} : { command }),
    },
    verdict: "behind",
  },
});

function picks(): {
  readonly picked: (string | null)[];
  readonly choose: (command: string | null) => void;
} {
  const picked: (string | null)[] = [];
  return { picked, choose: (command) => picked.push(command) };
}

describe("the update command", () => {
  test("two possible installers show no command until one is picked", () => {
    const hands = picks();
    const unpicked = lookOf(behind(CARGO), "en", null, hands);
    expect([
      unpicked.update?.command,
      unpicked.update?.choice?.wire.value,
      unpicked.update?.choice?.commands,
    ]).toEqual([undefined, "", CARGO]);
    unpicked.update?.choice?.wire.onchange({ currentTarget: { value: BINSTALL } });
    expect(hands.picked).toEqual([BINSTALL]);
    const picked = lookOf(behind(CARGO), "en", BINSTALL, hands);
    expect([picked.update?.command, picked.update?.choice?.wire.value]).toEqual([
      BINSTALL,
      BINSTALL,
    ]);
  });
});

describe("where this binary stands", () => {
  test("a refusal draws only the refusal and what to do", () => {
    const refused: ReleaseAnswer = {
      refused: {
        refusal: {
          action: "read",
          code: "E_MODEL_UNCHOSEN",
          nearby: [],
          recovery: "check the network",
          retry: "no",
          subject: "npm",
        },
      },
    };
    const look = lookOf(refused, "en", null, picks());
    expect([look.refused?.recovery, look.statements, look.registries, look.update]).toEqual([
      "check the network",
      [],
      [],
      undefined,
    ]);
  });
});
