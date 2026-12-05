// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { UNSORTED, lookOf, mixed, type Column, type Selection, type Sorted } from "./table";

interface Model {
  readonly id: string;
  readonly context: number;
}

const FIRST: Model = { id: "b", context: 200 };

const MODELS: readonly Model[] = [FIRST, { id: "a", context: 8 }, { id: "c", context: 32 }];

const drawn = (_row: Model) => undefined;
type ModelColumn = Column<Model, typeof drawn>;

const ID: ModelColumn = { key: "id", header: "Model", render: drawn };
const CONTEXT: ModelColumn = {
  key: "context",
  header: "Context",
  render: drawn,
  compare: (left, right) => left.context - right.context,
  editable: { text: (row) => String(row.context), onEdit: () => undefined },
};

function choosing(
  picked: readonly string[],
  all: boolean,
  record: string[] = [],
): Selection<Model> {
  return {
    picked: (row) => picked.includes(row.id),
    onPick: (row, on) => record.push(`${row.id}:${String(on)}`),
    allLabel: "All models",
    onPickAll: (on) => record.push(`all:${String(on)}`),
    allPicked: () => all,
  };
}

function lookAt(sorted: Sorted, selection?: Selection<Model>) {
  return lookOf(
    {
      caption: "Models",
      columns: [ID, CONTEXT],
      rows: MODELS,
      keyOf: (row) => row.id,
      ...(selection === undefined ? {} : { selection }),
    },
    sorted,
    () => undefined,
  );
}

describe("the headers", () => {
  test("aria-sort is written only on the column that can be ordered by", () => {
    expect(lookAt(UNSORTED).heads.map((head) => head.cell)).toEqual([{}, { "aria-sort": "none" }]);
    expect(lookAt({ by: "context", order: "down" }).heads.map((head) => head.cell)).toEqual([
      {},
      { "aria-sort": "descending" },
    ]);
  });
});

describe("the boxes", () => {
  test("the header box is in its third state exactly while some but not all rows are ticked", () => {
    expect([
      mixed(choosing([], false), MODELS),
      mixed(choosing(["a"], false), MODELS),
      mixed(choosing(["a", "b", "c"], true), MODELS),
    ]).toEqual([false, true, false]);
    expect(lookAt(UNSORTED, choosing(["a"], false)).all?.indeterminate).toBe(true);
  });
});
