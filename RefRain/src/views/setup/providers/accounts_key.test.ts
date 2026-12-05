// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { ServerLabel } from "../../../wire";
import * as wiring from "./account_editor";
import { save } from "./account_editor";
import { account, ENDPOINT, flush, rig, typed } from "./accounts_fixture";

describe("a key typed into the account form", () => {
  test("cannot land on another provider, city or pairing than the one it was typed for", async () => {
    for (const change of ["provider", "origin", "token"] as const) {
      const { editor, hands, world, sent, answer } = rig();
      typed(editor, "third", "fixture-key");
      save(editor, hands);
      if (change === "provider") world.endpoint = { ...ENDPOINT, name: "elsewhere" };
      if (change === "origin") world.origin = "http://other.invalid";
      if (change === "token") world.token = null;
      answer(0, new Response("secret:providers/house.third", { status: 201 }));
      await flush();
      expect({ change, sent }).toEqual({ change, sent: [] });
    }
  });

  for (const again of ["fourth", "third"]) {
    test(`an old answer cannot claim a ${again} key typed after the editor reopened`, async () => {
      const { editor, hands, lists, answer } = rig();
      typed(editor, "third", "old-key");
      save(editor, hands);
      wiring.leave(editor);
      typed(editor, again, "new-key", "X-Again");
      save(editor, hands);
      const current = editor.pending?.ticket;
      answer(0, new Response("secret:providers/house.stale", { status: 201 }));
      await flush();
      expect({ pending: editor.pending?.ticket === current, lists: lists() }).toEqual({
        pending: true,
        lists: [],
      });
      answer(1, new Response(`secret:providers/house.${again}`, { status: 201 }));
      await flush();
      expect(lists()).toEqual([
        [
          account("main"),
          account("spare"),
          {
            id: ServerLabel.make(again),
            reference: `secret:providers/house.${again}`,
            header: "X-Again",
          },
        ],
      ]);
    });
  }
});

describe("a list that cannot be sent", () => {
  test("keeps an edit and keeps focus where it was on a removal", () => {
    const { editor, hands, world, focus } = rig();
    wiring.edit(editor, account("spare"));
    world.open = false;
    save(editor, hands);
    wiring.remove(editor, hands, "spare");
    expect({ editing: editor.editing, draft: editor.draft, focus }).toEqual({
      editing: "spare",
      draft: { id: "spare", reference: "secret:providers/house.spare", header: "", key: "" },
      focus: [],
    });
    world.open = true;
    save(editor, hands);
    expect({ editing: editor.editing, draft: editor.draft }).toEqual({
      editing: null,
      draft: { id: "", reference: "", header: "", key: "" },
    });
  });
});
