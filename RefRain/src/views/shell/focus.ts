// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { Option } from "effect";
import { current, toFragment, type AddressBar, type View } from "../../core/route";

const requested = new WeakMap<AddressBar, { from: string; to: string }>();

export const composerArrival = {
  request(bar: AddressBar, target: View): void {
    const source = Option.getOrNull(current(bar));
    if (source === null || target.kind !== "talk") {
      requested.delete(bar);
      return;
    }
    requested.set(bar, { from: toFragment(source), to: toFragment(target) });
  },
  take(bar: AddressBar, source: View, target: View): boolean {
    const route = requested.get(bar);
    requested.delete(bar);
    return (
      route !== undefined && route.from === toFragment(source) && route.to === toFragment(target)
    );
  },
};

export function focusComposer(): boolean {
  const editor = document.querySelector<HTMLElement>(
    "#workspace-conversation textarea, main textarea",
  );
  if (editor?.closest("[inert]") !== null) return false;
  editor.focus();
  return document.activeElement === editor;
}

export function focusTitle(): void {
  const main = document.getElementById("main");
  const target = main?.querySelector<HTMLElement>("h1") ?? main;
  if (target != null) {
    target.tabIndex = -1;
    target.focus();
  }
}

export function focusRoute(): void {
  const target = document.querySelector<HTMLElement>("#main [data-route-focus]");
  if (target === null) focusTitle();
  else target.focus();
}

export function focusNavigation(
  heading = document.querySelector<HTMLElement>("#workspace-navigation [data-navigation-heading]"),
): void {
  const active = document.activeElement;
  if (
    active !== null &&
    heading?.closest("section")?.contains(active) &&
    active.closest("[hidden], [inert]") === null
  )
    return;
  heading?.focus({ preventScroll: true });
}
