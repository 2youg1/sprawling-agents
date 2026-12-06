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
#[cfg(unix)]
mod toolchain;

use std::process::Command;

use serde_json::{Value, json};

#[test]
fn powershell_call_rejects_the_whole_wave_and_python_can_continue() {
    let rejected = json!([
        {"type": "tool_use", "name": "python", "id": "skipped", "input": {"code": "counter += 100"}},
        {"type": "tool_use", "name": "powershell", "id": "wrong-tool", "input": {"code": "Write-Output 'hello'"}}
    ]);
    let (base, gateway) = support::serve(vec![
        json!({"stop_reason": "tool_use", "content": [
            {"type": "tool_use", "name": "python", "id": "first", "input": {"code": "counter = 40"}}
        ]}),
        json!({"stop_reason": "tool_use", "content": rejected.clone()}),
        json!({"stop_reason": "tool_use", "content": [
            {"type": "tool_use", "name": "python", "id": "retry", "input": {"code": "print(counter + 2)"}}
        ]}),
        json!({"stop_reason": "end_turn", "content": "done"}),
    ]);
    let workspace = tempfile::tempdir().unwrap();
    let output = support::command(&base, "Use the local tool and report the result.")
        .current_dir(workspace.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"done");
    let requests = gateway.join().unwrap();
    for request in &requests {
        let tools = request["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "python");
    }
    let messages = requests[2]["messages"].as_array().unwrap();
    let [.., attempted, feedback] = messages.as_slice() else {
        panic!("expected the rejected call followed by feedback");
    };
    assert_eq!(
        attempted,
        &json!({"role": "assistant", "content": rejected})
    );
    assert_eq!(feedback["role"], "user");
    let results = feedback["content"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    for (result, id) in results.iter().zip(["skipped", "wrong-tool"]) {
        assert_eq!(result["type"], "tool_result");
        assert_eq!(result["tool_use_id"], id);
        assert_eq!(result["is_error"], true);
        assert_eq!(
            result["content"],
            "Mei provides only the python tool. Call python with a string code field. No calls in this batch were executed."
        );
    }
    let after_retry = requests[3]["messages"].as_array().unwrap().last().unwrap();
    assert_eq!(after_retry["content"][0]["tool_use_id"], "retry");
    assert_eq!(
        support::tool_result_text(&after_retry["content"][0]["content"]),
        "42\n"
    );
    let trace = String::from_utf8(output.stderr).unwrap();
    let started: Vec<_> = trace
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|event| event["kind"] == "tool_start")
        .map(|event| event["id"].clone())
        .collect();
    assert_eq!(started, [json!("first"), json!("retry")]);
}

#[test]
fn resumed_requests_preserve_the_cache_prefix_and_gateway_affinity() {
    for model in ["anthropic/claude-sonnet", "openai/gpt-5.6"] {
        let reply = "ok";
        let raw_usage = r#"{"input_tokens":12,"cache_read_input_tokens":4096,"cache_creation_input_tokens":76,
                "cache_creation":{"ephemeral_5m_input_tokens":76},
                "vendor_detail":{"counter":123456789012345678901234567890,"wide":1e1000}}"#;
        let (base, gateway) = support::serve_with_session(3, move |_, _| {
            serde_json::value::RawValue::from_string(format!(
                r#"{{"stop_reason":"end_turn","content":"{reply}","model":"{model}","usage":{raw_usage}}}"#,
            )).unwrap()
        });
        let run = |resume: Option<&std::path::Path>| {
            let mut command = support::command(
                &base,
                "Inspect the same workspace and return a concise report.",
            );
            command.env("HARNESS_MODEL", model);
            if let Some(log) = resume {
                command.arg("--resume").arg(log);
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stderr).unwrap()
        };

        let first = run(None);
        let log = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(log.path(), &first).unwrap();
        let resumed = run(Some(log.path()));
        let fresh = run(None);
        let requests = gateway.join().unwrap();
        let [opening, continued, fresh_request] = requests.as_slice() else {
            panic!("three messages requests expected");
        };
        assert!(opening.session.is_some());
        assert_eq!(opening.session, continued.session);
        assert_ne!(opening.session, fresh_request.session);
        let (opening, continued) = (&opening.body, &continued.body);
        assert_eq!(opening["tools"], continued["tools"]);
        assert_eq!(opening["system"], continued["system"]);
        assert_eq!(opening["messages"][0], continued["messages"][0]);
        assert_eq!(
            continued["messages"][1],
            serde_json::json!({"role": "assistant", "content": reply})
        );
        for fields in [opening, continued] {
            for policy in [
                "cache_control",
                "prompt_cache_retention",
                "prompt_cache_key",
            ] {
                assert!(fields.get(policy).is_none());
            }
        }
        assert!(!resumed.contains("\"kind\":\"session\""));
        for trace in [first, resumed, fresh] {
            assert!(trace.contains("123456789012345678901234567890"));
            let event = trace
                .lines()
                .map(|line| {
                    serde_json::from_str::<
                        std::collections::BTreeMap<String, Box<serde_json::value::RawValue>>,
                    >(line)
                    .unwrap()
                })
                .find(|record| {
                    record
                        .get("kind")
                        .is_some_and(|kind| kind.get() == "\"usage\"")
                })
                .unwrap();
            assert_eq!(event["usage"].get(), raw_usage.replace('\n', ""));
            assert_eq!(event["model"].get(), format!("\"{model}\""));
        }
    }
}

#[cfg(unix)]
#[test]
fn toolchain_follows_the_edited_template_at_each_start() {
    use std::os::unix::fs::PermissionsExt as _;

    let directory = tempfile::tempdir().unwrap();
    let template = directory.path().join("MEI.md");
    let bin = directory.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let write_tool = |name: &str, output: &str| {
        let path = bin.join(name);
        std::fs::write(
            &path,
            format!("#!/bin/sh\n[ \"$1\" = --version ] && printf '%s\\n' '{output}'\n"),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    write_tool("bun", "1.3.14");
    write_tool("cargo", "cargo 1.100.0 (0ef1bc386 2026-11-09)");
    write_tool("pnpm", "11.0.0");
    write_tool("lake", "Lake version 5.0.0-src+3ab (Lean version 4.34.1)");
    let original_path = std::env::var_os("PATH").unwrap();
    let non_directory = directory.path().join("not-a-directory");
    std::fs::write(&non_directory, "").unwrap();
    let path = std::env::join_paths(
        [non_directory.clone(), bin.clone(), non_directory]
            .into_iter()
            .chain(std::env::split_paths(&original_path)),
    )
    .unwrap();
    let prompt = |tools| {
        format!(
            "<agent-harness>Keep this text.</agent-harness>\n\n<toolchain>\n{tools}</toolchain>\n"
        )
    };
    let run = |resume: Option<&std::path::Path>| {
        let (base, gateway) = support::serve(vec![serde_json::json!({
            "stop_reason": "end_turn",
            "content": [{"type": "text", "text": "ready"}]
        })]);
        let mut command = support::command(&base, "Inspect this workspace.");
        if let Some(log) = resume {
            command.arg("--resume").arg(log);
        }
        command
            .current_dir(directory.path())
            .env("MEI_SYSTEM_PROMPT", "MEI.md")
            .env("PATH", &path);
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let requests = gateway.join().unwrap();
        let description = requests[0]["tools"][0]["description"].as_str().unwrap();
        assert!(description.starts_with("<python version=\""));
        assert!(!description.contains("uv_version"));
        (requests[0]["system"].clone(), output.stderr)
    };

    let source = prompt("Bun {{version:bun}}\nCargo {{version:cargo}}\n");
    std::fs::write(&template, &source).unwrap();
    let (frozen, trace) = run(None);
    assert_eq!(frozen, prompt("Bun 1.3.14\nCargo 1.100.0\n"));
    assert_eq!(std::fs::read_to_string(&template).unwrap(), source);
    let log = directory.path().join("session.jsonl");
    std::fs::write(&log, trace).unwrap();

    write_tool("bun", "1.4.0-canary.2");
    let (updated, _) = run(None);
    assert_eq!(updated, prompt("Bun 1.4.0-canary.2\nCargo 1.100.0\n"));

    let source =
        prompt("pnpm {{version:pnpm}}\nLake {{version:lake}}\nUse the project lockfile.\n");
    std::fs::write(&template, &source).unwrap();
    let (updated, _) = run(None);
    assert_eq!(
        updated,
        prompt("pnpm 11.0.0\nLake 5.0.0-src+3ab\nUse the project lockfile.\n")
    );
    let (resumed, trace) = run(Some(&log));
    assert_eq!(resumed, frozen);
    assert!(!String::from_utf8_lossy(&trace).contains("system_prompt"));
    assert_eq!(std::fs::read_to_string(&template).unwrap(), source);
}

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
