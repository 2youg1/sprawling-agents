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

use std::io::{BufRead, BufReader};
use std::thread;

use super::*;

fn server(response: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream);
        let mut request = String::new();
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" {
                break;
            }
            if let Some(value) = line.strip_prefix("Content-Length: ") {
                length = value.trim().parse::<usize>().unwrap();
            }
            request.push_str(&line);
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        request.push_str(&String::from_utf8_lossy(&body));
        let mut stream = reader.into_inner();
        stream.write_all(response.as_bytes()).unwrap();
        stream.shutdown(std::net::Shutdown::Both).unwrap();
        request
    });
    (format!("http://{address}"), handle)
}

#[test]
fn malformed_boundaries_and_chunking_are_named() {
    let (base, handle) = server("not an HTTP response");
    let client = Client::new(&base, "magpie".to_owned()).unwrap();
    let mut pulse = Vec::new();
    let error = client
        .post(&serde_json::json!({}), &mut pulse)
        .unwrap_err()
        .to_string();
    assert!(error.contains("boundary") && error.contains("not an HTTP response"));
    handle.join().unwrap();
    let (base, handle) = server("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n");
    let client = Client::new(&base, "magpie".to_owned()).unwrap();
    let mut pulse = Vec::new();
    assert!(
        client
            .post(&serde_json::json!({}), &mut pulse)
            .unwrap_err()
            .to_string()
            .contains("Transfer-Encoding")
    );
    handle.join().unwrap();
}

#[cfg(windows)]
#[test]
fn a_pending_windows_read_keeps_the_response_on_the_same_socket() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    let response = b"HTTP/1.0 200 OK\r\n\r\n{}";
    let (send, receive) = std::sync::mpsc::channel();
    let writer = thread::spawn(move || {
        if receive.recv().is_err() {
            return;
        }
        thread::sleep(Duration::from_millis(40));
        peer.write_all(response).unwrap();
        peer.shutdown(std::net::Shutdown::Write).unwrap();
    });

    let mut pending = Some(send);
    let mut pulses = Vec::new();
    let found = read_response(
        &mut stream,
        &Timeouts {
            connect: Duration::from_secs(2),
            io: Duration::from_secs(2),
            pulse: Duration::from_secs(2),
        },
        ResponseTrace {
            pulse: &mut pulses,
            path: "loopback response",
        },
        move |socket, buffer| {
            if let Some(send) = pending.take() {
                send.send(()).unwrap();
                Err(std::io::Error::from_raw_os_error(WSA_IO_PENDING))
            } else {
                socket.read(buffer)
            }
        },
    );
    writer.join().unwrap();
    assert_eq!(found.unwrap(), (serde_json::json!({}), false));
    assert!(pulses.is_empty());
}
