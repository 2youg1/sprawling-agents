// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::Outbound as _;
use std::io::Write as _;

fn vault() -> gateway::SecretResolver {
    Box::new(|reference: &kernel::SecretRef| {
        Ok(kernel::Sealed::new(Box::new(format!(
            "held-{}",
            reference.name()
        ))))
    })
}

fn link(addr: std::net::SocketAddr) -> crate::McpLink {
    crate::McpLink::open(
        &kernel::McpTransport::Sse {
            url: format!("http://{addr}/sse"),
            headers: Vec::new(),
        },
        std::path::Path::new("."),
        &vault(),
    )
    .unwrap()
}

#[test]
fn a_stream_outlives_the_deadline_it_was_opened_within() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let answer = "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}";
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = vec![0u8; 65536];
        assert!(stream.read(&mut buf).unwrap() > 0);
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\nevent: endpoint\ndata: /messages\n\n",
            )
            .unwrap();
        stream.flush().unwrap();
        let (mut post, _) = listener.accept().unwrap();
        assert!(post.read(&mut buf).unwrap() > 0);
        post.write_all(b"HTTP/1.1 202 Accepted\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .unwrap();
        stream.write_all(b"data: ").unwrap();
        std::thread::sleep(Duration::from_millis(600));
        stream
            .write_all(format!("{answer}\n\n").as_bytes())
            .unwrap();
        stream.flush().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        assert_eq!(stream.read(&mut buf).unwrap(), 0);
    });
    let mut held = SseServer::open_within(
        &format!("http://{addr}/sse"),
        &[],
        &vault(),
        Duration::from_millis(200),
    )
    .unwrap();
    let answered = held.call(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}",
        TimeoutMs(5_000),
    );
    drop(held);
    server.join().unwrap();
    assert_eq!(answered.unwrap(), answer);
}

#[test]
fn an_announced_path_is_resolved_against_the_streams_own_address() {
    assert_eq!(
        resolved_against("https://example.test/sse", "/messages?sessionId=7").unwrap(),
        "https://example.test/messages?sessionId=7"
    );
}

#[test]
fn an_announced_url_is_taken_as_it_stands() {
    assert_eq!(
        resolved_against("https://example.test/sse", "https://other.test/messages").unwrap(),
        "https://other.test/messages"
    );
}

#[test]
fn a_server_wanting_an_account_refuses_with_the_credential_code() {
    assert_eq!(
        refused("https://example.test/sse", 401).code(),
        &AxCode::CredentialMissing
    );
    assert_eq!(
        refused("https://example.test/sse", 502).code(),
        &AxCode::ToolUnavailable
    );
}

#[test]
fn a_late_answer_cannot_be_taken_by_the_next_call_on_a_clone() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (done, hold) = std::sync::mpsc::channel::<()>();
    let (posted, posting) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = vec![0u8; 65536];
        assert!(stream.read(&mut buf).unwrap() > 0);
        stream
            .write_all(
                b"HTTP/1.1 200 OK
content-type: text/event-stream
connection: close

event: endpoint
data: /messages

",
            )
            .unwrap();
        stream.flush().unwrap();
        let (mut post, _) = listener.accept().unwrap();
        assert!(post.read(&mut buf).unwrap() > 0);
        post.write_all(
            b"HTTP/1.1 202 Accepted
content-length: 0
connection: close

",
        )
        .unwrap();
        posted.send(()).unwrap();
        hold.recv().unwrap();
        let late = b"data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"late\":true}}\n\n";
        let _closed_or_sent = stream.write_all(late);
        listener.set_nonblocking(true).unwrap();
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock,
        );
    });
    let mut held = link(addr);
    let mut other = held.clone();

    let in_flight = std::thread::spawn(move || {
        held.call(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\"}",
            TimeoutMs(200),
        )
    });
    posting.recv().unwrap();
    let next = other
        .call(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}",
            TimeoutMs(1_000),
        )
        .unwrap_err();

    let lost = in_flight.join().unwrap().unwrap_err();
    assert_eq!(
        (lost.code(), lost.retry()),
        (&AxCode::Timeout, kernel::Retry::Unknown)
    );
    assert!(other.has_ended());
    assert_eq!(
        (next.code(), next.retry()),
        (&AxCode::ToolUnavailable, kernel::Retry::No)
    );
    done.send(()).unwrap();
    server.join().unwrap();
}

#[test]
fn a_stream_ending_after_a_call_retires_the_shared_connection() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = vec![0u8; 65536];
        assert!(stream.read(&mut buf).unwrap() > 0);
        stream
            .write_all(
                b"HTTP/1.1 200 OK
content-type: text/event-stream
connection: close

event: endpoint
data: /messages

",
            )
            .unwrap();
        stream.flush().unwrap();
        let (mut post, _) = listener.accept().unwrap();
        assert!(post.read(&mut buf).unwrap() > 0);
        post.write_all(
            b"HTTP/1.1 202 Accepted
content-length: 0
connection: close

",
        )
        .unwrap();
        drop(post);
        drop(stream);
    });
    let mut held = link(addr);
    let other = held.clone();

    let lost = held
        .call(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\"}",
            crate::EXTERNAL_CALL_PATIENCE,
        )
        .unwrap_err();

    server.join().unwrap();
    assert_eq!(
        (lost.code(), lost.retry()),
        (&AxCode::ToolUnavailable, kernel::Retry::Unknown)
    );
    assert!(other.has_ended());
}

#[test]
fn an_event_past_the_ceiling_is_refused_and_the_effect_left_unknown() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = vec![0u8; 65536];
        assert!(stream.read(&mut buf).unwrap() > 0);
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\nevent: endpoint\ndata: /messages\n\n",
            )
            .unwrap();
        stream.flush().unwrap();
        let (mut post, _) = listener.accept().unwrap();
        assert!(post.read(&mut buf).unwrap() > 0);
        post.write_all(b"HTTP/1.1 202 Accepted\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .unwrap();
        let event = format!("data: {}\n\n", "x".repeat(crate::MESSAGE_CEILING + 1));
        let _unread = stream.write_all(event.as_bytes());
    });
    let mut held = SseServer::open(&format!("http://{addr}/sse"), &[], &vault()).unwrap();

    let answered = held.call(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\"}",
        crate::EXTERNAL_CALL_PATIENCE,
    );

    assert_eq!(
        answered
            .map(|answer| answer.len())
            .map_err(|err| (*err.code(), err.retry())),
        Err((AxCode::WireMismatch, kernel::Retry::Unknown))
    );
    server.join().unwrap();
}
