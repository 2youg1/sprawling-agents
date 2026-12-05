// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";

import { LINE_HEIGHT_FLOOR, ratioOf } from "./metrics";

test("a line box is read in thousandths and anything under the floor is refused", () => {
  expect(ratioOf(String(1.2), LINE_HEIGHT_FLOOR)).toEqual({ kind: "set", perMille: 1200 });
  expect(ratioOf("1.625", LINE_HEIGHT_FLOOR)).toEqual({ kind: "set", perMille: 1625 });
  expect(ratioOf("2", LINE_HEIGHT_FLOOR)).toEqual({ kind: "set", perMille: 2000 });
  expect(ratioOf(" 1.25 ", LINE_HEIGHT_FLOOR)).toEqual({ kind: "set", perMille: 1250 });
  expect(ratioOf("1.199", LINE_HEIGHT_FLOOR)).toEqual({ kind: "refused" });
  expect(ratioOf("1.6255", LINE_HEIGHT_FLOOR)).toEqual({ kind: "refused" });
  expect(ratioOf("tall", LINE_HEIGHT_FLOOR)).toEqual({ kind: "refused" });
  expect(ratioOf("", LINE_HEIGHT_FLOOR)).toEqual({ kind: "cleared" });
});
