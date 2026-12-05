// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { CatalogAnswer, CatalogSkill, Exposure } from "../../wire";
import { Address, B3Hash, ServerLabel } from "../../wire";
import { acceptSkill, acceptTool, effectiveOf, meterOf, pressGroup, pressRow } from "./catalog";
import { catalogLook } from "./catalog_look";
import type { Row, Selection, Table } from "./catalog";

function row(
  name: number,
  ns: number,
  bytes: number,
  fixed: boolean,
  inherited: Exposure,
  nearer?: Exposure,
): Row {
  return {
    tool: {
      name: `t${String(name)}`,
      namespace: `n${String(ns)}`,
      current: {
        bytes,
        hint: "",
        description: "",
        digest: B3Hash.make(name.toString(16).padStart(64, "0")),
        input_schema: {},
      },
      pinned: null,
      change: null,
      exposure: inherited,
      from: fixed ? "fixed" : "default",
      fallback: inherited,
      runs_used: 0,
      last_used: null,
    },
    fixed,
    inherited,
    nearer,
  };
}

const ROWS: readonly Row[] = [
  row(0, 0, 100, false, "core"),
  row(1, 0, 50, false, "dormant"),
  row(2, 1, 30, false, "dormant"),
  row(3, 1, 20, true, "core"),
  row(4, 1, 40, false, "dormant", "off"),
];

const EMPTY: Table = { tools: {}, namespaces: {}, skills: {} };

type Edit =
  { readonly row: readonly [number, Exposure] } | { readonly group: readonly [number, Exposure] };

function apply(table: Table, edit: Edit): Table {
  if ("row" in edit) {
    const [name, value] = edit.row;
    const at = ROWS.find((each) => each.tool.name === `t${String(name)}`);
    return at === undefined ? table : pressRow(table, at, value);
  }
  const [ns, value] = edit.group;
  return pressGroup(ROWS, table, `n${String(ns)}`, value);
}

describe("the capabilities draft", () => {
  const VECTORS: readonly {
    readonly edits: readonly Edit[];
    readonly tools: Readonly<Record<string, Exposure>>;
    readonly namespaces: Readonly<Record<string, Exposure>>;
    readonly rows: readonly Exposure[];
    readonly meter: number;
  }[] = [
    {
      edits: [{ row: [1, "core"] }],
      tools: { t1: "core" },
      namespaces: {},
      rows: ["core", "core", "dormant", "core", "off"],
      meter: 50,
    },
    {
      edits: [{ row: [1, "core"] }, { row: [1, "dormant"] }],
      tools: {},
      namespaces: {},
      rows: ["core", "dormant", "dormant", "core", "off"],
      meter: 0,
    },
    {
      edits: [{ row: [0, "off"] }, { row: [3, "off"] }],
      tools: { t0: "off" },
      namespaces: {},
      rows: ["off", "dormant", "dormant", "core", "off"],
      meter: -100,
    },
    {
      edits: [{ group: [1, "core"] }],
      tools: {},
      namespaces: { n1: "core" },
      rows: ["core", "dormant", "core", "core", "off"],
      meter: 30,
    },
    {
      edits: [{ group: [1, "core"] }, { row: [2, "dormant"] }],
      tools: { t2: "dormant" },
      namespaces: { n1: "core" },
      rows: ["core", "dormant", "dormant", "core", "off"],
      meter: 0,
    },
    {
      edits: [{ group: [0, "off"] }, { row: [0, "core"] }],
      tools: { t0: "core" },
      namespaces: { n0: "off" },
      rows: ["core", "off", "dormant", "core", "off"],
      meter: 0,
    },
    {
      edits: [{ group: [1, "dormant"] }],
      tools: {},
      namespaces: {},
      rows: ["core", "dormant", "dormant", "core", "off"],
      meter: 0,
    },
  ];

  test("Accept removes deleted pins, and Keep is absent when there is no old skill version", () => {
    const old = B3Hash.make("1".padStart(64, "0"));
    const candidate = B3Hash.make("2".padStart(64, "0"));
    const version = {
      bytes: 10,
      hint: "old",
      description: "old",
      digest: old,
      input_schema: {},
    };
    const removedTool = {
      ...row(0, 0, 10, false, "dormant").tool,
      current: null,
      pinned: version,
      change: "removed" as const,
    };
    const removedSkill: CatalogSkill = {
      name: "how",
      section: "engineering",
      disclosure: "old",
      current_document: null,
      pinned_document: "# Old\n",
      candidate: null,
      pinned: old,
      change: "removed",
      exposure: "dormant",
      from: "default",
      audit: null,
      audit_stale: false,
      runs_used: 0,
      last_used: null,
    };
    const addedSkill: CatalogSkill = {
      ...removedSkill,
      current_document: "# New\n",
      candidate,
      pinned: null,
      change: "added",
    };
    const selection: Selection = {
      catalog: EMPTY,
      references: [{ label: ServerLabel.make("n0"), definition: old, tools: { t0: old } }],
      skillPins: { how: old },
      readingRoom: ["how"],
    };
    expect(acceptTool(selection, removedTool).references[0]?.tools).toEqual({});
    expect(acceptSkill(selection, removedSkill).skillPins).toEqual({});

    const answer: CatalogAnswer = {
      building: Address.make("shop"),
      run: null,
      core_bytes: 0,
      index_bytes: 0,
      reading_bytes: 0,
      always: 0,
      dormant: 0,
      skills: 0,
      changed: 2,
      open_sessions: 0,
      runs_seen: 0,
      tools: [removedTool],
      skill_rows: [removedSkill],
      references: selection.references,
      skill_pins: selection.skillPins,
      reading_room: selection.readingRoom,
      city: {},
      stated: {},
    };
    const hands = {
      scope: () => undefined,
      pane: () => undefined,
      edit: () => undefined,
      save: () => undefined,
      unused: () => undefined,
      copy: () => undefined,
    };

    const removedTools = catalogLook(
      {
        answer,
        scope: "building",
        draft: selection,
        edited: true,
        now: 0,
        unusedOnly: false,
        buildings: [],
        pane: "mcp",
      },
      "en",
      hands,
    );
    expect(removedTools.groups[0]?.rows[0]?.actions.map((action) => action.key)).toEqual([
      "accept",
    ]);
    const removedSkills = catalogLook(
      {
        answer,
        scope: "building",
        draft: selection,
        edited: true,
        now: 0,
        unusedOnly: false,
        buildings: [],
        pane: "skills",
      },
      "en",
      hands,
    );
    expect(removedSkills.groups[0]?.rows[0]?.actions.map((action) => action.key)).toEqual([
      "accept",
      "keep",
    ]);
    const addedSkills = catalogLook(
      {
        answer: { ...answer, skill_rows: [addedSkill], changed: 1 },
        scope: "building",
        draft: selection,
        edited: true,
        now: 0,
        unusedOnly: false,
        buildings: [],
        pane: "skills",
      },
      "en",
      hands,
    );
    expect(addedSkills.groups[0]?.rows[0]?.actions.map((action) => action.key)).toEqual(["accept"]);
  });

  test("follows the model on every edit sequence it prints", () => {
    for (const vector of VECTORS) {
      const table = vector.edits.reduce(apply, EMPTY);
      expect({
        tools: table.tools,
        namespaces: table.namespaces,
        rows: ROWS.map((each) => effectiveOf(table, each)),
        meter: meterOf(EMPTY, table, ROWS),
      }).toEqual({
        tools: vector.tools,
        namespaces: vector.namespaces,
        rows: [...vector.rows],
        meter: vector.meter,
      });
    }
  });
});
