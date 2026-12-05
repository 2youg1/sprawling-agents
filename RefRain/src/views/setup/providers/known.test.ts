// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import type { KnownHost } from "../../../wire";
import { picked } from "./known";

describe("the vendor picker", () => {
  test("falls to the host's main face when it does not", () => {
    const anthropicOnly: KnownHost = {
      host: "api.anthropic.com",
      faces: [{ dialect: "anthropic", base_url: "https://api.anthropic.com/v1" }],
    };
    expect(picked(anthropicOnly, "chat")).toEqual({
      wireApi: "messages",
      baseUrl: "https://api.anthropic.com/v1",
    });
  });
});
