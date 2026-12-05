// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { encode } from "./base32";
import { invitationIn } from "./invitation";

const CITY = encode(new Uint8Array(32).map((_, at) => at));

describe("an invitation", () => {
  test("is nothing when a part is short, missing or not the one spelling of its bytes", () => {
    expect([
      invitationIn(`#pair=abcde&city=${CITY}`),
      invitationIn(`#pair=abcdefghijklmnopqrstuvwxyz`),
      invitationIn(`#pair=abcdefghijklmnopqrstuvwxyz&city=${CITY.slice(0, -1)}b`),
      invitationIn(`#pair=abcdefghijklmnopqrstuvwx1z&city=${CITY}`),
    ]).toEqual([null, null, null, null]);
  });
});
