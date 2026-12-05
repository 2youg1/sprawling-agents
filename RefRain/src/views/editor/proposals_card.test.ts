// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { say } from "../../core/lang";
import type { ProposalCard, Slice } from "../../wire";
import { B3Hash, RunId } from "../../wire";
import { editOf, retaken } from "./proposals";
import type { Deciding, Standing, Take } from "./proposals";
import { cardLookOf, refusalsOf } from "./proposals_card";

const V1 = B3Hash.make("1".repeat(64));

function slice(kind: Slice["kind"], text: string, trail = " "): Slice {
  return { kind, lead: "", text, trail };
}

const CARD: ProposalCard = {
  id: B3Hash.make("c".repeat(64)),
  run: RunId.make("11111111-1111-4111-8111-111111111111"),
  baseline: V1,
  span: { start: 0, end: 40 },
  slices: [
    slice("same", "The reader opens a version."),
    slice("delete", "It edits in place.", ""),
    slice("insert", "It edits in the browser and keeps a draft per version."),
  ],
};

const CURRENT: Standing = { kind: "current" };
const IDLE: Deciding = { kind: "idle" };

function recorder(): {
  readonly calls: [number, Partial<Take>][];
  readonly retake: (place: number, change: Partial<Take>) => void;
} {
  const calls: [number, Partial<Take>][] = [];
  return {
    calls,
    retake: (place, change) => {
      calls.push([place, change]);
    },
  };
}

describe("the card as its diff", () => {
  test("each changed sentence is announced by its kind, and an insertion touching a removal stands apart", () => {
    const { body } = cardLookOf(
      CARD,
      { standing: CURRENT, deciding: IDLE, edit: null },
      "en",
      recorder(),
    );
    expect(
      (body.kind === "diff" ? body.pieces : []).map(({ kind, said, abuts }) => ({
        kind,
        said,
        abuts,
      })),
    ).toEqual([
      { kind: "same", said: undefined, abuts: false },
      { kind: "delete", said: say("en", "proposal_removed"), abuts: false },
      { kind: "insert", said: say("en", "proposal_added"), abuts: true },
    ]);
  });
});

describe("why an answer cannot be given now", () => {
  test("an edit that takes nothing is not sent as an acceptance", () => {
    const none = retaken(retaken(editOf(CARD), 1, { taken: false }), 2, { taken: false });
    expect(refusalsOf({ standing: CURRENT, deciding: IDLE, edit: none }, "en").accept).toBe(
      say("en", "proposal_nothing_taken"),
    );
    expect(
      refusalsOf({ standing: CURRENT, deciding: IDLE, edit: editOf(CARD) }, "en").accept,
    ).toBeUndefined();
  });
});
