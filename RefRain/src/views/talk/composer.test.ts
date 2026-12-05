// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { boxKey, menuColumns, picksFor } from "./composer";

const ignore = (): void => undefined;
const offers = { models: [], levels: [] };

describe("the `/` menu", () => {
  test("a line no verb matches opens no menu, so Enter reaches the box", () => {
    expect(menuColumns("en", "/etc/hosts is broken", offers)).toEqual([]);
    expect(
      menuColumns("en", "/st", offers).flatMap((column) => column.rows.map((row) => row.id)),
    ).toEqual(["/steer", "/stop"]);
  });
});

test("a model pick sends selection alone, never a session command", () => {
  const sent: unknown[] = [];
  const hands = {
    send: (command: unknown) => {
      sent.push(command);
      return true;
    },
    go: ignore,
    chooseEffort: ignore,
  };
  picksFor(hands, null).model({ endpoint: "local", model: "fake-chat" });
  expect(sent).toHaveLength(1);
  expect(sent).toMatchObject([
    { select_model: { endpoint: "local", model: "fake-chat", tag: "main" } },
  ]);
  picksFor(hands, "fake-small").model({ endpoint: "local", model: "fake-chat" });
  expect(sent).toHaveLength(1);
});

describe("a key in the box", () => {
  const pressed = (key: string, shiftKey = false, isComposing = false) => ({
    key,
    shiftKey,
    isComposing,
  });
  const boxes = [
    { menu: false, empty: false },
    { menu: false, empty: true },
    { menu: true, empty: false },
  ] as const;

  test("ArrowUp recalls only in an empty box, where it cannot move the caret", () => {
    expect([boxKey(pressed("ArrowUp"), boxes[1]), boxKey(pressed("ArrowUp"), boxes[0])]).toEqual([
      "recall",
      "type",
    ]);
  });
});
