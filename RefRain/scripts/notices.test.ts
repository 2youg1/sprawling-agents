// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { noticesText } from "./notices";

describe("third-party notices", () => {
  test("the file states each package with its licence texts verbatim, line endings folded", () => {
    expect(
      noticesText(
        [
          {
            name: "effect",
            version: "3.22.1",
            license: "MIT",
            texts: ["MIT License\r\n\r\nCopyright (c) E\r\n"],
          },
          {
            name: "solid-js",
            version: "2.0.3",
            license: "MIT",
            texts: ["Copyright (c) S\n", "NOTICE text\n"],
          },
        ],
        ["Libron-OFL.txt", "MapleMono-OFL.txt"],
      ),
    ).toBe(
      [
        "The npm packages this bundle was built from, each with the licence text it ships.",
        "The fonts this bundle ships carry theirs as fonts/Libron-OFL.txt, fonts/MapleMono-OFL.txt.",
        "",
        "-".repeat(72),
        "",
        "effect 3.22.1 (MIT)",
        "",
        "MIT License",
        "",
        "Copyright (c) E",
        "",
        "-".repeat(72),
        "",
        "solid-js 2.0.3 (MIT)",
        "",
        "Copyright (c) S",
        "",
        "NOTICE text",
        "",
      ].join("\n"),
    );
  });
});
