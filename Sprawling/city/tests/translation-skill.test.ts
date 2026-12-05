// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmdirSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const check = join(import.meta.dir, "../skills/translation/check.ts");

function run(...args: string[]) {
  return Bun.spawnSync([process.execPath, check, ...args]);
}

test("counts expected segments and reports placeholders without rejecting kept source text", () => {
  const workspace = mkdtempSync(join(tmpdir(), "translation skill "));
  const translated = join(workspace, "translated");
  const first = join(translated, "seg-001-zh.txt");
  const second = join(translated, "seg-intro-zh.txt");
  mkdirSync(translated);
  writeFileSync(first, "保留原文。\r\n待翻\r\nTODO\r\n");
  try {
    const missing = run(workspace, "seg-001", "seg-intro");
    expect(missing.exitCode).toBe(1);
    expect(missing.stdout.toString()).toContain("1/2");
    expect(missing.stderr.toString()).toContain("seg-001-zh.txt:2:");
    expect(missing.stderr.toString()).toContain("seg-001-zh.txt:3:");
    expect(missing.stderr.toString()).toContain("seg-intro-zh.txt");

    writeFileSync(second, "\u3000\n");
    const empty = run(workspace, "seg-001", "seg-intro");
    expect(empty.exitCode).toBe(1);
    expect(empty.stderr.toString()).toContain("empty translation");

    writeFileSync(second, "继续。\n");
    const complete = run(workspace, "seg-001", "seg-intro");
    expect(complete.exitCode).toBe(0);
    expect(complete.stdout.toString()).toContain("2/2");
  } finally {
    unlinkSync(first);
    if (existsSync(second)) {
      unlinkSync(second);
    }
    rmdirSync(translated);
    rmdirSync(workspace);
  }
});

test("rejects an empty plan, duplicate IDs, and path-shaped IDs as usage errors", () => {
  for (const args of [[], ["seg-1", "seg-1"], ["../seg-1"]]) {
    const result = run("workspace", ...args);
    expect(result.exitCode).toBe(2);
    expect(result.stderr.toString()).toContain("Usage:");
  }
});
