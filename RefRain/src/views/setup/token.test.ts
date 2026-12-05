// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { tokenOf } from "./token";
import type { TokenHands } from "./token";

function record(): { readonly hands: TokenHands; readonly done: string[] } {
  const done: string[] = [];
  return {
    done,
    hands: {
      pick: (name, value) => done.push(`pick ${name} ${value}`),
      unpick: (name) => done.push(`unpick ${name}`),
    },
  };
}

describe("tokenOf", () => {
  test("with no override there is no way back, and an unresolved colour stays empty", () => {
    const { hands } = record();
    const look = tokenOf({ name: "--color-edge", drawn: undefined, reset: undefined }, hands);
    expect([look.reset, look.well.value, look.well["aria-label"]]).toEqual([
      undefined,
      "",
      "--color-edge",
    ]);
  });
});
