// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const BASES: [u64; 9] = [
    500, 1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 60_000, 60_000,
];

fn run(tail: u8) -> RunId {
    let mut bytes = [
        0x01, 0x93, 0x2a, 0x7c, 0x10, 0x00, 0x70, 0x00, 0x80, 0, 0, 0, 0, 0, 0, 0,
    ];
    bytes[15] = tail;
    RunId::from_bytes(bytes)
}

fn waits(dog: &mut Watchdog, count: usize) -> Vec<u64> {
    (0..count)
        .map(
            |_| match dog.on_provider_failure(&provider_error(true), TimeMs::new(0)) {
                Disposal::BackOff { until, .. } => until.value(),
                other => panic!("a retriable failure under its ceiling backs off: {other:?}"),
            },
        )
        .collect()
}

fn within_schedule(waits: &[u64]) -> bool {
    waits
        .iter()
        .zip(BASES)
        .all(|(wait, base)| (base..=base + base / 2).contains(wait))
}

fn provider_error(retriable: bool) -> AxError {
    let draft = AxError::failure(AxCode::Provider, "call the model", "the provider said no");
    let draft = if retriable { draft.retriable() } else { draft };
    draft.with_recovery("dispatch again, or attach a second endpoint")
}

use kernel::ProviderFailureKind;
use kernel::account_recovery::AccountRetries;
use kernel::model::{AccountRoster, RosterEntry};

fn label(name: &str) -> ServerLabel {
    ServerLabel::parse(name).unwrap()
}

fn roster(accounts: &[(&str, bool)], current: &str, retries: AccountRetries) -> AccountRoster {
    AccountRoster {
        provider: "house".to_owned(),
        accounts: accounts
            .iter()
            .map(|(name, usable)| RosterEntry {
                account: label(name),
                usable: *usable,
            })
            .collect(),
        current: label(current),
        retries,
    }
}

fn rejected_key() -> AxError {
    AxError::provider(
        ProviderFailureKind::Refused { status: 401 },
        "call the model",
        "401 Unauthorized",
    )
    .account_unusable()
    .with_recovery("file another key")
}

fn busy() -> AxError {
    AxError::provider(
        ProviderFailureKind::Refused { status: 429 },
        "call the model",
        "429 Too Many Requests",
    )
    .retriable()
    .with_recovery("wait, then ask again")
}

fn switched_to(name: &str, failure: &AxError) -> Disposal {
    Disposal::Switch {
        to: label(name),
        code: *failure.code(),
        subject: failure.subject().to_owned(),
    }
}

#[test]
fn several_accounts_switch_on_a_rejected_key_and_after_the_busy_budget() {
    let mut dog = Watchdog::new(Retries::UntilHalted, run(1));
    dog.open_round(Some(roster(
        &[("a", true), ("b", true), ("c", true)],
        "a",
        AccountRetries::One,
    )))
    .unwrap();
    let first = dog.on_provider_failure(&rejected_key(), TimeMs::new(0));
    assert_eq!(first, switched_to("b", &rejected_key()));
    let payload = serde_json::to_value(dog.fired_payload(&first).unwrap()).unwrap();
    assert_eq!(
        (&payload["action"], &payload["to"], &payload["code"]),
        (
            &serde_json::json!("switch"),
            &serde_json::json!("b"),
            &serde_json::json!("E_PROVIDER")
        )
    );
    let waits = waits(&mut dog, 1);
    assert!(
        within_schedule(&waits),
        "the new account starts from the first wait: {waits:?}"
    );
    assert_eq!(
        dog.on_provider_failure(&busy(), TimeMs::new(0)),
        switched_to("c", &busy()),
        "one resend spent, the next account takes the request"
    );
}
