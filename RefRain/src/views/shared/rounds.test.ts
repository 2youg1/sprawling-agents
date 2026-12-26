// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { RunId } from "../../wire";
import { readRounds } from "./rounds";

const run = RunId.make("0199c0de-0000-4000-8000-000000000001");
const other = RunId.make("0199c0de-0000-4000-8000-000000000002");
const asked = { rounds: { run } };

test("only readable rounds for the requested run can describe its checkpoints", () => {
  const rounds = { run, turns: [] };
  expect(readRounds(run, undefined)).toEqual({ rounds: undefined, blocked: undefined });
  expect(readRounds(run, { rounds })).toEqual({ rounds, blocked: undefined });
  expect(readRounds(run, { rounds: { run: other, turns: [] } })).toEqual({
    rounds: undefined,
    blocked: { asked, query: "rounds", reason: null },
  });
});

test("a failed read preserves the reason and retries the original question", () => {
  const unavailable = { query: "Rounds", reason: "ledger unreadable" };
  expect(readRounds(run, { unavailable })).toEqual({
    rounds: undefined,
    blocked: { asked, ...unavailable },
  });
  expect(readRounds(run, { run: null }).blocked).toEqual({ asked, query: "run", reason: null });
});
