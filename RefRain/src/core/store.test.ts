// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { readonly, writable } from "./store";

test("mutating an object republishes it while repeated primitives and NaN stay quiet", () => {
  const object = { version: 1 };
  const source = writable<number | typeof object>(NaN);
  const seen: (number | typeof object)[] = [];
  const stop = readonly(source).subscribe((value) => seen.push(value));
  source.set(NaN);
  source.set(-0);
  source.set(0);
  source.set(object);
  object.version = 2;
  source.set(object);
  stop();
  expect(seen).toHaveLength(4);
});
