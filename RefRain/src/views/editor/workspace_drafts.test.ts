// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { expect, test } from "bun:test";
import { flush } from "solid-js";
import { loadPreferences } from "../../core/prefs";
import { keptRows, memory } from "../../core/rows";
import { get } from "../../core/store";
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

test("undo abandons only the restored draft's rejected browser write", () => {
  const prefs = fullBrowser();
  const writing = workspaceDrafts(prefs);
  expect(writing.open("paper", ORIGINAL, 5)).toEqual([]);
  writing.keep(ORIGINAL, 5, SENT);
  expect(get(prefs.draftUnkept(AT))).toBe(true);
  writing.close();

  const reviewing = workspaceDrafts(prefs);
  expect(reviewing.open("paper", ACCEPTED, 10)).toEqual([]);
  reviewing.keep(ACCEPTED, 10, []);
  reviewing.close();

  const returned = workspaceDrafts(prefs);
  expect(returned.open("paper", ORIGINAL, 5)).toEqual(SENT);
  returned.keep(ORIGINAL, 5, []);
  expect([prefs.draft(AT), get(prefs.draftUnkept(AT))]).toEqual(["", false]);
  returned.close();
});

test("a detached save receipt leaves the reopened editor's newer tab draft", () => {
  const prefs = fullBrowser();
  const sent = workspaceDrafts(prefs);
  sent.open("paper", ORIGINAL, 5);
  sent.keep(ORIGINAL, 5, SENT);
  sent.close();

  const editing = workspaceDrafts(prefs);
  expect(editing.open("paper", ORIGINAL, 5)).toEqual(SENT);
  editing.keep(ORIGINAL, 5, FOLLOWING);
  sent.keep(ACCEPTED, 10, [{ from: 10, to: 10, insert: " sent after save" }]);
  editing.close();

  const returned = workspaceDrafts(prefs);
  expect([prefs.storedDraft(AT), returned.open("paper", ORIGINAL, 5)]).toEqual(["", FOLLOWING]);
  returned.close();
});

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
