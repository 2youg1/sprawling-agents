// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { normalisedFrom } from "./probed";
import type { Probed, Sent } from "./probed";

describe("the URL the city calls, under the box", () => {
  const ROOT = "https://api.deepseek.com";
  const ANTHROPIC = "https://api.deepseek.com/anthropic/v1";

  function answer(baseUrl: string): Probed {
    return { name: "deepseek", baseUrl, models: [], facts: [], reach: null, failure: null };
  }

  test("a second probe does not act on the answer that stood when it left, nor on another endpoint's", () => {
    const standing = answer(ANTHROPIC);
    const pending: Sent = { id: "deepseek", baseUrl: ROOT, wireApi: "chat", before: standing };
    const now = { baseUrl: ROOT, wireApi: "chat" } as const;
    const elsewhere: Probed = { ...answer(`${ROOT}/v1`), name: "openai" };
    expect([
      normalisedFrom(standing, pending, now),
      normalisedFrom(elsewhere, pending, now),
      normalisedFrom(answer(`${ROOT}/v1`), pending, now),
    ]).toEqual([null, null, `${ROOT}/v1`]);
  });
});
