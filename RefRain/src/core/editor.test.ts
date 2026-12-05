// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { reachOf } from "./editor";

describe("reachOf", () => {
  const at = { editor: "vscode", folder: "/srv/city", path: "shop/main.rs", line: 42 } as const;

  test("links a line of the worktree's own text and copies a line of a past version", () => {
    expect([reachOf(at, "current"), reachOf(at, "past")]).toEqual([
      { kind: "link", href: "vscode://file/srv/city/shop/main.rs:42:1" },
      { kind: "copy", text: "shop/main.rs:42" },
    ]);
  });
});
