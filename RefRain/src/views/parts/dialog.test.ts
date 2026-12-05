// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { lookOf, type DialogProps } from "./dialog";

function asked(over: Partial<DialogProps>, heard: string[]): DialogProps {
  return {
    open: true,
    title: "Remove this endpoint?",
    confirmLabel: "Delete",
    cancelLabel: "Cancel",
    onConfirm: () => heard.push("confirm"),
    onCancel: () => heard.push("cancel"),
    ...over,
  };
}

describe("the relations on the dialog", () => {
  test("the heading names it, and a detail describes it only when there is one", () => {
    const bare = lookOf(asked({}, []), "s2");
    expect(bare.sheet["aria-labelledby"]).toBe("s2-title");
    expect(bare.sheet["aria-describedby"]).toBeUndefined();
    expect(bare.detail).toBeUndefined();

    const told = lookOf(asked({ detail: "It cannot be undone." }, []), "s2");
    expect(told.sheet["aria-describedby"]).toBe("s2-detail");
    expect(told.detail).toEqual({ id: "s2-detail", text: "It cannot be undone." });
    expect(told.heading).toEqual({ id: "s2-title", text: "Remove this endpoint?" });
  });

  test("Escape is refused to the element and handed to the caller", () => {
    const heard: string[] = [];
    let refused = false;
    lookOf(asked({}, heard), "s2").sheet.oncancel?.({
      preventDefault: () => {
        refused = true;
      },
    });
    expect(refused).toBe(true);
    expect(heard).toEqual(["cancel"]);
  });
});
