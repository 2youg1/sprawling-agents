// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";

import { fallbackToken } from "./appearance";

test("each name carries the comma that joins it to the next, and none is a chain of none", () => {
  expect(fallbackToken([])).toBe("");
  expect(fallbackToken(["Maple Mono NF CN"])).toBe('"Maple Mono NF CN",');
  expect(fallbackToken(["Maple Mono NF CN", "Noto Sans SC"])).toBe(
    '"Maple Mono NF CN", "Noto Sans SC",',
  );
});
