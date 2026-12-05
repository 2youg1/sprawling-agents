// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { GitOid } from "../../wire";
import { graphOf } from "./lanes";
import type { Commit } from "./lanes";

const oid = (name: string): GitOid => GitOid.make(name.padEnd(40, "0"));
const commit = (name: string, ...parents: string[]): Commit => ({
  oid: oid(name),
  parents: parents.map(oid),
});

describe("the swimlane a page of commits draws", () => {
  test("a straight history is one lane, each commit joined to the next", () => {
    const graph = graphOf([commit("c", "b"), commit("b", "a"), commit("a")]);
    expect(graph).toEqual({
      lanes: 1,
      rows: [
        { lane: 0, lines: [{ from: 0, to: 0, part: "out", owner: 0 }] },
        {
          lane: 0,
          lines: [
            { from: 0, to: 0, part: "in", owner: 0 },
            { from: 0, to: 0, part: "out", owner: 1 },
          ],
        },
        { lane: 0, lines: [{ from: 0, to: 0, part: "in", owner: 1 }] },
      ],
    });
  });
});
