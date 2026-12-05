// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { decideProposals } from "../../core/commands";
import type { AxError, ProposalCard, Slice } from "../../wire";
import { Address, B3Hash, RunId } from "../../wire";
import { advance, verdictsOf } from "./proposals";
import type { Deciding } from "./proposals";

const DOC = Address.make("shop/notes/plan.md");
const V1 = B3Hash.make("1".repeat(64));
const ID = B3Hash.make("c".repeat(64));

function slice(kind: Slice["kind"], text: string): Slice {
  return { kind, lead: "", text, trail: " " };
}

const CARD: ProposalCard = {
  id: ID,
  run: RunId.make("11111111-1111-4111-8111-111111111111"),
  baseline: V1,
  span: { start: 0, end: 40 },
  slices: [
    slice("same", "The reader opens a version."),
    slice("delete", "It edits in place."),
    slice("insert", "It edits in the browser."),
    slice("insert", "It saves the version's bytes."),
  ],
};

function refusal(action: string, subject: string): AxError {
  return {
    action,
    code: "E_VERSION_CONFLICT",
    gate: null,
    nearby: [],
    recovery: "reject the card",
    retry: "no",
    subject,
  };
}

describe("the verdicts a card sends", () => {
  test("accepting the card whole names every change once and nothing unchanged", () => {
    expect(verdictsOf(CARD, null)).toEqual([
      { slice: 1, verdict: "accept" },
      { slice: 2, verdict: "accept" },
      { slice: 3, verdict: "accept" },
    ]);
  });
});

describe("where a sent answer stands", () => {
  const command = decideProposals(DOC, [{ proposal: ID, verdicts: [] }]);
  const sent: Deciding = { kind: "sent", command };

  test("a refusal ends a decision in flight and nothing at rest", () => {
    const error = refusal("decide proposals", `proposal ${ID} was made on version ${V1}`);
    expect(advance(sent, { kind: "refusal", error })).toEqual({ kind: "refused", error });
    expect(advance({ kind: "idle" }, { kind: "refusal", error })).toEqual({ kind: "idle" });
  });
});
