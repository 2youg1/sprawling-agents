// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { WorkspaceInfo } from "../../core/workspace";

export function mergeWorkspaces(
  latest: readonly WorkspaceInfo[],
  earlier: readonly WorkspaceInfo[],
): readonly WorkspaceInfo[] {
  const ids = new Set(latest.map((space) => space.id));
  return [...latest, ...earlier.filter((space) => !ids.has(space.id))];
}

export function restoreWorkspace(
  records: readonly WorkspaceInfo[],
  previous: string | null,
): string | null {
  return records.find((space) => space.id === previous)?.id ?? records[0]?.id ?? null;
}
