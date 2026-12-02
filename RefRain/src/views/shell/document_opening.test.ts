// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { get } from "../../core/store";
import { documentOpening } from "./document_opening";

describe("registered document opening", () => {
  test("switching or closing revokes a relink even when the same record is reopened", () => {
    const opened = documentOpening();
    const original = opened.read("writing", { id: "paper" });
    opened.fail(original, "missing");
    opened.changePath("moved.md");
    const retry = opened.relink();
    expect(retry).not.toBeNull();
    if (retry === null) return;

    const other = opened.read("other", { id: "paper" });
    opened.fail(retry, "old failure");
    opened.finish(retry);
    expect(get(opened.state)).toBe(other);
    opened.clear();

    const again = opened.read("writing", { id: "paper" });
    expect(opened.owns(retry)).toBe(false);
    expect(opened.owns(original)).toBe(false);
    expect(opened.owns(again)).toBe(true);
  });

  test("only a failed record can relink and its refused path remains available to correct", () => {
    const opened = documentOpening();
    const byPath = opened.read("writing", { path: "old.md" });
    opened.fail(byPath, "missing path");
    expect(opened.relink()).toBeNull();

    const byRecord = opened.read("writing", { id: "paper" });
    opened.fail(byRecord, "missing record");
    expect(opened.relink()).toBeNull();
    opened.changePath("  wrong.md  ");
    const refused = opened.relink();
    expect(refused).not.toBeNull();
    if (refused === null) return;
    expect(opened.relink()).toBeNull();
    opened.fail(refused, "still missing");
    expect(get(opened.state)).toEqual({
      kind: "failed",
      error: "still missing",
      repair: { workspace: "writing", id: "paper", path: "wrong.md" },
    });
  });
});
