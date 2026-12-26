// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { RunId, Seq } from "../wire";
import { reaches, reachOf } from "./staleness";

describe("a write reaches the answer that reads it back", () => {
  test("run and page selection are independent of the serialized key", () => {
    const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
    const other = RunId.make("0199c0de-0000-4000-8000-000000000002");
    for (const query of [
      { rounds: { run } },
      { evidence: { run } },
      { run_view: { run } },
      { run_history: { run, limit: 50 } },
      { prompt_shape: { run } },
    ]) {
      expect(reaches("same_run", query, run)).toBe(true);
      expect(reaches("same_run", query, other)).toBe(false);
    }
    expect(reaches("newest_page", { commits: { limit: 5 } }, run)).toBe(true);
    expect(reaches("newest_page", { commits: { limit: 5, before: null } }, run)).toBe(true);
    expect(reaches("newest_page", { commits: { limit: 5, before: Seq.make(3) } }, run)).toBe(false);
  });

  test("a record that writes none of them leaves them held", () => {
    expect(reachOf("identity", "model_returned")).toBe("none");
    expect(reachOf("config", "model_returned")).toBe("none");
    expect(reachOf("automation", "rules_changed")).toBe("none");
  });
});
