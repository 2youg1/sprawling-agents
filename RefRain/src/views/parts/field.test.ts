// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf, type FieldProps } from "./field";

function recorded(props: Omit<FieldProps, "onInput">): {
  readonly props: FieldProps;
  readonly seen: string[];
} {
  const seen: string[] = [];
  return {
    props: {
      ...props,
      onInput: (value) => {
        seen.push(value);
      },
    },
    seen,
  };
}

describe("field wiring", () => {
  test("an error replaces the help, is an alert, and marks the box invalid", () => {
    const look = lookOf(
      recorded({ label: "Base URL", value: "x", help: "the host", error: "no such host" }).props,
      "f1",
    );
    expect({
      refused: look.refused,
      invalid: look.box["aria-invalid"],
      described: look.box["aria-describedby"],
      note: look.note,
    }).toEqual({
      refused: true,
      invalid: "true",
      described: "f1-note",
      note: { kind: "error", text: "no such host", wire: { id: "f1-note", role: "alert" } },
    });
  });
});
