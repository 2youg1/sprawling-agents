// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Configured } from "./guide";
import { MAYOR } from "../../core/route";
import { Address, Seq } from "../../wire";
import { destinationOf, opened, opensGuide, standingOf } from "./guide";

const NOTHING: Configured = {
  provider: false,
  dependencies: false,
  texts: false,
  skills: null,
  mcp: null,
};

describe("the guide's standing", () => {
  test("the first step has no mark, only the city's answer", () => {
    expect(opened({}, "provider")).toEqual({ at: "provider" });
    expect(standingOf("provider", {}, NOTHING)).toBe("required");
  });
});

test("the files entrance keeps the last session and opens registration without a model", () => {
  const view = { kind: "talk", address: Address.make("lab/notes"), session: Seq.make(4) } as const;
  expect(destinationOf("files", view)).toEqual({ view, navigation: "library" });
  expect(destinationOf("session", view)).toEqual({
    view: { kind: "talk", address: MAYOR },
    navigation: "closed",
  });
  expect(opensGuide({ endpoints: 0, main: false, welcomed: true })).toBe(true);
});

describe("the launch", () => {
  test("with an endpoint, opens it only where nobody walked it and no main model is chosen", () => {
    expect(opensGuide({ endpoints: 1, main: false, welcomed: false })).toBe(true);
    expect(opensGuide({ endpoints: 1, main: false, welcomed: true })).toBe(false);
    expect(opensGuide({ endpoints: 2, main: true, welcomed: false })).toBe(false);
  });
});
