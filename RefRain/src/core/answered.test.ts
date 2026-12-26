// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { GitOid, Locator, RunId, Seq, type Answer } from "../wire";
import { readAnswer, sameEvidencePage, samePatch } from "./answered";

const document = (answer: Answer) => ("document" in answer ? answer.document : undefined);

describe("readAnswer", () => {
  test("names the variant that arrived in a slot that asked for another", () => {
    expect(readAnswer({ run: null }, document)).toEqual({
      kind: "unavailable",
      query: "run",
      reason: null,
    });
  });
});

test("a patch belongs to one path and one ordered pair of commits", () => {
  const a = GitOid.make("a".repeat(40));
  const b = GitOid.make("b".repeat(40));
  const requested = { oid_a: a, oid_b: b, path: "docs/guide.md" };
  expect(samePatch(requested, requested)).toBe(true);
  expect(samePatch(requested, { ...requested, path: "guide.md" })).toBe(false);
  expect(samePatch(requested, { ...requested, oid_a: b })).toBe(false);
  expect(samePatch(requested, { ...requested, oid_b: a })).toBe(false);
});

test("evidence matches the requested page, including an empty one", () => {
  const run = RunId.make("00000000-0000-4000-8000-000000000042");
  const before = Seq.make(20);
  const page = { run, before, earlier: Seq.make(7), items: [] };
  const shot = (at: number) => ({
    at: Seq.make(at),
    kind: "screenshot" as const,
    locator: Locator.make("shop/guide/.evidence/test.png"),
  });
  expect(sameEvidencePage(run, before, page)).toBe(true);
  expect(sameEvidencePage(run, null, { run, items: [] })).toBe(true);
  expect(sameEvidencePage(run, null, page)).toBe(false);
  expect(sameEvidencePage(run, before, { ...page, items: [shot(7), shot(18)] })).toBe(true);
  for (const invalid of [
    { ...page, run: RunId.make("00000000-0000-4000-8000-000000000043") },
    { ...page, before: null },
    { ...page, before: Seq.make(21) },
    { ...page, earlier: before },
    { ...page, earlier: Seq.make(0) },
    { ...page, items: [shot(6)] },
    { ...page, items: [shot(20)] },
    { ...page, items: [shot(19), shot(14)] },
    { ...page, items: [shot(14), shot(14)] },
  ])
    expect(sameEvidencePage(run, before, invalid)).toBe(false);
});
