// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::RunId;

use super::{LAB, address};

const EARS: &str = "whisper-1";

pub(crate) const OPEN_LAB: &str = "confidential = false\nwrite = \"everything\"\n";

#[test]
fn a_confidential_building_is_not_offered_a_transcription_endpoint_off_this_machine() {
    let dir = tempfile::tempdir().unwrap();
    let (factory, offered, _) = crate::script::scripted(Vec::new());
    let (mut worker, _) = crate::city::city_with_a_model(dir.path(), factory);

    choose(
        &mut worker,
        "http://transcribe.invalid/v1",
        kernel::ModelTag::Transcribe,
        EARS,
    );
    crate::city::raise(&mut worker, LAB.building, "minimal");
    crate::city::rules(
        dir.path(),
        LAB.building,
        "confidential = true\nwrite = \"everything\"\n",
    );
    crate::city::move_in(dir.path(), LAB.room);

    let dispatched = crate::city::dispatch(&mut worker, LAB.room);

    let offered = offered.lock().unwrap().clone();
    assert!(
        !offered.is_empty(),
        "the run was offered nothing: {dispatched:?}"
    );
    assert!(
        offered.iter().all(|name| name != "transcribe"),
        "{offered:?}"
    );
}

pub(crate) fn stored_for(city: &Path, building: &str, bytes: &[u8]) -> kernel::B3Hash {
    storage::Cas::open(&kernel::layout::CityLayout::new(city).cas())
        .unwrap()
        .put_for(
            bytes,
            &storage::BlockOrigin {
                run: RunId::CITY,
                building: address(building),
            },
        )
        .unwrap()
}

pub(crate) fn choose(
    worker: &mut accounting::worker::RunWorker,
    base_url: &str,
    tag: kernel::ModelTag,
    model: &str,
) {
    let endpoint = wire::ProviderName::parse(tag.as_str()).unwrap();
    let idem = |what: &[u8]| kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, what);
    worker
        .handle(wire::Command::AttachEndpoint {
            name: endpoint.clone(),
            base_url: base_url.to_owned(),
            dialect: kernel::DialectKind::OpenAi,
            secret: None,
            auth_header: None,
            admit: vec![model.to_owned()],
            named: Vec::new(),

            tuning: wire::EndpointTuning {
                timeout_ms: Some(2_000),
                request_max_retries: Some(0),
                ..wire::EndpointTuning::default()
            },
            idem: idem(format!("attach {tag}").as_bytes()),
        })
        .unwrap();
    worker
        .handle(wire::Command::SelectModel {
            endpoint,
            model: model.to_owned(),
            tag,
            context_tokens: kernel::Window::new(131_072),
            max_output_tokens: kernel::Ceiling::new(4_096),
            input: None,
            idem: idem(format!("select {tag}").as_bytes()),
        })
        .unwrap();
}

pub(crate) fn read_request(stream: &mut std::net::TcpStream) -> String {
    use std::io::Read as _;
    let mut seen = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let read = stream.read(&mut chunk).unwrap();
        if read == 0 {
            break;
        }
        seen.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&seen);
        let Some((head, _)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let declared: usize = head
            .lines()
            .find_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(|length| length.trim().parse().unwrap())
            })
            .unwrap_or(0);

        if seen.len() >= head.len().saturating_add(4).saturating_add(declared) {
            break;
        }
    }
    String::from_utf8_lossy(&seen).into_owned()
}
