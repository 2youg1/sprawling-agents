// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { Ui } from "../../ui";
import type { ApprovalId, ApprovalItem } from "../../wire";
import { grouped } from "../talk/waiting";
import { get, readonly, writable, type Writable } from "../../core/store";

const wanted = writable<string | null>(null);
export const wantedRows = readonly(wanted);

export function returnTo(row: string): void {
  wanted.set(row);
}

export function wantedRow(): string | null {
  return get(wanted);
}

export function takeRow(): void {
  wanted.set(null);
}

export interface ApprovalTarget {
  readonly id: ApprovalId;
  readonly opener: HTMLButtonElement;
}

const destinations = new WeakMap<Ui, Writable<ApprovalTarget | null>>();

export function approvalTarget(surface: Ui): Writable<ApprovalTarget | null> {
  const known = destinations.get(surface);
  if (known !== undefined) return known;
  const held = writable<ApprovalTarget | null>(null);
  destinations.set(surface, held);
  return held;
}

export function approvalCard(
  items: readonly ApprovalItem[],
  id: ApprovalId,
): ApprovalId | undefined {
  return grouped(items).find((group) => group.items.some((item) => item.id === id))?.first.id;
}
