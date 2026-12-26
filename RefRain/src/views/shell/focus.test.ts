// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { MAYOR, toFragment, type View } from "../../core/route";
import { Address, Seq } from "../../wire";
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
