// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(unix)]

use serde_json::Value;

use crate::support::serve;

fn assert_model_observation(line: &str) {
    let value: Value = serde_json::from_str(line).unwrap();
    assert_eq!(value["type"], "mei.obs");
    assert_eq!(value["kind"], "model");
    assert_eq!(value["model"], "test/model");
    assert_eq!(value["effort"], "high");
    assert_eq!(value["effort_source"], "requested");
}

#[test]
fn cli_resume_imports_only_complete_message_history() {
    use std::os::unix::ffi::OsStrExt as _;

    let dir = tempfile::tempdir().unwrap();
    let session = dir
        .path()
        .join(std::ffi::OsStr::from_bytes(b"session-\xff.jsonl"));
    std::fs::write(
        &session,
        concat!(
            "{\"role\":\"user\",\"content\":\"first\"}\n",
            "{\"role\":\"assistant\",\"content\":\"answer\",\"stop_reason\":\"end_turn\"}\n"
        ),
    )
    .unwrap();
    let (base, gateway) = serve(vec![
        serde_json::json!({"stop_reason": "end_turn", "content": "continued"}),
    ]);
    let output = crate::support::command(&base, "second")
        .arg("--resume")
        .arg(&session)
        .env_remove("HARNESS")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"continued");
    let requests = gateway.join().unwrap();
    assert_eq!(
        requests[0]["messages"],
        serde_json::json!([
            {"role": "user", "content": "first"},
            {"role": "assistant", "content": "answer"},
            {"role": "user", "content": "second"}
        ])
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    let mut lines = stderr.lines();
    assert_model_observation(lines.next().unwrap());
    let affinity: Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(affinity["kind"], "session");
    let id = affinity["id"]
        .as_str()
        .unwrap()
        .strip_prefix("mei-")
        .unwrap();
    assert_eq!(id.len(), 32);
    assert!(id.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let trace: Vec<Value> = lines
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        trace,
        vec![
            serde_json::json!({"type": "mei.obs", "kind": "system_prompt", "system": requests[0]["system"]}),
            serde_json::json!({"role": "user", "content": "second"}),
            serde_json::json!({"role": "assistant", "content": "continued", "stop_reason": "end_turn"})
        ]
    );
}

#[test]
fn cli_resume_rejects_an_incomplete_log_before_starting_python() {
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("incomplete.jsonl");
    std::fs::write(&session, "{\"role\":\"user\",\"content\":\"first\"}\n").unwrap();
    let marker = dir.path().join("python-started");
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let python = bin.join("python3");
    std::fs::write(
        &python,
        format!("#!/bin/sh\nprintf started > \"{}\"\n", marker.display()),
    )
    .unwrap();
    let mut permissions = std::fs::metadata(&python).unwrap().permissions();
    use std::os::unix::fs::PermissionsExt as _;
    permissions.set_mode(0o755);
    std::fs::set_permissions(&python, permissions).unwrap();
    let doctor = tempfile::tempdir().unwrap();
    let runtime = mei::doctor::Environment::new(
        mei::doctor::Program::new("3.12.13", python.clone()),
        mei::doctor::Program::new("0.12.3", python),
    );
    mei::doctor::write_cache(doctor.path(), &runtime).unwrap();
    let output = crate::support::command("http://127.0.0.1:1", "second")
        .arg("--resume")
        .arg(&session)
        .current_dir(dir.path())
        .env("MEI_DOCTOR_DIR", doctor.path())
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("E_MEI_SESSION"), "{error}");
    assert!(!marker.exists(), "an invalid log reached Python");
}
