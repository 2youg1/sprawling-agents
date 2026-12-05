// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { PrivacyAnswer, PrivacyControl } from "../../../wire";
import { HOME } from "../../gallery/privacy_answer";
import type { Action } from "./entry";
import { sectionsOf, type EntryModel } from "./page";

function model(answer: PrivacyAnswer, control: PrivacyControl): EntryModel {
  const found = sectionsOf(answer)
    .flatMap((section) => section.entries)
    .find((each) => each.row.control === control);
  if (found === undefined) return expect.unreachable(`${control} is in the fixture`);
  return found;
}

const actions = (answer: PrivacyAnswer, control: PrivacyControl): Action[] =>
  model(answer, control).offers.map((offer) => offer.action);

describe("the privacy page", () => {
  test("offers restore only while the value read is the one this app wrote", () => {
    expect(actions(HOME, "recall_snapshots")).toEqual(["restore"]);
    const moved: PrivacyAnswer = {
      ...HOME,
      controls: HOME.controls.map((row) =>
        row.control === "recall_snapshots"
          ? { ...row, current: { read: { value: { value: "dword", number: 7 } } } }
          : row,
      ),
    };
    expect(actions(moved, "recall_snapshots")).toEqual(["apply"]);
  });
});
