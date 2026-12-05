// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { sourceOf, sourceRefusal } from "./raise";

describe("the raise page", () => {
  test("the import box carries an absolute path, keeps an empty box out of the frame, and refuses a relative one", () => {
    expect(
      ["", "  ", "C:\\work\\lab", "/work/lab", "\\\\host\\share\\lab", "lab", "~/lab"].map(
        (written) => [sourceOf(written), sourceRefusal(written)],
      ),
    ).toEqual([
      [null, null],
      [null, null],
      ["C:\\work\\lab", null],
      ["/work/lab", null],
      ["\\\\host\\share\\lab", null],
      ["lab", "raise_source_relative"],
      ["~/lab", "raise_source_relative"],
    ]);
  });
});
