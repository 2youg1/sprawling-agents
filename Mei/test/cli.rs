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

mod agent_loop;
mod support;

use std::process::Command;

use serde_json::Value;

#[cfg(unix)]
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "TTY fixture process for crates.io face hint"
)]
fn tty_mei_without_prompt_points_at_the_calyx_install() {
    let mei = env!("CARGO_BIN_EXE_mei");
    let mut command = Command::new("script");
    #[cfg(target_os = "linux")]
    {
        command.args(["-q", "-e", "-c", mei, "/dev/null"]);
    }
    #[cfg(not(target_os = "linux"))]
    {
        command.args(["-q", "/dev/null", mei]);
    }
    let output = command
        .output()
        .expect("script provides a PTY for the headless mei TTY path");
    let error = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{error}{}", String::from_utf8_lossy(&output.stdout));
    assert!(
        combined.contains("E_MEI_USAGE"),
        "status={} stderr={error} stdout={}",
        output.status,
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        combined.contains("@sprawling/mei") || combined.contains("calyx"),
        "{combined}"
    );
}

#[test]
#[expect(clippy::disallowed_methods, reason = "test fixture process")]
fn invalid_gateway_configuration_precedes_doctor_side_effects() {
    let directory = tempfile::tempdir().unwrap();
    let blocked = directory.path().join("not-a-directory");
    std::fs::write(&blocked, "block").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mei"))
        .args(["-p", "hello"])
        .current_dir(directory.path())
        .env("HARNESS_MODEL", "test/model")
        .env("ANTHROPIC_BASE_URL", "https://gateway.invalid")
        .env("ANTHROPIC_API_KEY", "magpie")
        .env("MEI_DOCTOR_DIR", &blocked)
        .env_remove("HARNESS_EXTRA")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("E_MEI_CONFIG"), "{error}");
    assert!(!error.contains("E_MEI_DOCTOR"), "{error}");
}

#[test]
fn explicit_compression_probes_the_shared_gateway_after_discovery() {
    use std::io::{BufRead as _, BufReader, Read as _, Write as _};

    let prompt = "Please review the changed API shape and verify the route.\n".repeat(120);
    for (policy, hello, expected_probe, expected_compression) in [
        ("1", r#"{"name":"magpie","version":"0.1.5729"}"#, true, true),
        (
            "1",
            r#"{"name":"magpie","version":"0.1.1107"}"#,
            true,
            false,
        ),
        ("1", r#"{"name":"other","version":"0.1.5729"}"#, true, false),
        ("1", "", true, false),
        ("auto", "", false, false),
        ("0", "", false, false),
    ] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let gateway = std::thread::spawn(move || {
            let mut probed = false;
            let mut compressed = false;
            loop {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream);
                let mut headers = String::new();
                loop {
                    let mut line = String::new();
                    assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                    if line == "\r\n" {
                        break;
                    }
                    headers.push_str(&line);
                }
                assert!(headers.contains("x-api-key: fixture-gateway-key\r\n"));
                let mut status = "200 OK";
                let response = if headers.starts_with("GET /v1/models ") {
                    r#"{"data":[{"id":"group/review"}]}"#
                } else if headers.starts_with("GET /api/hello ") {
                    assert!(!probed);
                    probed = true;
                    if hello.is_empty() {
                        status = "403 Forbidden";
                    }
                    hello
                } else if headers.starts_with("POST /v1/messages ") {
                    compressed = headers.contains("Content-Encoding: zstd\r\n");
                    let length = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("Content-Length: "))
                        .unwrap()
                        .parse::<usize>()
                        .unwrap();
                    let mut bytes = vec![0; length];
                    reader.read_exact(&mut bytes).unwrap();
                    let decoded = if compressed {
                        zstd::stream::decode_all(bytes.as_slice()).unwrap()
                    } else {
                        bytes
                    };
                    let request: Value = serde_json::from_slice(&decoded).unwrap();
                    assert_eq!(request["model"], "group/review");
                    assert!(
                        request["messages"]
                            .to_string()
                            .contains("changed API shape")
                    );
                    r#"{"stop_reason":"end_turn","content":"done"}"#
                } else {
                    assert!(headers.starts_with("GET /v1/magpie/route?session=mei-"));
                    r#"{"route":{"model":"provider/model","effort":"high"}}"#
                };
                let mut stream = reader.into_inner();
                write!(
                    stream,
                    "HTTP/1.0 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
                    response.len()
                )
                .unwrap();
                if headers.starts_with("GET /v1/magpie/route?session=mei-") {
                    return (probed, compressed);
                }
            }
        });
        let output = support::command(&base, &prompt)
            .env_remove("HARNESS_MODEL")
            .env("MEI_GATEWAY_COMPRESSION", policy)
            .env("ANTHROPIC_API_KEY", "fixture-gateway-key")
            .output()
            .unwrap();
        assert_eq!(output.stdout, b"done");
        let trace = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{trace}");
        assert!(trace.contains("provider/model"), "{trace}");
        assert!(!trace.contains("fixture-gateway-key"), "{trace}");
        assert_eq!(
            gateway.join().unwrap(),
            (expected_probe, expected_compression),
            "policy {policy}, identity {hello}"
        );
    }
}
