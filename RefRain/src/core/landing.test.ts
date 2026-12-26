// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { dispatch, steer } from "./commands";
import { landingOf, sentFrom } from "./landing";
import type { CommandReceipt } from "./socket";
import { Address, RunId, Seq, type IdemKey } from "../wire";

const SHOP = Address.make("shop");
const OURS = RunId.make("00000000-0000-4000-8000-000000000002");
const OTHER = RunId.make("00000000-0000-4000-8000-000000000003");

function issue() {
  const request = dispatch({
    addr: SHOP,
    task: "add a test to price",
    goal: "",
    effort: null,
    policy: { mode: "chat", write: "full", admit: "standing", landing: "ordinary" },
  });
  const sent = sentFrom(request);
  expect(sent).not.toBeNull();
  return sent;
}

describe("where a dispatch landed", () => {
  test("two identical tasks can start in either order without sharing a link", () => {
    const sent = issue();
    const another = issue();
    if (sent === null || another === null) return;
    const receipts = new Map<IdemKey, CommandReceipt>();
    const other = { run: OTHER, addr: Address.make("shop/second") };
    const ours = { run: OURS, addr: Address.make("shop/work/first") };
    receipts.set(another.key, { kind: "accepted", opening: { ...other, seq: Seq.make(10) } });
    expect(landingOf(sent, receipts, null)).toEqual({ kind: "pending" });
    receipts.set(sent.key, { kind: "accepted" });
    expect(landingOf(sent, receipts, null)).toEqual({ kind: "pending" });
    receipts.set(sent.key, { kind: "accepted", opening: { ...ours, seq: Seq.make(11) } });
    expect(landingOf(sent, receipts, null)).toEqual({ kind: "elsewhere", ...ours });
    expect(landingOf(another, receipts, null)).toEqual({ kind: "elsewhere", ...other });
    expect(landingOf(sent, receipts, Seq.make(11))).toEqual({ kind: "elsewhere", ...ours });
    expect(landingOf(another, receipts, Seq.make(11))).toEqual({ kind: "pending" });
  });

  test("a receipt cannot put the link outside the original room", () => {
    const sent = issue();
    if (sent === null) return;
    const at = (addr: Address) =>
      landingOf(
        sent,
        new Map([
          [
            sent.key,
            {
              kind: "accepted",
              opening: { run: OURS, addr, seq: Seq.make(1) },
            },
          ],
        ]),
        null,
      );
    expect(at(SHOP)).toEqual({ kind: "here" });
    expect(at(Address.make("shopfront/work"))).toEqual({ kind: "pending" });
    expect(sentFrom(steer(OURS, "add a test to price"))).toBeNull();
  });
});
