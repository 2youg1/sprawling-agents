// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import type { InstallChannel } from "../../wire";
import { updateOf } from "./reading";

describe("updateOf", () => {
  test("every channel has its sentence, and the command is the city's", () => {
    const channels: InstallChannel[] = ["npm", "cargo", "archive", "source"];
    expect(
      channels.map((channel) =>
        updateOf({
          alternatives: [],
          channel,
          command: channel === "source" ? null : `update ${channel}`,
        }),
      ),
    ).toEqual([
      { channel: "release_channel_npm", command: "update npm" },
      { channel: "release_channel_cargo", command: "update cargo" },
      { channel: "release_channel_archive", command: "update archive" },
      { channel: "release_channel_source", command: null },
    ]);
    expect(updateOf({ alternatives: [], channel: "npm" })).toEqual({
      channel: "release_channel_npm",
      command: null,
    });
  });
});
