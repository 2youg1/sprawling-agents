// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { carried } from "./carry";

describe("a change of reading", () => {
  const away = { cursor: 9000, top: 120 };

  test("from the source or the diff, the preview opens at the editor's top line", () => {
    expect([carried("source", "preview", away, 0), carried("diff", "preview", away, 0)]).toEqual([
      { kind: "preview_at", offset: 120 },
      { kind: "preview_at", offset: 120 },
    ]);
  });
});
