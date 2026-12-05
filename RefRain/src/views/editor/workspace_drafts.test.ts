// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { flush } from "solid-js";
import { loadPreferences } from "../../core/prefs";
import { keptRows, memory } from "../../core/rows";
import { B3Hash } from "../../wire";
import { workspaceDrafts } from "./workspace_drafts";

const ORIGINAL = B3Hash.make("a".repeat(64));
const ACCEPTED = B3Hash.make("b".repeat(64));
const AT = "workspace-document:paper";
const SENT = [{ from: 5, to: 5, insert: " sent" }];
const FOLLOWING = [{ from: 5, to: 5, insert: " sent again" }];

function fullBrowser(durable = memory()) {
  return loadPreferences(
    keptRows(() => ({
      ...durable,
      setItem: () => {
        JSON.parse("");
      },
    })),
    "en",
  );
}

test("a refused draft stays in Earlier through a file change and editing the new version", () => {
  const prefs = fullBrowser();
  const old = workspaceDrafts(prefs);
  old.open("paper", ORIGINAL, 5);
  old.keep(ORIGINAL, 5, SENT);
  old.close();

  const current = workspaceDrafts(prefs);
  expect(current.open("paper", ACCEPTED, 5)).toEqual([]);
  flush();
  expect(current.earlier()).toEqual([{ version: ORIGINAL, changes: SENT }]);
  current.keep(ACCEPTED, 5, FOLLOWING);
  flush();
  expect(current.earlier()).toEqual([{ version: ORIGINAL, changes: SENT }]);
  current.close();
});

test("discarding a stored old draft keeps the valid draft in the tab", () => {
  const durable = memory();
  const row = `sprawling.draft.${AT}`;
  durable.setItem(row, JSON.stringify({ version: ORIGINAL, changes: SENT }));
  const prefs = fullBrowser(durable);
  const current = workspaceDrafts(prefs);
  current.open("paper", ACCEPTED, 5);
  current.keep(ACCEPTED, 5, FOLLOWING);
  flush();
  expect(current.earlier()).toEqual([{ version: ORIGINAL, changes: SENT }]);
  expect(current.discard(current.earlier())).toBe(true);
  flush();
  expect([current.earlier(), current.unkept(), durable.getItem(row)]).toEqual([[], true, null]);
  current.close();

  const reopened = workspaceDrafts(prefs);
  expect(reopened.open("paper", ACCEPTED, 5)).toEqual(FOLLOWING);
  reopened.close();
});
