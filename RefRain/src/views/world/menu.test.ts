// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { WORKBENCH } from "../../core/workbench";
import type { Side } from "../../core/workbench";
import { walked } from "./menu";
import { paneMenuLookOf } from "./pane_menu";
import type { PaneMenuHands } from "./pane_menu";
import { sessionMenuLookOf } from "./session_menu";
import type { SessionMenuHands } from "./session_menu";

type Typing = "settled" | "composing";

const press = (
  key: string,
  typing: Typing = "settled",
): { key: string; isComposing: boolean; preventDefault: () => void; prevented: () => boolean } => {
  let prevented = false;
  return {
    key,
    isComposing: typing === "composing",
    preventDefault: () => {
      prevented = true;
    },
    prevented: () => prevented,
  };
};

describe("walking an open menu", () => {
  test("Escape closes, Tab lets the menu go, and an empty menu moves nowhere", () => {
    expect(walked(3, 1, "Escape")).toEqual({ kind: "close" });
    expect(walked(3, 1, "Tab")).toEqual({ kind: "leave" });
    expect(walked(0, -1, "ArrowDown")).toEqual({ kind: "none" });
    expect(walked(3, 1, "a")).toEqual({ kind: "none" });
  });
});

function paneHands(log: string[]): PaneMenuHands {
  return {
    live: () => [],
    show: () => log.push("show"),
    close: () => log.push("close"),
    leave: () => log.push("leave"),
    move: (side: Side) => log.push(`move ${side}`),
    hold: () => () => undefined,
  };
}

describe("a pane label's menu", () => {
  const words = {
    label: "sessions",
    arrange: "arrange sessions",
    left: "move left",
    right: "move right",
  };

  test("the button names the menu it controls and says whether it is open", () => {
    const look = paneMenuLookOf(
      { pane: "session", bench: WORKBENCH, arranged: "menu", open: false, uid: "p" },
      words,
      paneHands([]),
    );
    expect({
      haspopup: look.trigger["aria-haspopup"],
      expanded: look.trigger["aria-expanded"],
      controls: look.trigger["aria-controls"],
      popup: look.popup.id,
      name: look.trigger["aria-label"],
      role: look.list.role,
      holder: look.items[0]?.holder.role,
      item: look.items[0]?.wire.role,
    }).toEqual({
      haspopup: "menu",
      expanded: false,
      controls: "p-menu",
      popup: "p-menu",
      name: "arrange sessions",
      role: "menu",
      holder: "none",
      item: "menuitem",
    });
  });
});

function sessionHands(log: string[]): SessionMenuHands {
  return {
    live: () => [],
    show: () => log.push("show"),
    close: () => log.push("close"),
    leave: () => log.push("leave"),
    type: (typed: string) => log.push(`type ${typed}`),
    submit: () => log.push("submit"),
    hold: () => () => undefined,
  };
}

describe("a session row's menu", () => {
  const items = [{ id: "pin", word: "pin", act: () => undefined }];

  test("Escape in the field closes the menu unless an input method is composing, and any other key is the field's", () => {
    const log: string[] = [];
    const look = sessionMenuLookOf(
      {
        uid: "s",
        open: true,
        why: undefined,
        name: "Actions for room1",
        items,
        naming: { label: "Tag", hint: "One word", typed: "", wrong: false, max: 24 },
      },
      sessionHands(log),
    );
    const composing = press("Escape", "composing");
    const escape = press("Escape");
    const letter = press("a");
    look.naming?.field.onkeydown(composing);
    look.naming?.field.onkeydown(escape);
    look.naming?.field.onkeydown(letter);
    expect({
      log,
      composing: composing.prevented(),
      escape: escape.prevented(),
      letter: letter.prevented(),
    }).toEqual({
      log: ["close"],
      composing: false,
      escape: true,
      letter: false,
    });
  });
});
