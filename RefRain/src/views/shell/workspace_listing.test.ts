// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { mergeWorkspaces, restoreWorkspace } from "./workspace_listing";

const first = { id: "one", name: "one", root: "/one", recent: [] };
const second = { id: "two", name: "two", root: "/two", recent: [] };

test("a late workspace listing cannot discard registrations or restore an older record", () => {
  const registered = mergeWorkspaces([second], [first]);
  expect(mergeWorkspaces(registered, [])).toEqual([second, first]);
  const third = { id: "three", name: "three", root: "/three", recent: [] };
  const earlier = [first, third, { ...second, name: "old" }];
  expect(mergeWorkspaces(registered, earlier)).toEqual([second, first, third]);
});

test("a remembered workspace can be reopened only while it is still registered", () => {
  expect(restoreWorkspace([], first.id)).toBeNull();
  expect(restoreWorkspace([second], first.id)).toBe(second.id);
  expect(restoreWorkspace([first, second], second.id)).toBe(second.id);
});
