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

use super::super::*;
use crate::worker::fixture::*;

fn print_command(name: &str) -> String {
    if cfg!(windows) {
        format!("cmd /C type {name}")
    } else {
        format!("cat {name}")
    }
}

#[test]
fn a_command_output_over_the_floor_reaches_the_model_sieved_with_the_way_back() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    #[cfg(windows)]
    if std::env::var("SPRAWLING_DISPOSABLE_NATIVE").as_deref() == Ok("1") {
        std::fs::create_dir_all(dir.path().join("lab/.sprawling")).unwrap();
        std::fs::write(
            dir.path().join("lab/.sprawling/CONFIG.toml"),
            "[sandbox]
arm = \"native\"
",
        )
        .unwrap();
    }
    let room = dir.path().join("lab").join("room1");
    std::fs::create_dir_all(&room).unwrap();
    let mut noise = String::new();
    for n in 0..400 {
        noise.push_str(&format!("    Checking crate{n} v0.{n}.0\n"));
    }
    std::fs::write(room.join("build.log"), &noise).unwrap();
    let line = print_command("build.log");
    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "reading the build",
                "tu_1",
                "exec",
                serde_json::json!({ "command": line }),
            ),
            completion("read it", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "read the build log".to_owned(),
            goal: "say what it says".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::new(0), b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    let bodies = provider.bodies();
    drop(provider);

    #[cfg(windows)]
    if std::env::var("SPRAWLING_DISPOSABLE_NATIVE").as_deref() == Ok("1") {
        assert!(
            bodies
                .iter()
                .any(|body| body.contains("windows_job_object")),
            "the worker must advertise its explicit native boundary"
        );
        eprintln!("NATIVE_REGRESSION_ARM=windows_job_object");
    }

    let with_result = bodies
        .iter()
        .find(|body| body.contains("tu_1") && body.contains("\"tool\""))
        .expect("the second call carries the tool result");
    assert!(
        with_result.contains("[sieve:"),
        "the model read the command's output unsieved: {with_result}"
    );
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let result = verified
        .raw_lines()
        .iter()
        .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
        .find(|value| value["kind"] == "tool_result")
        .expect("the result is on the ledger");
    let content = result["data"]["result"]["content"].as_str().unwrap();
    assert!(
        content.len() < noise.len() / 4,
        "four hundred lines of one template were not folded: {content}"
    );
    let account = &result["data"]["result"]["sieve"][0];
    let original = account["original"].as_str().unwrap();
    assert!(
        original.starts_with("cas:b3-"),
        "not a cas locator: {original}"
    );
    let cas = storage::Cas::open(&dir.path().join(".sprawling").join("cas")).unwrap();
    let pinned = cas.get(&kernel::B3Hash::digest(noise.as_bytes())).unwrap();
    assert_eq!(
        String::from_utf8(pinned).unwrap(),
        noise,
        "the way back does not resolve to what the command printed"
    );
    let rest = kernel::Address::parse(account["rest_path"].as_str().unwrap()).unwrap();
    assert!(
        rest.is_within(&kernel::Address::parse("lab/room1").unwrap()),
        "the rest file is not in the room: {}",
        rest.as_str()
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join(rest.as_str())).unwrap(),
        noise,
        "the rest address does not read back what the command printed"
    );
}

#[test]
fn a_served_command_result_ends_with_the_second_its_call_answered() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let room = dir.path().join("lab").join("room1");
    std::fs::create_dir_all(&room).unwrap();
    std::fs::write(room.join("note.txt"), "hello\n").unwrap();
    let line = print_command("note.txt");
    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "reading the note",
                "tu_1",
                "exec",
                serde_json::json!({ "command": line }),
            ),
            completion("read it", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "read the note".to_owned(),
            goal: "say what it says".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::new(0), b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    drop(provider);

    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let lines: Vec<serde_json::Value> = verified
        .raw_lines()
        .iter()
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect();
    let of_kind = |kind: &str| {
        lines
            .iter()
            .find(|value| value["kind"] == kind)
            .unwrap_or_else(|| panic!("no {kind} on the ledger"))
    };
    let answer = of_kind("tool_result");
    let answered = kernel::TimeMs::new(answer["t"].as_u64().unwrap());
    let content = answer["data"]["result"]["content"].as_str().unwrap();
    assert_eq!(
        content.lines().last(),
        Some(format!("clock: {};", runtime::clock::iso(answered)).as_str()),
        "the command's result does not end with the second its call answered: {content}"
    );
}

#[test]
fn a_review_checkout_can_run_the_first_command_in_an_empty_room() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let lab = dir.path().join("lab");
    let room = lab.join("review");
    std::fs::create_dir_all(&room).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules("review = true\n"));
    std::fs::write(lab.join("notes.md"), "other work\n").unwrap();
    std::fs::write(
        lab.join(".sprawling/CONFIG.toml"),
        "[sandbox]\narm = \"copied_tree\"\n",
    )
    .unwrap();
    let command = if cfg!(windows) {
        "cmd /C exit 0"
    } else {
        "true"
    };
    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "checking",
                "tu_empty",
                "exec",
                serde_json::json!({ "command": command }),
            ),
            completion("checked", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/review").unwrap(),
            task: "check the project".to_owned(),
            goal: String::new(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"empty"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    let events = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let records = events
        .raw_lines()
        .iter()
        .map(|line| kernel::EventRecord::parse_line(line).unwrap())
        .collect::<Vec<_>>();
    assert!(
        records
            .iter()
            .any(|line| line.kind() == kernel::EventKind::WorktreeOpened)
    );
    let result = records
        .iter()
        .find(|line| line.kind() == kernel::EventKind::ToolResult)
        .expect("the command left a result")
        .data()
        .as_map();
    assert_eq!(
        result
            .get("result")
            .and_then(|result| result.get("exit_code"))
            .and_then(serde_json::Value::as_i64),
        Some(0),
        "{result:?}"
    );
    assert_eq!(
        std::fs::read_to_string(lab.join("notes.md")).unwrap(),
        "other work\n"
    );
    assert!(!room.join(".gitignore").exists());
}
