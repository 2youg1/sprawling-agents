// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { EMPTY, encode } from "./draft";
import { readFragment } from "./fragment";

describe("a pasted mcpServers block", () => {
  test("reads a url without a stated type as http, and keeps its headers", () => {
    expect(
      readFragment(
        '{"mcpServers":{"apps":{"url":"https://example.test/mcp","headers":{"X-Key":"k"}}}}',
      ),
    ).toEqual({
      kind: "servers",
      drafts: [
        {
          label: "apps",
          transport: "http",
          command: "",
          env: [],
          url: "https://example.test/mcp",
          headers: [{ name: "X-Key", value: "k" }],
        },
      ],
    });
  });
});

describe("what the wire carries", () => {
  test("a label is present, spellable and free before anything else is judged", () => {
    expect(encode(EMPTY, [])).toEqual({ kind: "blocked", blocker: "label_missing" });
    expect(encode({ ...EMPTY, label: "My_Server" }, [])).toEqual({
      kind: "blocked",
      blocker: "label_grammar",
    });
    expect(encode({ ...EMPTY, label: "docs" }, ["docs"])).toEqual({
      kind: "blocked",
      blocker: "label_taken",
    });
    expect(encode({ ...EMPTY, label: "docs" }, [])).toEqual({
      kind: "blocked",
      blocker: "command_missing",
    });
  });
});
