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
fn a_post_writes_one_non_streaming_request_and_reads_json_to_eof() {
    let (base, handle) =
        server("HTTP/1.0 200 OK\r\nContent-Length: 25\r\n\r\n{\"stop_reason\":\"end_turn\"}");
    let client = Client::new(&base, "magpie".to_owned()).unwrap();
    let mut pulse = Vec::new();
    let answer = client
        .post(
            &serde_json::json!({"model": "测试", "messages": []}),
            &mut pulse,
        )
        .unwrap();
    assert_eq!(answer["stop_reason"], "end_turn");
    assert!(pulse.is_empty(), "{}", String::from_utf8_lossy(&pulse));
    let request = handle.join().unwrap();
    assert!(request.starts_with("POST /v1/messages HTTP/1.0\r\n"));
    assert!(request.contains("Content-Length: 32\r\n"));
    assert!(request.contains("x-api-key: magpie\r\n"));
    assert!(request.contains("anthropic-version: 2023-06-01\r\n"));
    assert!(!request.contains("Accept-Encoding"));
    let body = request.get(request.find('{').unwrap()..).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(body).unwrap(),
        serde_json::json!({"model": "测试", "messages": []})
    );
}

#[test]
fn a_non_200_returns_the_body_without_wrapping_it() {
    let (base, handle) = server("HTTP/1.0 429 Slow down\r\n\r\nrate limited");
    let client = Client::new(&base, "magpie".to_owned()).unwrap();
    let mut pulse = Vec::new();
    assert_eq!(
        client.post(&serde_json::json!({}), &mut pulse),
        Err(Error::Body("rate limited".to_owned()))
    );
    handle.join().unwrap();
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

#[test]
fn url_and_key_validation_is_fail_closed() {
    for base in [
        "https://localhost:3425",
        "http://localhost:3425/v1",
        "http://user@localhost",
        "http://localhost?q=1",
        "http://",
    ] {
        assert!(Client::new(base, "magpie".to_owned()).is_err(), "{base}");
    }
    assert!(Client::new("http://127.0.0.1:3425/", "magpie".to_owned()).is_ok());
    assert!(Client::new("http://127.0.0.1:3425", "bad\nkey".to_owned()).is_err());
}

#[test]
fn a_gateway_that_accepts_and_stalls_returns_instead_of_hanging() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let stalled = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut byte = [0_u8; 1];
        while let Ok(count) = stream.read(&mut byte) {
            if count == 0 {
                break;
            }
        }
    });
    let client = Client::with_timeouts(
        &format!("http://{address}"),
        "magpie".to_owned(),
        Timeouts {
            connect: Duration::from_secs(2),
            io: Duration::from_millis(200),
            pulse: Duration::from_millis(50),
        },
    )
    .unwrap();
    let mut pulse = Vec::new();
    let error = client
        .post(&serde_json::json!({}), &mut pulse)
        .unwrap_err()
        .to_string();
    assert!(error.contains("E_MEI_TRANSPORT"), "{error}");
    assert!(error.contains("read the Messages response"), "{error}");
    stalled.join().unwrap();
}

#[test]
fn a_slow_gateway_emits_pulse_observations() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let delayed = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut length = 0;
        {
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            loop {
                line.clear();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.strip_prefix("Content-Length: ") {
                    length = value.trim().parse::<usize>().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
        }
        thread::sleep(Duration::from_millis(150));
        stream
            .write_all(b"HTTP/1.0 200 OK\r\n\r\n{\"stop_reason\":\"end_turn\",\"content\":\"ok\"}")
            .unwrap();
    });
    let client = Client::with_timeouts(
        &format!("http://{address}"),
        "magpie".to_owned(),
        Timeouts {
            connect: Duration::from_secs(2),
            io: Duration::from_secs(2),
            pulse: Duration::from_millis(50),
        },
    )
    .unwrap();
    let mut pulse = Vec::new();
    let answer = client
        .post(
            &serde_json::json!({"model": "m", "messages": []}),
            &mut pulse,
        )
        .unwrap();
    assert_eq!(answer["stop_reason"], "end_turn");
    let lines: Vec<Value> = String::from_utf8(pulse)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(
        lines
            .iter()
            .any(|line| line == &json!({"type": "mei.obs", "kind": "pulse"})),
        "{lines:?}"
    );
    delayed.join().unwrap();
}

fn dribble(beat: Duration) -> (String, thread::JoinHandle<()>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let writer = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut length = 0;
        {
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            loop {
                line.clear();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.strip_prefix("Content-Length: ") {
                    length = value.trim().parse::<usize>().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
        }
        if stream.write_all(b"HTTP/1.0 200 OK\r\n\r\n").is_err() {
            return;
        }
        for _ in 0..200 {
            if stream.write_all(b"x").is_err() {
                return;
            }
            thread::sleep(beat);
        }
    });
    (format!("http://{address}"), writer)
}

#[test]
#[expect(clippy::disallowed_methods, reason = "test: elapsed is the evidence")]
fn a_dribbling_response_cannot_extend_the_io_budget() {
    let (base, writer) = dribble(Duration::from_millis(40));
    let client = Client::with_timeouts(
        &base,
        "magpie".to_owned(),
        Timeouts {
            connect: Duration::from_secs(2),
            io: Duration::from_millis(300),
            pulse: Duration::from_millis(50),
        },
    )
    .unwrap();
    let started = std::time::Instant::now();
    let error = client
        .post(&serde_json::json!({}), &mut Vec::new())
        .unwrap_err()
        .to_string();
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "the budget did not end the read: {:?}",
        started.elapsed()
    );
    assert!(error.contains("IO budget elapsed"), "{error}");
    writer.join().unwrap();
}

#[test]
#[expect(clippy::disallowed_methods, reason = "test: elapsed is the evidence")]
fn a_dribbling_route_probe_still_ends() {
    let (base, writer) = dribble(Duration::from_millis(40));
    let mut client = Client::with_timeouts(
        &base,
        "magpie".to_owned(),
        Timeouts {
            connect: Duration::from_secs(2),
            io: Duration::from_millis(300),
            pulse: Duration::from_millis(50),
        },
    )
    .unwrap();
    client.session = Some("mei-test".to_owned());
    let started = std::time::Instant::now();
    let error = client.route_observation().unwrap_err().to_string();
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "the probe outlived its budget: {:?}",
        started.elapsed()
    );
    assert!(error.contains("IO budget elapsed"), "{error}");
    writer.join().unwrap();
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

fn read_generation(reader: &mut BufReader<TcpStream>) -> Value {
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert_eq!(line, "POST /v1/messages HTTP/1.0\r\n");
    let mut length = None;
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        if line == "\r\n" {
            break;
        }
        assert!(!line.is_empty());
        if let Some(value) = line.strip_prefix("Content-Length: ") {
            length = Some(value.trim().parse::<usize>().unwrap());
        }
    }
    let mut bytes = vec![0; length.unwrap()];
    reader.read_exact(&mut bytes).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn a_self_delimited_gateway_serves_http_10_and_11_posts_on_one_socket() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let worker = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut reader = BufReader::new(stream);
        for (expected, status) in [
            (1, "HTTP/1.0 200 OK\r\nConnection: Keep-Alive"),
            (2, "HTTP/1.1 200 OK"),
            (3, "HTTP/1.1 200 OK"),
        ] {
            assert_eq!(read_generation(&mut reader), Value::from(expected));
            let answer = format!("{status}\r\nContent-Length: 1\r\n\r\n{expected}");
            reader.get_mut().write_all(answer.as_bytes()).unwrap();
        }
    });
    let client = Client::with_timeouts(
        &base,
        "test".into(),
        Timeouts {
            connect: Duration::from_secs(2),
            io: Duration::from_secs(2),
            pulse: Duration::from_secs(1),
        },
    )
    .unwrap();
    for value in [1, 2, 3] {
        let request = Value::from(value);
        assert_eq!(client.post(&request, &mut Vec::new()).unwrap(), request);
    }
    worker.join().unwrap();
}

#[test]
fn a_gateway_can_close_an_idle_connection_before_the_next_post() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (closed, wait) = std::sync::mpsc::channel();
    let worker = thread::spawn(move || {
        for n in [1, 2] {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream);
            assert_eq!(read_generation(&mut reader), Value::from(n));
            reader
                .get_mut()
                .write_all(
                    b"HTTP/1.0 200 OK\r\nConnection: keep-alive\r\nContent-Length: 2\r\n\r\n42",
                )
                .unwrap();
            reader.get_mut().shutdown(std::net::Shutdown::Both).unwrap();
            closed.send(()).unwrap();
        }
    });
    let client = Client::new(&base, "test".into()).unwrap();
    for n in [1, 2] {
        assert_eq!(
            client.post(&Value::from(n), &mut Vec::new()).unwrap(),
            Value::from(42)
        );
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
    }
    worker.join().unwrap();
}
