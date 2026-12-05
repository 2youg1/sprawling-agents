// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::worker::fixture::*;

#[test]
fn deleting_every_log_line_leaves_the_history_byte_identical() {
    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![
            completion("editing", Some(("tu_1", "lab/room1/notes.md"))),
            completion("done", None),
        ],
    );
    let run_city = |log: runtime::diagnostics::Diagnostics| {
        let held = tempfile::tempdir().unwrap();

        let dir = held.path().join("kiln");
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.as_path();
        let report = init_city(dir).unwrap();
        let base_url = base_url.clone();
        let mut worker = RunWorker::new(dir, log, hands()).unwrap();
        worker
            .handle(wire::Command::AttachEndpoint {
                name: wire::ProviderName::parse("house").unwrap(),
                base_url,
                dialect: kernel::DialectKind::OpenAi,
                secret: None,
                auth_header: None,
                admit: Vec::new(),
                named: Vec::new(),
                tuning: wire::EndpointTuning::default(),
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"attach"),
            })
            .unwrap();
        worker
            .handle(wire::Command::SelectModel {
                endpoint: wire::ProviderName::parse("house").unwrap(),
                model: "m-local".to_owned(),
                tag: kernel::ModelTag::Main,
                context_tokens: kernel::Window::new(32_768),
                max_output_tokens: kernel::Ceiling::new(4_096),
                input: None,
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"select"),
            })
            .unwrap();

        let _ = worker.handle(wire::Command::Cancel {
            run: RunId::CITY,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"cancel"),
        });
        let lines = runtime::replay::verify_ledger_dir(&report.ledger_dir)
            .unwrap()
            .raw_lines()
            .to_vec();

        lines
            .iter()
            .map(|line| {
                let mut record: serde_json::Value =
                    serde_json::from_slice(line).unwrap_or(serde_json::Value::Null);
                for volatile in ["t", "seq", "prev", "hash", "run", "id"] {
                    if let Some(map) = record.as_object_mut() {
                        map.remove(volatile);
                    }
                }
                record.to_string()
            })
            .collect::<Vec<String>>()
    };

    let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = std::sync::Arc::clone(&written);
    let noisy = runtime::diagnostics::Diagnostics::new(
        runtime::diagnostics::Level::Wire,
        Box::new(move |entry: runtime::diagnostics::Entry<'_>| {
            sink.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(runtime::diagnostics::render(entry));
        }),
    );
    let with_logs = run_city(noisy);
    let without_logs = run_city(runtime::diagnostics::Diagnostics::off());
    assert_eq!(with_logs, without_logs);
    assert!(!with_logs.is_empty(), "the scenario has to do something");

    assert!(
        !written
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty(),
        "the run with logging on wrote no lines"
    );
}
