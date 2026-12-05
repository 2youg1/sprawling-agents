// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::worker::fixture::*;
use crate::worker::*;

#[test]
fn a_dispatch_without_a_provider_fails_saying_what_to_configure() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();

    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let err = worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "anything".to_owned(),
            goal: "anything".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap_err();
    assert!(
        err.recovery().contains("settings page"),
        "got: {}",
        err.recovery()
    );
}

#[test]
fn a_loopback_endpoint_with_a_credential_sends_it_on_every_call() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let (base_url, provider) = fake_openai(&["m-key"], vec![completion("done", None)]);
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    worker
        .handle(wire::Command::PutSecret {
            realm: "proxy".to_owned(),
            name: "key".to_owned(),
            value: kernel::Sealed::new(Box::new("sk-proxy-credential".to_owned())),
        })
        .unwrap();
    worker
        .handle(wire::Command::AttachEndpoint {
            name: wire::ProviderName::parse("proxied").unwrap(),
            base_url,
            dialect: kernel::DialectKind::OpenAi,
            secret: Some("secret:proxy/key".to_owned()),
            auth_header: None,
            admit: Vec::new(),
            named: Vec::new(),
            tuning: wire::EndpointTuning::default(),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"attach"),
        })
        .unwrap();
    worker
        .handle(wire::Command::SelectModel {
            endpoint: wire::ProviderName::parse("proxied").unwrap(),
            model: "m-key".to_owned(),
            tag: kernel::ModelTag::Main,
            context_tokens: kernel::Window::new(32_768),
            max_output_tokens: kernel::Ceiling::new(4_096),
            input: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"select"),
        })
        .unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "say done".to_owned(),
            goal: "auth on the wire".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    let chat = provider
        .exchanges()
        .into_iter()
        .find(|head| head.starts_with("POST"))
        .expect("the dispatch called the model");

    assert!(
        chat.to_ascii_lowercase()
            .contains("authorization: bearer sk-proxy-credential"),
        "the chat call must carry the credential; head was:\n{chat}"
    );
}

pub(super) fn ledger_text(ledger_dir: &std::path::Path) -> String {
    runtime::replay::verify_ledger_dir(ledger_dir)
        .unwrap()
        .raw_lines()
        .iter()
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect::<Vec<String>>()
        .join("\n")
}

pub(super) fn selected_lines(ledger_dir: &std::path::Path) -> Vec<serde_json::Value> {
    runtime::replay::verify_ledger_dir(ledger_dir)
        .unwrap()
        .raw_lines()
        .iter()
        .map(|line| kernel::EventRecord::parse_line(line).unwrap())
        .filter(|record| record.kind() == kernel::EventKind::ModelSelected)
        .map(|record| {
            let data = record.data().as_map();
            let mut picked = serde_json::Map::new();
            for key in [
                "context_tokens",
                "window_from",
                "max_output_tokens",
                "ceiling_from",
            ] {
                picked.insert(
                    key.to_owned(),
                    data.get(key).cloned().unwrap_or(serde_json::Value::Null),
                );
            }
            serde_json::Value::Object(picked)
        })
        .collect()
}
