// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { GitOid, type Answer } from "../wire";
import { readAnswer, samePatch } from "./answered";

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
