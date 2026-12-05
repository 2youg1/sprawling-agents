// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { Pane } from "../../core/workbench";
import { dividerLookOf } from "./divider";
import type { DividerHands } from "./divider";
import { sheetHeadOf } from "./sheet_head";

const press = (
  key: string,
): { key: string; preventDefault: () => void; prevented: () => boolean } => {
  let prevented = false;
  return {
    key,
    preventDefault: () => {
      prevented = true;
    },
    prevented: () => prevented,
  };
};

describe("a divider's keys", () => {
  test("a key the splitter takes is kept from the page, and one it does not take is left alone", () => {
    const log: string[] = [];
    const hands: DividerHands = {
      set: (span) => log.push(`set ${String(span)}`),
      reset: () => log.push("reset"),
      drag: (now) => log.push(`drag ${String(now)}`),
      follow: (x) => log.push(`follow ${String(x)}`),
    };
    const look = dividerLookOf(
      { label: "width of sessions", controls: "w-sessions", span: 3, widest: 7, dragging: false },
      hands,
    );
    const end = press("End");
    const enter = press("Enter");
    const tab = press("Tab");
    look.wire.onkeydown(end);
    look.wire.onkeydown(enter);
    look.wire.onkeydown(tab);
    expect({ log, prevented: [end.prevented(), enter.prevented(), tab.prevented()] }).toEqual({
      log: ["set 7", "reset"],
      prevented: [true, true, false],
    });
  });
});

describe("the world sheet's tabs", () => {
  test("only the shown tab is a stop; each controls its pane and is the label of it", () => {
    const shown: Pane[] = [];
    const focused: Pane[] = [];
    const look = sheetHeadOf(
      {
        tabs: [
          { pane: "sessions", label: "sessions" },
          { pane: "session", label: "the chosen session" },
          { pane: "commits", label: "lab" },
        ],
        shown: "commits",
        prefix: "w",
        words: { back: "back to the conversation", strip: "what the world layer shows" },
      },
      {
        leave: () => undefined,
        show: (pane) => shown.push(pane),
        focus: (pane) => focused.push(pane),
        hold: () => () => undefined,
      },
    );
    const right = press("ArrowRight");
    look.tabs[2]?.wire.onkeydown(right);
    expect({
      stops: look.tabs.map((tab) => tab.wire.tabindex),
      ids: look.tabs.map((tab) => [
        tab.wire.id,
        tab.wire["aria-controls"],
        tab.wire["aria-selected"],
      ]),
      shown,
      focused,
      prevented: right.prevented(),
    }).toEqual({
      stops: [-1, -1, 0],
      ids: [
        ["w-tab-sessions", "w-sessions", false],
        ["w-tab-session", "w-session", false],
        ["w-tab-commits", "w-commits", true],
      ],
      shown: ["sessions"],
      focused: ["sessions"],
      prevented: true,
    });
  });
});
