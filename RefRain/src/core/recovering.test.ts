// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { Option } from "effect";

import { formOf, recoveryFor } from "./recovering";

const WORDS = "write a plan for {name} in {building}";

describe("a form recovery", () => {
  test("opens nothing when the subject does not carry both parts", () => {
    for (const subject of ["district/east", "district/east:  ", ": nightly-report", "a/b : x"]) {
      expect(formOf("mayor", subject, WORDS), subject).toEqual(Option.none());
    }
  });
});

describe("the recovery table", () => {
  test("a wire mismatch offers a reload, never a reconnect", () => {
    expect(
      recoveryFor({ code: "E_WIRE_MISMATCH", subject: "" }).map((recovery) => recovery.kind),
    ).toEqual(["reload"]);
  });
});
