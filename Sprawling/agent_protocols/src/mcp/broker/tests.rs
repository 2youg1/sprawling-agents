// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::wildcard_enum_match_arm,
    clippy::let_underscore_must_use,
    clippy::let_underscore_untyped,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use std::io::{Read as _, Write as _};

use kernel::Sealed;

use super::Broker;

fn scripted_broker(answers: Vec<(u16, String)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}/", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        answers
            .into_iter()
            .map(|(status, body)| {
                let (mut stream, _) = listener.accept().unwrap();
                let request = request_from(&mut stream);
                let answer = format!(
                    "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\n\
                     content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(answer.as_bytes()).unwrap();
                request
            })
            .collect()
    });
    (origin, handle)
}

fn request_from(stream: &mut std::net::TcpStream) -> String {
    let mut request = String::new();
    let mut chunk = [0u8; 8192];
    loop {
        let read = stream.read(&mut chunk).unwrap();
        if read == 0 {
            return request;
        }
        request.push_str(&String::from_utf8_lossy(&chunk[..read]));
        let Some(head_end) = request.find("\r\n\r\n") else {
            continue;
        };
        let declared = request[..head_end]
            .lines()
            .find_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length: ")
                    .map(|length| length.trim().parse::<usize>().unwrap())
            })
            .unwrap_or(0);
        if request.len() >= head_end + 4 + declared {
            return request;
        }
    }
}

fn key() -> Sealed<String> {
    Sealed::new(Box::new("ak_test".to_owned()))
}

#[test]
fn a_refused_key_reads_as_a_missing_credential_rather_than_a_provider_fault() {
    let (url, handle) = scripted_broker(vec![(401, "{}".to_owned())]);
    let broker = Broker::at(&url, key()).unwrap();

    let refusal = broker.shelf("acme").unwrap_err();

    assert_eq!(*refusal.code(), kernel::AxCode::CredentialMissing);
    assert!(
        !refusal.recovery().is_empty(),
        "a refusal a person reads names what to do about it"
    );
    drop(handle.join());
}
