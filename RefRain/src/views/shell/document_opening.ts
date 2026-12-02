// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { get, readonly, writable } from "../../core/store";
import type { LibraryTarget } from "./file_library";

interface Repair {
  readonly workspace: string;
  readonly id: string;
  readonly path: string;
}

interface Reading {
  readonly kind: "reading";
  readonly repair: Repair | null;
}

interface Relinking {
  readonly kind: "relinking";
  readonly error: unknown;
  readonly repair: Repair;
}

interface Failed {
  readonly kind: "failed";
  readonly error: unknown;
  readonly repair: Repair | null;
}

type Request = Reading | Relinking;
type Opening = Request | Failed | { readonly kind: "idle" };

const IDLE: Opening = { kind: "idle" };

export function documentOpening() {
  const state = writable<Opening>(IDLE);
  const owns = (request: Request): boolean => get(state) === request;
  const clear = (): void => {
    state.set(IDLE);
  };

  return {
    state: readonly(state),
    owns,
    clear,
    read(workspace: string, target: LibraryTarget): Reading {
      const repair = "id" in target ? { workspace, id: target.id, path: "" } : null;
      const request: Reading = { kind: "reading", repair };
      state.set(request);
      return request;
    },
    relink(): Relinking | null {
      const reading = get(state);
      if (reading.kind !== "failed" || reading.repair === null) return null;
      const path = reading.repair.path.trim();
      if (path === "") return null;
      const request: Relinking = {
        kind: "relinking",
        error: reading.error,
        repair: { ...reading.repair, path },
      };
      state.set(request);
      return request;
    },
    changePath: (path: string): void => {
      const reading = get(state);
      if (reading.kind === "failed" && reading.repair !== null)
        state.set({ ...reading, repair: { ...reading.repair, path } });
    },
    finish(request: Request): void {
      if (owns(request)) clear();
    },
    fail(request: Request, error: unknown): void {
      if (owns(request)) state.set({ kind: "failed", error, repair: request.repair });
    },
  };
}
