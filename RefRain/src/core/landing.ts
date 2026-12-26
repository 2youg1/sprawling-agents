// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { Address, Command, IdemKey, RunId, Seq } from "../wire";
import type { CommandReceipt } from "./socket";

export interface Sent {
  readonly from: Address;
  readonly key: IdemKey;
}

export type Landing =
  | { readonly kind: "pending" }
  | { readonly kind: "here" }
  | { readonly kind: "elsewhere"; readonly run: RunId; readonly addr: Address };

export function sentFrom(command: Command): Sent | null {
  return "dispatch" in command ? { from: command.dispatch.addr, key: command.dispatch.idem } : null;
}

export function landingOf(
  sent: Sent,
  receipts: ReadonlyMap<IdemKey, CommandReceipt>,
  began: Seq | null,
): Landing {
  const receipt = receipts.get(sent.key);
  if (receipt?.kind !== "accepted" || receipt.opening === undefined) return { kind: "pending" };
  const { addr, run, seq } = receipt.opening;
  if (began !== null && seq < began) return { kind: "pending" };
  if (addr === sent.from) return { kind: "here" };
  return addr.startsWith(`${sent.from}/`) ? { kind: "elsewhere", run, addr } : { kind: "pending" };
}
