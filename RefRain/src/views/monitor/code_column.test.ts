// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Seq } from "../../wire";
import { lookOf, steerOf } from "./code_column";
import type { Hunk, Touched } from "./trace";

const hunk: Hunk = {
  lines: [
    { sign: "kept", old: 4, new: 4, text: "fn main() {" },
    { sign: "removed", old: 5, new: null, text: "    old();" },
    { sign: "added", old: null, new: 5, text: "    new();" },
  ],
};

const file: Touched = { path: "src/main.rs", how: "modified", at: Seq.make(7), hunks: [hunk] };

const NONE = { editor: "none", folder: "" } as const;

function sent(): {
  readonly drafts: string[];
  readonly steers: string[];
  readonly hands: { draft: (text: string) => void; steer: (text: string) => void };
} {
  const drafts: string[] = [];
  const steers: string[] = [];
  return {
    drafts,
    steers,
    hands: {
      draft: (text) => drafts.push(text),
      steer: (text) => steers.push(text),
    },
  };
}

describe("the actions a hunk offers", () => {
  test("a live run offers comment and revert, and opening only where an editor answers a link", () => {
    const { hands } = sent();
    const bare = lookOf({ files: [file], live: true, editor: NONE }, "en", hands);
    expect(bare.files[0]?.hunks[0]?.actions.map((action) => action.key)).toEqual([
      "comment",
      "revert",
    ]);
    const opened = lookOf(
      { files: [file], live: true, editor: { editor: "vscode", folder: "C:/city" } },
      "en",
      hands,
    );
    const open = opened.files[0]?.hunks[0]?.actions.at(-1);
    expect(open?.kind).toBe("open");
    expect(open?.kind === "open" ? open.wire.href : "").toContain("src/main.rs:4");
  });
});

describe("the revert steer", () => {
  test("every slot is filled, the fences included", () => {
    for (const lang of ["en", "zh"] as const) {
      const steer = steerOf("mon_revert_steer", lang, file.path, hunk);
      expect(steer).not.toMatch(/\{(path|line|now|was|fence)\}/);
      expect(steer).toContain("```\nfn main() {\n    new();\n```");
      expect(steer).toContain("```\nfn main() {\n    old();\n```");
    }
  });
});
