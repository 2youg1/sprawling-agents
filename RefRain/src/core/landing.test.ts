// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import type { RunBelief } from "./belief";
import { landingOf, sentFrom } from "./landing";
import { Address, RunId, Seq, TimeMs } from "../wire";

const SHOP = Address.make("shop");
const EARLIER = RunId.make("00000000-0000-4000-8000-000000000001");
const OURS = RunId.make("00000000-0000-4000-8000-000000000002");
const OTHER = RunId.make("00000000-0000-4000-8000-000000000003");
const TASK = "add a test to price";

function run(id: RunId, addr: string, task: string, at: number): RunBelief {
  return {
    run: id,
    addr: Address.make(addr),
    started: TimeMs.make(at),
    task,
    goal: null,
    lastSeq: Seq.make(at),
    doing: { kind: "thinking" },
    model: null,
    pr: null,
    ask: null,
    local: false,
    saying: "",
    thinking: "",
  };
}

describe("where a dispatch landed", () => {
  const before = { [EARLIER]: run(EARLIER, "shop/older", TASK, 1) };
  const sent = sentFrom(SHOP, TASK, before);

  test("of two new matching runs the first to start is the one sent", () => {
    const after = {
      ...before,
      [OTHER]: run(OTHER, "shop/second", TASK, 9),
      [OURS]: run(OURS, "shop/first", TASK, 6),
    };
    expect(landingOf(sent, after)).toEqual({
      kind: "elsewhere",
      run: OURS,
      addr: Address.make("shop/first"),
    });
  });
});
