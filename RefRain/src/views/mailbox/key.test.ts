// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { LinkState } from "../../core/link";
import { mailboxKey } from "./key";
import type { MailboxWire } from "./key";

const WIRE: MailboxWire = {
  "aria-expanded": false,
  "aria-controls": "m-column",
  onclick: () => undefined,
};
const words = (name: string): string => name;

describe("the mailbox key", () => {
  test("bars the link that is not live, pulsing only while it is on its way up", () => {
    const states: readonly [LinkState, "connecting" | "refused"][] = [
      [{ kind: "idle" }, "connecting"],
      [{ kind: "opening" }, "connecting"],
      [{ kind: "handshaking" }, "connecting"],
      [{ kind: "backoff", attempt: 2 }, "connecting"],
      [
        {
          kind: "refused",
          error: {
            action: "open",
            code: "E_WIRE_MISMATCH",
            gate: null,
            nearby: [],
            recovery: "reload",
            retry: "no",
            subject: "wire",
          },
        },
        "refused",
      ],
    ];
    for (const [link, bar] of states) {
      const look = mailboxKey({ needs: 1, fresh: false, link }, "en", words, WIRE);
      expect(look.foot).toEqual({ kind: "link", link: bar });
      expect(look.corner).toEqual({ kind: "count", text: "1" });
      expect(look.hint.startsWith("mailbox · 1 waiting · ")).toBe(true);
    }
  });
});
