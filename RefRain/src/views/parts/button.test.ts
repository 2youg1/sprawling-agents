// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf, type ButtonProps } from "./button";

function counted(props: Omit<ButtonProps, "onPress">): {
  readonly props: ButtonProps;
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

describe("button wiring", () => {
  test("an idle button is enabled, not busy, points at nothing and lets the press through", () => {
    const hand = counted({ label: "Save", tone: "primary" });
    const look = lookOf(hand.props);
    const wire = look.wire(undefined);
    expect({ state: look.state, tone: look.tone, why: look.why }).toEqual({
      state: "idle",
      tone: "primary",
      why: undefined,
    });
    expect({ ...wire, onclick: undefined }).toEqual({
      type: "button",
      "aria-disabled": false,
      "aria-busy": false,
      "aria-describedby": undefined,
      "aria-label": undefined,
      "aria-pressed": undefined,
      onclick: undefined,
    });
    wire.onclick();
    expect(hand.presses()).toBe(1);
  });
});
