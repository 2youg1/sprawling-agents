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

use serde_json::Value;
use support::serve;

fn call(code: &str) -> Value {
    serde_json::json!({"stop_reason": "tool_use", "content": [
        {"type": "tool_use", "name": "python", "id": "call", "input": {"code": code}}
    ]})
}

#[cfg(unix)]
#[test]
fn a_non_unicode_capture_root_round_trips_through_python() {
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};

    use support::{serve_with, tool_result_text};

    let directory = tempfile::tempdir().unwrap();
    let mut bytes = directory.path().as_os_str().as_bytes().to_vec();
    bytes.extend_from_slice(b"/capture-\xff");
    let root = std::path::PathBuf::from(std::ffi::OsString::from_vec(bytes));
    let (base, gateway) = serve_with(4, move |request, index| match index {
        0 => call("print('small')"),
        1 => call("print('x' * 20000)"),
        2 => {
            let notice = tool_result_text(&request["messages"][4]["content"][0]["content"]);
            let expression = notice.lines().last().unwrap();
            call(&format!("print(len(open({expression}, 'rb').read()))"))
        }
        3 => {
            let observed = tool_result_text(&request["messages"][6]["content"][0]["content"]);
            serde_json::json!({"stop_reason": "end_turn", "content": if observed == "20001\n" { "readable" } else { "missing" }})
        }
        _ => panic!("unexpected request"),
    });
    let output = support::command(&base, "non-unicode capture")
        .env("MEI_CAPTURE_DIR", &root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"readable");
    gateway.join().unwrap();
    assert!(root.exists());
}

#[test]
fn a_text_turn_finishes_without_starting_the_cached_interpreter() {
    let directory = tempfile::tempdir().unwrap();
    let executable = directory.path().join("unavailable.exe");
    std::fs::write(&executable, []).unwrap();
    let program = mei::doctor::Program::new("3.12.13", executable);
    mei::doctor::write_cache(
        directory.path(),
        &mei::doctor::Environment::new(program.clone(), program),
    )
    .unwrap();
    for (response, needs_python) in [
        (
            serde_json::json!({"stop_reason": "end_turn", "content": "done"}),
            false,
        ),
        (call("print(42)"), true),
    ] {
        let (base, gateway) = serve(vec![response]);
        let output = support::command(&base, "continue")
            .env("MEI_DOCTOR_DIR", directory.path())
            .output()
            .unwrap();
        assert_eq!(output.status.success(), !needs_python);
        if needs_python {
            assert!(String::from_utf8_lossy(&output.stderr).contains("E_MEI_PYTHON"));
        } else {
            assert_eq!(output.stdout, b"done");
        }
        assert_eq!(gateway.join().unwrap().len(), 1);
    }
}
