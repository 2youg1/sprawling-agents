// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { MAYOR, toFragment, type View } from "../../core/route";
import { Address, RunId, Seq } from "../../wire";
import { composerArrival } from "./focus";

const source: View = { kind: "welcome", step: "mcp" };
const target: View = { kind: "talk", address: MAYOR };

test("the guide requests keyboard focus for just its next conversation", () => {
  const bar = { hash: toFragment(source) };
  const other = { hash: bar.hash };
  expect(composerArrival.take(bar, source, target)).toBe(false);
  composerArrival.request(bar, target);
  bar.hash = toFragment(target);
  expect(composerArrival.take(other, source, target)).toBe(false);
  expect(composerArrival.take(bar, source, target)).toBe(true);
  expect(composerArrival.take(bar, source, target)).toBe(false);
});

test("a different source, route, room or historical session cancels a focus request", () => {
  const bar = { hash: toFragment(source) };
  const unrelated: readonly [View, View][] = [
    [{ kind: "welcome", step: "texts" }, target],
    [source, { kind: "city" }],
    [source, { kind: "talk", address: Address.make("docs/worker") }],
    [source, { kind: "talk", address: MAYOR, session: Seq.make(9) }],
  ];
  for (const [from, to] of unrelated) {
    composerArrival.request(bar, target);
    expect(composerArrival.take(bar, from, to)).toBe(false);
    expect(composerArrival.take(bar, source, target)).toBe(false);
  }
});

test("a prepared draft focuses the destination only when leaving the original run", () => {
  const origin: View = { kind: "run", run: RunId.make("11111111-1111-4111-8111-111111111111") };
  const other: View = { kind: "run", run: RunId.make("22222222-2222-4222-8222-222222222222") };
  const room: View = { kind: "talk", address: Address.make("docs/worker") };
  const bar = { hash: toFragment(origin) };
  composerArrival.request(bar, room);
  expect(composerArrival.take(bar, other, room)).toBe(false);
  expect(composerArrival.take(bar, origin, room)).toBe(false);
  composerArrival.request(bar, room);
  expect(composerArrival.take(bar, origin, room)).toBe(true);
});
