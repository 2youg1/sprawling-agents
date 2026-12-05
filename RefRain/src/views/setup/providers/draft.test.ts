// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { freshDraft, tuningOf } from "./draft";

Object.defineProperty(navigator, "language", { value: "en", configurable: true });

describe("an untouched endpoint form", () => {
  test("attaches with the city's own tuning", () => {
    const { timeoutMs, requestMaxRetries, streamIdleTimeoutMs } = tuningOf(freshDraft());
    expect({ timeoutMs, requestMaxRetries, streamIdleTimeoutMs }).toEqual({
      timeoutMs: null,
      requestMaxRetries: null,
      streamIdleTimeoutMs: null,
    });
  });
});
