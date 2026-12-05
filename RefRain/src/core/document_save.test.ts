// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address, B3Hash, RunId, Seq, TimeMs } from "../wire";
import type { EventRecord } from "../wire";
import { positionsOf } from "./document_pos";
import {
  copyEarlierDrafts,
  discardWorkspaceDrafts,
  readWorkspaceDrafts,
  receiptIn,
  replaceWorkspaceDraft,
  saveOf,
  writeDraft,
} from "./document_save";
import type { Sent } from "./document_save";

const DOC = Address.make("shop/notes.md");
const V = B3Hash.make("a".repeat(64));
const W = B3Hash.make("b".repeat(64));

function sentOf(): Sent {
  return saveOf(DOC, positionsOf(V, "utf8", "one\ntwo"), [{ from: 4, to: 7, insert: "2" }]);
}

function idemOf(sent: Sent): string {
  return "put_range" in sent.command ? sent.command.put_range.idem : "";
}

function written(idem: string, version: string): EventRecord {
  return {
    run: RunId.make("00000000-0000-0000-0000-000000000000"),
    seq: Seq.make(7),
    kind: "document_written",
    t: TimeMs.make(7),
    who: "city",
    prev: B3Hash.make("0".repeat(64)),
    v: 1,
    data: { at: DOC, baseline: V, version, bytes: 5, idem },
  };
}

describe("drafts", () => {
  test("registered files keep earlier edits through a later save and discard only the confirmed changes", () => {
    const old = { version: V, changes: [{ from: 2, to: 4, insert: "earlier text" }] };
    const now = { version: W, changes: [{ from: 1, to: 1, insert: "my new text" }] };
    const other = { version: W, changes: [{ from: 0, to: 1, insert: "from another tab" }] };
    const clean = { version: W, changes: [] };
    const legacy = writeDraft(old);
    const stored = replaceWorkspaceDraft(legacy, null, now) ?? "";
    expect(readWorkspaceDrafts(stored, W, 6)).toEqual({ active: now, earlier: [old] });
    const saved = replaceWorkspaceDraft(stored, now, clean) ?? "";
    expect(copyEarlierDrafts(readWorkspaceDrafts(saved, W, 6).earlier)).toEqual(legacy);

    const anotherTab = replaceWorkspaceDraft(stored, null, other) ?? "";
    expect(replaceWorkspaceDraft(anotherTab, now, clean)).toEqual(anotherTab);
    const discarded = discardWorkspaceDrafts(anotherTab, W, 6, [old]) ?? "";
    expect(readWorkspaceDrafts(discarded, W, 6)).toEqual({ active: other, earlier: [now] });
    expect(replaceWorkspaceDraft(discarded, now, now)).toEqual(discarded);
    expect(discardWorkspaceDrafts(legacy, W, 6, [old])).toEqual("");
    expect(replaceWorkspaceDraft('{"format":"unknown"}', null, now)).toBeNull();
  });
});

describe("saveOf", () => {
  test("sends the changes as bytes of the baseline it was made on", () => {
    const sent = sentOf();
    expect({
      doc: sent.doc,
      baseline: sent.baseline,
      edits: "put_range" in sent.command ? sent.command.put_range.edits : [],
    }).toEqual({ doc: DOC, baseline: V, edits: [{ span: { start: 4, end: 7 }, text: "2" }] });
  });
});

describe("receiptIn", () => {
  test("reads the version only from the line that carries this save's key", () => {
    const sent = sentOf();
    expect([
      receiptIn([written("idem1-" + "0".repeat(32), W)], sent),
      receiptIn([written(idemOf(sent), "not a version")], sent),
      receiptIn([written(idemOf(sent), W)], sent),
    ]).toEqual([null, null, W]);
  });
});
