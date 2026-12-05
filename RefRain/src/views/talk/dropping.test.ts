// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { keep } from "./dropping";

function breakingOff(): () => void {
  const held = globalThis.fetch;
  const body = new ReadableStream({
    start(controller) {
      controller.error(new Error("the link closed"));
    },
  });
  const answer = (): Promise<Response> => Promise.resolve(new Response(body, { status: 200 }));
  globalThis.fetch = Object.assign(answer, { preconnect: held.preconnect });
  return () => {
    globalThis.fetch = held;
  };
}

describe("a file sent to the city", () => {
  test("an answer that broke off is a refusal, not a lost file", async () => {
    const restore = breakingOff();
    const kept = await keep("http://localhost:7000", null, new File(["x"], "notes.md"));
    restore();
    expect(kept).toEqual({ kind: "refused", name: "notes.md", said: "" });
  });
});
