// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { Address } from "../wire";
import { lookOf } from "./desktop";
import type { DesktopState, Hands } from "./desktop";

const HALL = Address.make("hall");

function hands(): { readonly typed: string[]; readonly saves: number[]; readonly hands: Hands } {
  const typed: string[] = [];
  const saves: number[] = [];
  return { typed, saves, hands: { type: (text) => typed.push(text), save: () => saves.push(1) } };
}

const at = (state: Partial<DesktopState>): DesktopState => ({
  addr: HALL,
  draft: "",
  edited: false,
  file: "held",
  ...state,
});

describe("the allowlist editor", () => {
  test("a missing file names where a save creates it; an empty one says so until somebody types", () => {
    const seat = hands();
    expect(lookOf(at({ file: "missing" }), "en", seat.hands).missing).toContain(
      "hall/.sprawling/DESKTOP.toml",
    );
    expect(lookOf(at({ file: "held" }), "en", seat.hands).missing).toBeUndefined();
    expect(lookOf(at({ file: "empty" }), "en", seat.hands).none).toBeDefined();
    expect(lookOf(at({ file: "empty", edited: true }), "en", seat.hands).none).toBeUndefined();
  });
});
