// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";

import { FIRST_POLICY } from "../../core/commands";
import { permissionsOf } from "./policy";
import type { PermissionsHands } from "./policy";

const nothing = (): (() => void) => () => undefined;

function permissions(open: boolean): {
  readonly look: ReturnType<typeof permissionsOf>;
  readonly calls: string[];
  readonly chosen: unknown[];
} {
  const calls: string[] = [];
  const chosen: unknown[] = [];
  const hands: PermissionsHands = {
    choose: (policy) => chosen.push(policy),
    toggle: () => calls.push("toggle"),
    close: (focus) => calls.push(`close ${focus}`),
    inside: () => false,
    hold: { frame: nothing, trigger: nothing, first: nothing },
  };
  return {
    look: permissionsOf("en", { ...FIRST_POLICY, admit: "tested" }, open, hands),
    calls,
    chosen,
  };
}

test("the permissions panel closes onto its entry on Escape and lets the focus go when it leaves", () => {
  const { look, calls } = permissions(true);
  const marks: string[] = [];
  look.panel?.wire.onkeydown({
    key: "Escape",
    preventDefault: () => marks.push("prevented"),
    stopPropagation: () => marks.push("stopped"),
  });
  look.panel?.wire.onkeydown({
    key: "Enter",
    preventDefault: () => marks.push("prevented"),
    stopPropagation: () => marks.push("stopped"),
  });
  look.frame.onfocusout({ relatedTarget: null });
  expect({ calls, marks }).toEqual({
    calls: ["close opener", "close leave"],
    marks: ["prevented", "stopped"],
  });
  expect([look.trigger["aria-expanded"], look.trigger["aria-haspopup"]]).toEqual([true, "dialog"]);
  expect(permissions(false).look.panel).toBeUndefined();
});
