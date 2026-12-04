// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![expect(
    clippy::disallowed_methods,
    reason = "loopback benchmark samples monotonic wall time"
)]

use std::error::Error;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn Error>> {
    for size in [64, 65_536, 1_048_576] {
        for split in [false, true] {
            network(size, split, 48)?;
        }
    }
    let started = Instant::now();
    let mut python = mei::python::Py::spawn()?;
    let code = "print(6 * 7)";
    let check = |value: &Value| {
        assert!(matches!(value.as_str(), Some("42\n" | "42\r\n")));
    };
    check(&python.run(code)?);
    let cold = started.elapsed().as_nanos();
    let mut calls = Vec::new();
    for _ in 0..512 {
        let started = Instant::now();
        let result = python.run(code)?;
        calls.push(started.elapsed().as_nanos());
        check(&result);
    }
    python.close()?;
    println!(
        "{}",
        json!({"case": "python", "cold_ns": cold, "warm_ns": calls})
    );
    Ok(())
}

fn network(size: usize, split: bool, samples: usize) -> Result<(), Box<dyn Error>> {
    let value = json!({"text": "a".repeat(size)});
    let body = serde_json::to_vec(&value)?;
    let body_bytes = body.len();
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let base = format!("http://{}", listener.local_addr()?);
    let worker = thread::spawn(move || -> io::Result<()> {
        let (stream, _) = listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut reader = BufReader::new(stream);
        let head = format!(
            "HTTP/1.0 200 OK\r\nConnection: keep-alive\r\nContent-Length: {body_bytes}\r\n\r\n"
        );
        let joined = [head.as_bytes(), &body].concat();
        for _ in 0..=samples {
            read_request(&mut reader)?;
            if split {
                reader.get_mut().write_all(head.as_bytes())?;
                reader.get_mut().write_all(&body)?;
            } else {
                reader.get_mut().write_all(&joined)?;
            }
        }
        Ok(())
    });
    let client = mei::transport::Client::new(&base, "fixture".into())?;
    let request = json!({});
    let mut trace = io::sink();
    assert_eq!(client.post(&request, &mut trace)?, value);
    let mut calls = Vec::with_capacity(samples);
    let batch = Instant::now();
    for _ in 0..samples {
        let started = Instant::now();
        let reply = client.post(&request, &mut trace)?;
        calls.push(started.elapsed().as_nanos());
        assert_eq!(reply, value);
    }
    let total = batch.elapsed().as_nanos();
    worker
        .join()
        .map_err(|_| io::Error::other("gateway thread panicked"))??;
    println!(
        "{}",
        json!({"case": "network", "split": split, "body_bytes": body_bytes,
                          "batch_ns": total, "round_trips_ns": calls})
    );
    Ok(())
}

fn read_request(reader: &mut impl BufRead) -> io::Result<()> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    assert_eq!(line, "POST /v1/messages HTTP/1.0\r\n");
    let mut length = None;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line == "\r\n" {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length: ") {
            length = Some(value.trim().parse::<usize>().map_err(io::Error::other)?);
        }
    }
    assert_eq!(length, Some(2));
    let mut body = [0; 2];
    reader.read_exact(&mut body)?;
    assert_eq!(&body, b"{}");
    Ok(())
}
