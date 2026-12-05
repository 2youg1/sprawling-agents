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

mod support;

#[cfg(unix)]
use std::process::Command;

use serde_json::Value;
use support::serve;

fn answer() -> Value {
    serde_json::json!({"stop_reason": "end_turn", "content": "done"})
}

fn run_at(directory: &std::path::Path, base: &str, prompt: &str, log: &std::path::Path) {
    let output = support::command(base, prompt)
        .current_dir(directory)
        .stderr(std::fs::File::create(log).unwrap())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}: {}",
        output.status,
        std::fs::read_to_string(log).unwrap()
    );
}

fn append(target: &std::path::Path, segment: &std::path::Path) {
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(target)
        .unwrap();
    file.write_all(&std::fs::read(segment).unwrap()).unwrap();
}

fn guide_occurrences(request: &Value, marker: &str) -> usize {
    request.to_string().matches(marker).count()
}

#[test]
fn a_failed_first_run_is_not_logged_or_duplicated_on_retry() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("AGENTS.md"), "retry-rule").unwrap();
    let failed_segment = directory.path().join("failed.jsonl");
    let formal_log = directory.path().join("formal.jsonl");
    let (base, first) = serve(vec![
        serde_json::json!({"stop_reason": "max_tokens", "content": []}),
    ]);
    let output = support::command(&base, "first")
        .current_dir(directory.path())
        .stderr(std::fs::File::create(&failed_segment).unwrap())
        .output()
        .unwrap();
    assert!(!output.status.success());
    first.join().unwrap();
    assert!(!formal_log.exists(), "a failed run reached the formal log");

    let successful = directory.path().join("successful.jsonl");
    let (base, second) = serve(vec![answer()]);
    run_at(directory.path(), &base, "retry", &successful);
    let request = second.join().unwrap().remove(0);
    assert_eq!(guide_occurrences(&request, "retry-rule"), 1);
    assert_eq!(request["messages"].as_array().unwrap().len(), 1);
    append(&formal_log, &successful);
    assert_eq!(
        std::fs::read_to_string(formal_log)
            .unwrap()
            .matches("retry-rule")
            .count(),
        1
    );
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_guide_is_refused_before_calling_the_model() {
    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(outside.path(), "outside-secret").unwrap();
    std::os::unix::fs::symlink(outside.path(), directory.path().join("AGENTS.md")).unwrap();
    let output = support::command("http://127.0.0.1:1", "task")
        .current_dir(directory.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    let shown = String::from_utf8_lossy(&output.stderr);
    assert!(shown.contains("E_MEI_WORKSPACE"), "{shown}");
    assert!(!shown.contains("outside-secret"), "{shown}");
}

#[cfg(unix)]
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test FIFO fixture and child timeout"
)]
fn a_fifo_guide_is_rejected_without_blocking() {
    let directory = tempfile::tempdir().unwrap();
    let guide = directory.path().join("AGENTS.md");
    let made = Command::new("mkfifo").arg(&guide).status().unwrap();
    assert!(made.success());
    let mut child = support::command("http://127.0.0.1:1", "task")
        .current_dir(directory.path())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    let output = loop {
        if child.try_wait().unwrap().is_some() {
            break child.wait_with_output().unwrap();
        }
        if started.elapsed() > std::time::Duration::from_secs(5) {
            child.kill().unwrap();
            let _: std::process::Output = child.wait_with_output().unwrap();
            panic!("Mei blocked while opening a FIFO guide");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("E_MEI_WORKSPACE"));
}
