// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { SetupGroup, View } from "../../core/route";
import { Address } from "../../wire";
import { foldsOf, type Fold, type Folds } from "./folds";
import { TREE, buildingPages, lookOf, standingOf, type LeafLook, type TreeLook } from "./tree";

describe("the settings tree", () => {
  test("opens on the branch of the page beneath when the tree offers that page", () => {
    const at = TREE.findIndex((branch) =>
      branch.entries.some((entry) => entry.kind === "nest" && entry.nest === "buildings"),
    );
    expect(standingOf("you", { kind: "building", address: Address.make("shop") })).toEqual({
      branch: at,
      more: false,
    });
    const record = TREE.findIndex((branch) =>
      branch.entries.some((entry) => entry.kind === "nest" && entry.nest === "record"),
    );
    expect(standingOf("you", { kind: "record", lens: "archive" })).toEqual({
      branch: record,
      more: false,
    });
    const cost = TREE.findIndex((branch) =>
      branch.entries.some((entry) => entry.kind === "page" && entry.view.kind === "cost"),
    );
    expect(standingOf("you", { kind: "cost" })).toEqual({ branch: cost, more: false });
  });
});

describe("the settings tree's wiring", () => {
  const talk = { kind: "talk", address: Address.make("hall/mayor") } as const;
  const leaves = { buildings: buildingPages([Address.make("hall")]), record: [] };

  function drawn(group: SetupGroup, beneath: View, folds: Folds = foldsOf(group, beneath)) {
    const picked: SetupGroup[] = [];
    const pressed: Fold[] = [];
    const look = lookOf({ group, beneath, folds, leaves, reading: "3% · 120 MB" }, "t", {
      words: (key) => key,
      pick: (named) => picked.push(named),
      toggle: (fold) => pressed.push(fold),
      walk: () => undefined,
    });
    return { look, picked, pressed };
  }

  const leavesOf = (look: TreeLook): LeafLook[] =>
    look.branches.flatMap((branch) => [
      ...branch.entries.flatMap((entry): readonly LeafLook[] =>
        entry.kind === "nest" ? entry.pages : [entry],
      ),
      ...(branch.more?.entries ?? []),
    ]);

  test("marks every entry the keys walk, and gives a group the letter it is reached by", () => {
    const { look } = drawn("you", talk);
    for (const leaf of leavesOf(look)) {
      expect(leaf.wire["data-entry"]).toBe("");
      if (leaf.kind === "group") expect(leaf.wire["data-initial"]).toBe(leaf.initial);
    }
    expect(look.branches.map((branch) => branch.fold.wire["data-entry"])).toEqual(
      look.branches.map(() => ""),
    );
  });
});
