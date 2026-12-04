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
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--preview") {
        let missing = || io::Error::other("--preview requires two different PNG paths");
        return previews([
            &args.next().ok_or_else(missing)?,
            &args.next().ok_or_else(missing)?,
        ]);
    }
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

fn previews(paths: [&str; 2]) -> Result<(), Box<dyn Error>> {
    if std::env::var("MEI_CAPTURE_CREATED").as_deref() != Ok("1") {
        return Err(io::Error::other("set MEI_CAPTURE_CREATED=1 for interactive previews").into());
    }
    let mut inputs = Vec::new();
    for path in paths {
        let path = Path::new(path).canonicalize()?;
        let data = std::fs::read(&path)?;
        let expected = base64::engine::general_purpose::STANDARD.encode(data);
        inputs.push((
            format!("show_image({})", serde_json::to_string(&path)?),
            expected,
        ));
    }
    let [first, second] = inputs.as_slice() else {
        return Err(io::Error::other("two preview inputs required").into());
    };
    assert_ne!(first.1, second.1);
    for changing in [false, true] {
        let mut python = mei::python::Py::spawn()?;
        let mut times = Vec::new();
        for i in 0..=48 {
            let (code, expected) = if changing && i % 2 == 1 {
                second
            } else {
                first
            };
            let start = Instant::now();
            let result = python.run(code)?;
            let elapsed = start.elapsed().as_nanos();
            assert_eq!(
                result
                    .pointer("/0/source/media_type")
                    .and_then(Value::as_str),
                Some("image/png")
            );
            assert!(result.pointer("/0/source/data").and_then(Value::as_str) == Some(expected));
            if i > 0 {
                times.push(elapsed);
            }
        }
        python.close()?;
        println!(
            "{}",
            json!({"case":"preview", "changing":changing, "round_trips_ns":times})
        );
    }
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
