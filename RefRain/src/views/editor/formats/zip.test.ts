// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { deflated, utf8, zipOf } from "../../gallery/fmt_samples";
import { unpack } from "./zip";

describe("unpack", () => {
  test("reads stored and deflated parts as the directory states them", async () => {
    const text = utf8("<w:document>".repeat(200));
    const archive = zipOf([
      { name: "a.txt", bytes: utf8("stored") },
      { name: "word/document.xml", bytes: text, packed: await deflated(text) },
    ]);
    expect(await unpack(archive)).toEqual({
      kind: "unpacked",
      parts: new Map([
        ["a.txt", utf8("stored")],
        ["word/document.xml", text],
      ]),
    });
  });

  test("stops a part that inflates past the size it promised", async () => {
    const bomb = new Uint8Array(1024 * 1024);
    const archive = zipOf([
      { name: "word/document.xml", bytes: bomb, packed: await deflated(bomb), stated: 1024 },
    ]);
    expect(await unpack(archive)).toEqual({ kind: "refused", why: "shape" });
  });
});
