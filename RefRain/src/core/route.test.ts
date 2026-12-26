// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { Option } from "effect";

import { Address, B3Hash, RunId, Seq } from "../wire";
import type { BuildingProgress } from "../wire";
import {
  DEFAULT_VIEW,
  MAYOR,
  fromFragment,
  toFragment,
  workspaceDestination,
  type View,
} from "./route";

const lab = Address.make("lab");
const parser = Address.make("lab/parser");
const seven = RunId.make("07070707-0707-0707-0707-070707070707");
const version = B3Hash.make("b3".padEnd(64, "0"));
const call = { kind: "call", run: seven, at: Seq.make(42) } as const;
const file = { kind: "document", building: lab, path: "docs/a plan?.md", version } as const;
const worktree = { kind: "document", building: lab, path: "README.md", version: null } as const;

describe("route", () => {
  test("every fragment the old pages wrote still lands", () => {
    const kept: readonly (readonly [string, View])[] = [
      ["#/overview", { kind: "city" }],
      ["#/sessions", DEFAULT_VIEW],
      ["#/live", DEFAULT_VIEW],
      ["#/approvals", DEFAULT_VIEW],
      ["#/waiting", DEFAULT_VIEW],
      ["#/ledger", { kind: "record", lens: "ledger" }],
      ["#/archive", { kind: "record", lens: "archive" }],
      ["#/recycle-bin", { kind: "record", lens: "bin" }],
      ["#/dashboard", { kind: "cost" }],
      ["#/settings", { kind: "setup" }],
      ["#/b/lab", { kind: "building", address: lab }],
      ["#/live/07070707-0707-0707-0707-070707070707", { kind: "run", run: seven }],
    ];
    for (const [fragment, landing] of kept) {
      expect(fromFragment(fragment), fragment).toEqual(Option.some(landing));
    }
  });
});

describe("deep links", () => {
  test("a page of results can be revisited after inspecting an older run", () => {
    for (const [fragment, before] of [
      ["#/city/results", null],
      ["#/city/results/27", Seq.make(27)],
      ["#/city/results/0", Seq.make(0)],
    ] as const) {
      const view = { kind: "city", resultsBefore: before } as const;
      expect(fromFragment(fragment)).toEqual(Option.some(view));
      expect(toFragment(view)).toEqual(fragment);
    }
    for (const tail of ["", "-1", "2x", "1.2", "7/8", "9007199254740993"]) {
      expect(Option.isNone(fromFragment(`#/city/results/${tail}`))).toBe(true);
    }
    expect(toFragment({ kind: "city" })).toEqual("#/city");
  });

  test("a call and a document version are spelled after the conversation they open beside", () => {
    expect([
      toFragment({ kind: "talk", address: parser, item: call }),
      toFragment({ kind: "talk", address: MAYOR, item: worktree }),
      toFragment({ kind: "talk", address: parser, item: file }),
    ]).toEqual([
      `#/talk/lab/parser?call=${seven}&at=42`,
      "#/talk/hall/mayor?building=lab&path=README.md",
      `#/talk/lab/parser?building=lab&path=docs%2Fa+plan%3F.md&version=${version}`,
    ]);
  });
});

describe("reading a workspace once", () => {
  test("a destination keeps an established room, raises an unknown building and refuses a room below one", () => {
    const progress: BuildingProgress["progress"] = {
      planned: { blocked: 0, blocked_ppb: 0, done: 0, done_ppb: 0, total: 0 },
    };
    const buildings: readonly BuildingProgress[] = [
      { addr: lab, adoptable: false, blocked: [], problems: [], progress, ready: 0 },
    ];
    const unknown = Address.make("unknown");
    expect([
      workspaceDestination({ kind: "talk", address: parser }, buildings),
      workspaceDestination({ kind: "talk", address: unknown }, buildings),
      workspaceDestination({ kind: "talk", address: Address.make("unknown/room") }, buildings),
    ]).toEqual([{ kind: "talk", address: parser }, { kind: "raise", address: unknown }, null]);
  });
});
