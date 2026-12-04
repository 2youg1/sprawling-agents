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
use mei::error::{Code, Diagnostic};
use serde_json::{Value, json};

const PREVIEW_COMMAND: &str =
    "cargo bench --locked -p sprawling-mei --bench round_trip -- --preview first.png second.png";

fn main() {
    if let Err(error) = measure() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn measure() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--preview") {
        let paths: Vec<_> = args.filter(|arg| arg != "--bench").collect();
        let [first, second] = paths.as_slice() else {
            return Err(preview_error("--preview requires two PNG paths", &paths));
        };
        return previews([first, second]);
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

fn preview_error(reason: impl ToString, value: impl std::fmt::Debug) -> Box<dyn Error> {
    mei::Error::from(
        Diagnostic::new(
            Code::Usage,
            "select PNG inputs for the preview benchmark",
            reason.to_string(),
            format!("save two different readable PNGs as first.png and second.png, then run `{PREVIEW_COMMAND}`"),
        )
        .with_path("--preview")
        .with_value(format!("{value:?}")),
    )
    .into()
}

fn preview_input(path: &str) -> Result<(String, String), Box<dyn Error>> {
    let path = Path::new(path)
        .canonicalize()
        .map_err(|e| preview_error(e, path))?;
    let data = std::fs::read(&path).map_err(|e| preview_error(e, &path))?;
    let mut reader =
        image::ImageReader::with_format(io::Cursor::new(&data), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|e| preview_error(e, &path))?;
    Ok((
        format!("show_image({})", serde_json::to_string(&path)?),
        base64::engine::general_purpose::STANDARD.encode(data),
    ))
}

fn previews(paths: [&str; 2]) -> Result<(), Box<dyn Error>> {
    let enabled = std::env::var_os("MEI_CAPTURE_CREATED");
    if enabled.as_deref() != Some(std::ffi::OsStr::new("1")) {
        let repair = if cfg!(windows) {
            "run `$env:MEI_CAPTURE_CREATED = '1'` in PowerShell, then repeat the benchmark"
        } else {
            "run `export MEI_CAPTURE_CREATED=1` in the shell, then repeat the benchmark"
        };
        return Err(mei::Error::from(
            Diagnostic::new(
                Code::Config,
                "enable interactive previews for the benchmark",
                "MEI_CAPTURE_CREATED must be 1",
                repair,
            )
            .with_path("MEI_CAPTURE_CREATED")
            .with_value(format!("{enabled:?}")),
        )
        .into());
    }
    let first = preview_input(paths[0])?;
    let second = preview_input(paths[1])?;
    if first.1 == second.1 {
        return Err(preview_error(
            "the two PNG files have identical bytes",
            paths,
        ));
    }
    for changing in [false, true] {
        let mut python = mei::python::Py::spawn()?;
        let mut times = Vec::new();
        for i in 0..=48 {
            let (code, expected) = if changing && i % 2 == 1 {
                &second
            } else {
                &first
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
