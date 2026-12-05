// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf, type IconButtonProps } from "./icon_button";

function counted(props: Omit<IconButtonProps, "onPress">): {
  readonly props: IconButtonProps;
  readonly presses: () => number;
} {
  let presses = 0;
  return {
    props: {
      ...props,
      onPress: () => {
        presses += 1;
      },
    },
    presses: () => presses,
  };
}

describe("icon button wiring", () => {
  test("a refused key keeps its name, hints the reason, points at it, and swallows the press", () => {
    const hand = counted({
      glyph: "reveal",
      label: "show in the file manager",
      why: "this build cannot open it",
    });
    const look = lookOf(hand.props);
    const wire = look.wire("tip-2");
    expect({
      hint: look.hint,
      name: wire["aria-label"],
      disabled: wire["aria-disabled"],
      described: wire["aria-describedby"],
    }).toEqual({
      hint: "this build cannot open it",
      name: "show in the file manager",
      disabled: true,
      described: "tip-2",
    });
    wire.onclick();
    expect(hand.presses()).toBe(0);
  });
});
