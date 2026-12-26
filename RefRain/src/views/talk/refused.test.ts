// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { toFragment } from "../../core/route";
import { failedLook } from "./refused";
import type { Way } from "./refused";
import type { AxError } from "../../wire";

const OVERFLOW: AxError = {
  action: "call the model",
  code: "E_PROVIDER",
  nearby: [],
  provider: { kind: "overflow", status: 400 },
  recovery: "start a new session with /new",
  retry: "no",
  subject: "gallery/model",
};

const BUSY: AxError = {
  action: "write src/lib.rs",
  code: "E_WORKTREE_BUSY",
  nearby: [],
  recovery: "another run holds this worktree",
  retry: "yes",
  subject: "shop/main",
};

const SETTINGS: Way = {
  kind: "link",
  text: "open model settings",
  href: toFragment({ kind: "setup" }),
};

describe("a message that got no reply", () => {
  test("the caller cannot offer a repeat when the city cannot confirm the effect", () => {
    const hands = { settings: "absent", onRetry: () => undefined } as const;
    const unknown = { ...BUSY, retry: "unknown" } as const;
    expect(failedLook("en", "no reply", unknown, hands).ways).toEqual([]);
    expect(failedLook("en", "no reply", OVERFLOW, hands).ways).toEqual([]);
    expect(failedLook("en", "no reply", BUSY, hands).ways[0]?.kind).toBe("press");
  });

  test("folds nothing when the city's sentence is the next step, and a caller's settings answer wins", () => {
    const said: AxError = {
      ...BUSY,
      recovery: "Wait for the other run working in this tree to finish, then try again.",
    };
    const look = failedLook("en", "no reply", said, { settings: "offered", onRetry: undefined });
    expect([look.fold, look.ways]).toEqual([undefined, [SETTINGS]]);
    expect(
      failedLook("en", "no reply", OVERFLOW, { settings: "absent", onRetry: undefined }).ways,
    ).toEqual([]);
  });
});

test("an ambiguous legacy condition requires a choice without bypassing retry restrictions", () => {
  const calls: boolean[] = [];
  const hands = {
    settings: "absent",
    onRetry: (keep = false) => {
      calls.push(keep);
    },
    retryCondition: "a former default",
  } as const;
  const retry = failedLook("en", "no reply", BUSY, hands);
  expect(retry.lines.some((line) => line.text.includes(hands.retryCondition))).toBe(true);
  expect(retry.ways.map((way) => (way.kind === "press" ? way.label : null))).toEqual([
    "retry without condition",
    "retry with this condition",
  ]);
  for (const way of retry.ways) if (way.kind === "press") way.onPress();
  expect(calls).toEqual([false, true]);
  expect(failedLook("zh", "no reply", OVERFLOW, hands).ways).toEqual([]);
  expect(failedLook("zh", "no reply", { ...BUSY, retry: "unknown" }, hands).ways).toEqual([]);
});
