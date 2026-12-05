// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { describe, expect, test } from "bun:test";

import { say } from "../../../core/lang";
import { ProviderName, ServerLabel } from "../../../wire";
import * as wiring from "./account_editor";
import { lookOf } from "./accounts";
import { account, ENDPOINT, rig, typed } from "./accounts_fixture";

describe("the order of the accounts", () => {
  test("goes to the city whole, with the tuning it read back and the models it serves, and no legacy key", () => {
    const { editor, hands, sent, focus } = rig();
    wiring.move(editor, hands, "spare", "up");
    expect(
      sent.map((command) =>
        "attach_endpoint" in command
          ? { attach_endpoint: { ...command.attach_endpoint, idem: "-" } }
          : command,
      ),
    ).toEqual([
      {
        attach_endpoint: {
          name: ProviderName.make("house"),
          base_url: ENDPOINT.base_url,
          dialect: "open_ai",
          secret: null,
          auth_header: null,
          admit: ["fable"],
          named: [],
          tuning: {
            ...ENDPOINT.tuning,
            accounts: [account("spare"), account("main")],
            account_retries: null,
          },
          idem: "-",
        },
      },
    ]);
    expect(focus).toEqual(["spare:up"]);
  });

  test("a removal sends the list without the account and puts focus on the heading", () => {
    const { editor, hands, lists, focus } = rig();
    wiring.remove(editor, hands, "main");
    expect({ lists: lists(), focus }).toEqual({ lists: [[account("spare")]], focus: ["heading"] });
  });
});

describe("the key of a removed account", () => {
  const holds = { heading: () => undefined, control: () => () => undefined };

  test("is not offered for a key the vault does not hold, and the offer goes with the next change", () => {
    const { editor, hands } = rig({
      ...ENDPOINT,
      tuning: {
        ...ENDPOINT.tuning,
        accounts: [account("main"), account("spare"), account("third")],
      },
    });
    wiring.remove(editor, hands, "spare");
    expect(lookOf(editor, hands, holds).forget).toBeUndefined();
    wiring.remove(editor, hands, "main");
    expect(lookOf(editor, hands, holds).forget).not.toBeUndefined();
    typed(editor, "fourth", "");
    wiring.save(editor, hands);
    expect(lookOf(editor, hands, holds).forget).toBeUndefined();
  });
});

describe("what the look is given", () => {
  const holds = { heading: () => undefined, control: () => () => undefined };

  test("refuses an id that is not a label or is already listed, and a key read from the environment", () => {
    const { editor, hands } = rig({
      ...ENDPOINT,
      account_status: [{ id: ServerLabel.make("main"), key: "environment" }],
    });
    typed(editor, "Main", "");
    expect(lookOf(editor, hands, holds).save.why).toBe(say("en", "setup_account_id_shape"));
    typed(editor, "main", "");
    expect(lookOf(editor, hands, holds).save.why).toBe(say("en", "setup_account_id_taken"));
    wiring.edit(editor, account("main"));
    const key = lookOf(editor, hands, holds).fields.find((field) => field.name === "key");
    expect({
      why: lookOf(editor, hands, holds).save.why,
      disabled: key?.disabled,
      help: key?.help,
    }).toEqual({
      why: undefined,
      disabled: true,
      help: say("en", "setup_account_key_environment_help"),
    });
  });
});
