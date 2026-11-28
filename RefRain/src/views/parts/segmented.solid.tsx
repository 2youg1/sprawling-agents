// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { createEffect, createMemo, createUniqueId } from "solid-js";
import { lookOf } from "./segmented";
import type { HoldCell, SegmentedProps } from "./segmented";
import Look from "./segmented.look.solid";

export function useSegmented<V extends string>(props: SegmentedProps<V>) {
  const uid = createUniqueId();
  const drawn = new Map<V, HTMLButtonElement>();
  const refs = new Map<V, HoldCell>();
  function hold(value: V): HoldCell {
    const kept = refs.get(value);
    if (kept !== undefined) return kept;
    const wired: HoldCell = (node) => {
      drawn.set(value, node);
    };
    refs.set(value, wired);
    return wired;
  }
  const look = createMemo(() =>
    lookOf(props, uid, {
      focus: (value) => {
        const node = drawn.get(value);
        if (node?.isConnected === true) node.focus();
      },
      hold,
    }),
  );
  createEffect(
    () => new Set(props.options.map(({ value }) => value)),
    (values) => {
      for (const value of refs.keys()) {
        if (values.has(value)) continue;
        refs.delete(value);
        drawn.delete(value);
      }
    },
  );
  return look;
}

export default function Segmented<V extends string>(props: SegmentedProps<V>) {
  const look = useSegmented(props);
  return <Look {...look()} />;
}
