// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import {
  decodeWorkspaceText,
  encodeWorkspaceChanges,
  proposalBlock,
  workspaceDraftBytes,
  workspaceLineBytes,
} from "./workspace_text";

describe("registered workspace text", () => {
  test("keeps a UTF-8 BOM and untouched mixed line endings", () => {
    const encoder = new TextEncoder();
    const original = encoder.encode("\uFEFF甲\r\n乙\n丙\r丁");
    const baseline = decodeWorkspaceText("base", original);
    expect(baseline?.editor).toBe("甲\n乙\n丙\n丁");
    if (baseline === null) return;
    const changes = [{ from: 2, to: 3, insert: "戊\n己" }];
    const edited = encodeWorkspaceChanges(original, baseline, changes);
    expect(edited).toEqual(encoder.encode("\uFEFF甲\r\n戊\r\n己\n丙\r丁"));
    expect(workspaceDraftBytes(original.length, baseline, changes)).toBe(edited.length);
    expect(workspaceLineBytes("甲😀", baseline.encoding)).toBe(7);
  });
});

describe("registered proposal baseline", () => {
  const proposal = {
    workspace: "w",
    file: "f",
    version: "base",
    label: "research.md",
    from: 0,
    to: 2,
    quote: "😀",
    replacement: "甲",
  };

  test("refuses a changed version, a changed quote, or a range split within an encoded character", () => {
    const baseline = decodeWorkspaceText("base", new TextEncoder().encode("😀 title"));
    expect(proposalBlock({ ...proposal, version: "other" }, baseline, [])).toEqual("version");
    expect(proposalBlock({ ...proposal, quote: "unrelated" }, baseline, [])).toEqual("invalid");
    expect(proposalBlock({ ...proposal, to: 1, quote: "\ud83d" }, baseline, [])).toEqual("invalid");
  });
});
