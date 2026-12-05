// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::Outbound as _;

fn vault() -> gateway::SecretResolver {
    Box::new(|reference: &kernel::SecretRef| {
        Ok(kernel::Sealed::new(Box::new(format!(
            "held-{}",
            reference.name()
        ))))
    })
}

#[cfg(test)]
fn fake_server(status: u16, body: String) -> (String, std::thread::JoinHandle<String>) {
    use std::io::{Read as _, Write as _};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = vec![0u8; 65536];
        let read = stream.read(&mut buf).unwrap();
        let seen = String::from_utf8_lossy(&buf[..read]).into_owned();
        let head = format!(
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(body.as_bytes()).unwrap();
        seen
    });
    (format!("http://{addr}/mcp"), handle)
}

fn answer_of_length(len: usize) -> String {
    let envelope = "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"pad\":\"\"}}";
    let filling = "x".repeat(len.saturating_sub(envelope.len()));
    let body = format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"pad\":\"{filling}\"}}}}");
    assert_eq!(body.len(), len);
    body
}

#[test]
fn an_answer_at_the_ceiling_is_read() {
    let (url, server) = fake_server(200, answer_of_length(crate::MESSAGE_CEILING));
    let mut held = HttpServer::open(&url, &[], &vault()).unwrap();

    let answer = held
        .call("{\"id\":1}", crate::EXTERNAL_CALL_PATIENCE)
        .unwrap();

    drop(server.join());
    assert_eq!(answer.len(), crate::MESSAGE_CEILING);
}

#[test]
fn an_answer_past_the_ceiling_is_refused_rather_than_read_whole() {
    let (url, server) = fake_server(
        200,
        answer_of_length(crate::MESSAGE_CEILING.saturating_add(1)),
    );
    let mut held = HttpServer::open(&url, &[], &vault()).unwrap();

    let answer = held.call("{\"id\":1}", crate::EXTERNAL_CALL_PATIENCE);

    drop(server.join());
    assert!(answer.is_err(), "a body past the ceiling is not an answer");
    let err = answer.unwrap_err();
    assert_eq!(err.code(), &AxCode::WireMismatch);
    assert!(
        err.subject().contains(&crate::MESSAGE_CEILING.to_string()),
        "{}",
        err.subject()
    );
    assert_eq!(
        err.retry(),
        kernel::Retry::Unknown,
        "the server took the call"
    );
}
