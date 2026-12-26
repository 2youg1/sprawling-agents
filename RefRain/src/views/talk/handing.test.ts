// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "../../core/store";

import { createBelief } from "../../core/belief";
import { Address, type AxError } from "../../wire";
import { IDLE, claims, hand, settle } from "./handing";

const WORDS = "add a test for price";

const NO_MODEL: AxError = {
  action: "choose the main model",
  code: "E_CONFIG_INVALID",
  nearby: [],
  recovery: "attach a provider on the settings page and pick a model for this tag",
  retry: "no",
  subject: "no model is chosen for this tag",
};

describe("the words a box handed to the city", () => {
  test("a rejected retry keeps the original condition available to try again", () => {
    const store = createBelief(() => 0);
    const assignment = { addr: Address.make("lab/price"), goal: "the price test passes" };
    const handing = hand(WORDS, get(store.belief), assignment);
    store.refused(NO_MODEL);
    expect(settle(handing, get(store.belief), "").box).toBe(WORDS);
    expect(handing).toMatchObject({ assignment });
  });

  test("a refused line goes back into the empty box", () => {
    const store = createBelief(() => 0);
    const handing = hand(WORDS, get(store.belief));
    store.refused(NO_MODEL);
    expect(settle(handing, get(store.belief), "")).toEqual({ handing: IDLE, box: WORDS });
  });
});

describe("which refusal the conversation draws itself", () => {
  test("a conversation still waiting claims the refusal that settles its words", () => {
    const store = createBelief(() => 0);
    const handing = hand(WORDS, get(store.belief));
    store.refused(NO_MODEL);
    const now = get(store.belief);
    expect(claims({ kind: "waiting", handing }, now.refusal ?? NO_MODEL, now)).toBe(true);
  });
});
