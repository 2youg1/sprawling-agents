// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";
import { mintIdem } from "../../core/idem";
import type { CommandReceipt } from "../../core/socket";
import type { IdemKey } from "../../wire";
import { IDLE, receiptOf, step, type Door, type DoorEvent, type DoorSent } from "./remote_door";

describe("door step (RefRain/spec/Views/Door.lean)", () => {
  const run = (events: readonly DoorEvent[]): { door: Door; sent: DoorSent[] } => {
    let door = IDLE;
    const sent: DoorSent[] = [];
    for (const event of events) {
      const [next, out] = step(door, event);
      door = next;
      if (out !== null) sent.push(out);
    }
    return { door, sent };
  };

  test("a refusal that arrives while nothing is in flight changes nothing", () => {
    expect(run([{ kind: "refusal", code: "E_GATE_DENIED" }])).toEqual({ door: IDLE, sent: [] });
  });

  test("a timeout keeps the result unknown and only the confirmation's own late receipt settles it", () => {
    const confirmation = mintIdem();
    const foreign = mintIdem();
    const { door: unknown, sent } = run([
      { kind: "press", opener: "key" },
      { kind: "pending" },
      { kind: "type", text: "ABCD EFGH" },
      { kind: "submit" },
      { kind: "timed_out" },
    ]);
    expect(unknown).toEqual({
      phase: { kind: "unknown", opener: "key", during: "confirming" },
      typed: "",
      focus: { kind: "opener", opener: "key" },
    });
    expect(sent).toEqual([{ kind: "replace" }, { kind: "confirm", code: "ABCD EFGH" }]);
    const receipts = new Map<IdemKey, CommandReceipt>([[foreign, { kind: "accepted" }]]);
    expect(receiptOf(confirmation, receipts)).toBeNull();
    expect(step(unknown, { kind: "press", opener: "key" })).toEqual([unknown, null]);
    receipts.set(confirmation, { kind: "accepted" });
    const received = receiptOf(confirmation, receipts);
    if (received === null) expect.unreachable("the matching receipt was discarded");
    expect(step(unknown, received)).toEqual([
      { phase: { kind: "idle" }, typed: "", focus: { kind: "opener", opener: "key" } },
      null,
    ]);
  });
});
