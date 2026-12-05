// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { AxError } from "../../wire";
import { delivered, sent } from "./delivery";
import type { Heard } from "./delivery";

const live = (newest: number, refused: AxError | null = null): Heard => ({
  live: true,
  newest,
  refusal: refused,
});
const down = (newest: number): Heard => ({ live: false, newest, refusal: null });

describe("where sent words stand", () => {
  test("a link that drops while they wait makes them unknown, and nothing sends them again", () => {
    const lostOnTheWay = delivered(sent("fix it", live(10)), down(10));
    expect(lostOnTheWay).toEqual({ kind: "unknown", words: "fix it", refusal: null, mark: 10 });
    expect(delivered(lostOnTheWay, live(10))).toEqual(lostOnTheWay);
    expect(delivered(lostOnTheWay, live(12))).toEqual({ kind: "accepted", words: "fix it" });
  });
});
