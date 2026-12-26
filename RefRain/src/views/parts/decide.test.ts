// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { ACTIONS, type Action } from "../../core/keys";
import { answering, KEY, lookOf, ordered, type Answer, type Choice } from "./decide";

type Offer = "absent" | "offered" | "refused";
const OFFERS: readonly Offer[] = ["absent", "offered", "refused"];

function choiceOf(answer: Answer, offer: Offer): readonly Choice[] {
  switch (offer) {
    case "absent":
      return [];
    case "offered":
      return [{ answer, label: answer, onPress: () => undefined }];
    case "refused":
      return [{ answer, label: answer, why: "the base moved", onPress: () => undefined }];
  }
}

const CARDS: readonly (readonly Choice[])[] = OFFERS.flatMap((yes) =>
  OFFERS.flatMap((edit) =>
    OFFERS.map((no) => [...choiceOf("no", no), ...choiceOf("edit", edit), ...choiceOf("yes", yes)]),
  ),
);

const REACHED: readonly (Action | null)[] = [...ACTIONS, null];

describe("a chord answers only what the card offers", () => {
  test("over every card and every action", () => {
    for (const card of CARDS) {
      const offered = ordered(card);
      for (const action of REACHED) {
        const chosen = answering(offered, action);
        const wanted = offered.find(
          (choice) => KEY[choice.answer] === action && choice.why === undefined,
        );
        expect(chosen).toBe(wanted);
        if (chosen !== undefined) expect<Action | null>(KEY[chosen.answer]).toBe(action);
      }
    }
  });
});

test("the approval destination is the named keyboard entry itself", () => {
  const seat = { uid: "mail", hear: () => undefined, marksOf: () => [] };
  const question = lookOf(
    {
      kind: "question",
      asker: "alice",
      at: "now",
      choices: [],
      approval: { id: "request-2", label: "alice · publish the report" },
    },
    seat,
  );
  expect(question.card).toMatchObject({
    role: "group",
    tabindex: -1,
    "data-entry": "",
    "data-decide": "question",
    "data-approval-card": "request-2",
    "aria-label": "alice · publish the report",
  });
  expect(question.card["aria-labelledby"]).toBeUndefined();
  const gate = lookOf({ kind: "ask", asker: "door", at: "now", choices: [] }, seat);
  expect(gate.card["aria-labelledby"]).toBe(gate.asker.id);
});
