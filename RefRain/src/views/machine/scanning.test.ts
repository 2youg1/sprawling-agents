// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { scanningOf } from "./scanning";

describe("scanningOf", () => {
  test("macOS and Linux say why there is nothing to read, and a stopped scanner says it is off", () => {
    expect([scanningOf("does_not_apply"), scanningOf("stopped")]).toEqual([
      [
        {
          subject: "machine_scan_realtime",
          found: { key: "machine_scan_not_windows", said: null },
        },
      ],
      [{ subject: "machine_scan_realtime", found: { key: "machine_scan_stopped", said: null } }],
    ]);
  });
});
