// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::super::payload::attached_payload;
use super::super::tuning::EndpointTuning;
use super::*;
use crate::endpoint::AuthSpec;
use kernel::{DialectKind, EventKind, EventRecord, Payload, SecretRef};
use kernel::{EventDraft, GENESIS_PREV, RunId, Seq, TimeMs};
fn record(kind: EventKind, data: Payload) -> EventRecord {
    EventRecord::from_draft(
        EventDraft {
            run: RunId::CITY,
            t: TimeMs::new(1),
            who: "owner".to_owned(),
            addr: None,
            kind,
            data,
            ig: false,
        },
        Seq::FIRST,
        GENESIS_PREV,
    )
}

use crate::endpoint::ModelFacts;
use crate::provider::registry::ConnectionKind;

fn facts(id: &str) -> ModelFacts {
    ModelFacts {
        id: id.to_owned(),
        ..ModelFacts::default()
    }
}

fn attached(name: &str, base_url: &str) -> AttachedEndpoint {
    AttachedEndpoint {
        name: name.to_owned(),
        base_url: base_url.to_owned(),
        dialect: DialectKind::OpenAi,
        connection_kind: ConnectionKind::OpenAiCompat,
        auth: AuthSpec::Bearer(SecretRef::parse("secret:provider/key").unwrap()),
        models: vec![facts("m-small"), facts("m-large")],
        probed: true,
        tuning: EndpointTuning::default(),
        facts_blob: None,
    }
}
#[test]
fn max_in_flight_survives_a_replay_and_a_snapshot() {
    let mut capped = attached("capped", "https://api.example.test/v1");
    capped.tuning.max_in_flight = Some(crate::concurrency::MaxInFlight::try_from(3).unwrap());
    let mut book = EndpointBook::new();
    for endpoint in [
        capped,
        attached("remote", "https://api.example.test/v1"),
        attached("local", "http://127.0.0.1:11434/v1"),
    ] {
        let mut line = attached_payload(&endpoint).unwrap().as_map().clone();
        if endpoint.name != "capped" {
            assert!(!line.contains_key("tuning"), "{line:?}");
            line.remove("tuning");
        }
        book.apply(&record(
            EventKind::EndpointAttached,
            Payload::new(line).unwrap(),
        ))
        .unwrap();
    }
    let restored: EndpointBook =
        serde_json::from_str(&serde_json::to_string(&book).unwrap()).unwrap();
    let limits = |book: &EndpointBook| {
        ["capped", "remote", "local"].map(|name| book.endpoints[name].transport.limit())
    };
    assert_eq!((limits(&book), limits(&restored)), ([3, 16, 4], [3, 16, 4]));
}

fn accounts() -> Vec<kernel::event::record::ProviderAccount> {
    ["first", "second"]
        .map(|id| kernel::event::record::ProviderAccount {
            id: kernel::ServerLabel::parse(id).unwrap(),
            reference: Some(kernel::SecretRef::new("providers", id).unwrap()),
            header: None,
        })
        .to_vec()
}

#[test]
fn provider_accounts_preserve_explicit_reorder_and_reject_malformed_replay() {
    let mut endpoint = attached("house", "http://127.0.0.1:11434/v1");
    endpoint.tuning.accounts = Some(accounts());
    let mut book = EndpointBook::new();
    book.absorb(
        EventKind::EndpointAttached,
        RunId::CITY,
        None,
        &attached_payload(&endpoint).unwrap(),
    )
    .unwrap();
    endpoint.tuning.accounts.as_mut().unwrap().reverse();
    book.absorb(
        EventKind::EndpointAttached,
        RunId::CITY,
        None,
        &attached_payload(&endpoint).unwrap(),
    )
    .unwrap();
    endpoint.tuning.accounts = None;
    book.absorb(
        EventKind::EndpointAttached,
        RunId::CITY,
        None,
        &attached_payload(&endpoint).unwrap(),
    )
    .unwrap();
    let kept = book.endpoints().next().unwrap();
    assert_eq!(
        kept.tuning
            .accounts
            .as_ref()
            .unwrap()
            .iter()
            .map(|account| account.id.as_str())
            .collect::<Vec<_>>(),
        ["second", "first"]
    );
    assert_eq!(
        kept.first_auth().unwrap(),
        AuthSpec::Bearer(SecretRef::new("providers", "second").unwrap())
    );
    let encoded = serde_json::to_vec(&book).unwrap();
    let restored: EndpointBook = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(
        serde_json::to_value(&restored).unwrap(),
        serde_json::to_value(&book).unwrap()
    );
    let mut payload = attached_payload(kept).unwrap().as_map().clone();
    payload.get_mut("tuning").unwrap()["accounts"][0]["reference"] = serde_json::json!("plain");
    assert!(
        book.absorb(
            EventKind::EndpointAttached,
            RunId::CITY,
            None,
            &Payload::new(payload).unwrap()
        )
        .is_err()
    );
}

proptest::proptest! {
    #[test]
    fn failed_attempt_traces_preserve_the_lean_binding(
        attempted in proptest::collection::vec(0u8..8, 0..32),
    ) {
        let mut book = EndpointBook::new();
        let addr = kernel::Address::parse("lab/session").unwrap();
        let run = RunId::from_bytes([9; 16]);
        book.absorb(EventKind::RunStarted, run, Some(&addr), &Payload::empty()).unwrap();
        let called = |id: &str| Payload::of(&kernel::event::record::ModelCalled {
            model: "fixture".to_owned(), segments: Vec::new(),
            provider_account: Some(kernel::event::record::ProviderAccountBinding {
                provider: "house".to_owned(), account: kernel::ServerLabel::parse(id).unwrap(),
            }),
        }).unwrap();
        book.absorb(EventKind::ModelCalled, run, Some(&addr), &called("bound")).unwrap();
        book.absorb(EventKind::ModelReturned, run, None, &Payload::empty()).unwrap();
        for id in attempted {
            book.absorb(EventKind::ModelCalled, run, Some(&addr), &called(&format!("account{id}"))).unwrap();
            proptest::prop_assert_eq!(book.session_account(&addr, "house").unwrap().as_str(), "bound");
        }
        book.absorb(EventKind::RunFrozen, run, Some(&addr), &Payload::empty()).unwrap();
        proptest::prop_assert_eq!(book.session_account(&addr, "house").unwrap().as_str(), "bound");
    }
}
