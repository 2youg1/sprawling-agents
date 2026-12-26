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

use super::*;

fn snapshot() -> StatusSnapshot {
    StatusSnapshot {
        who: "alice".to_owned(),
        addr: Address::parse("work").unwrap(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        ctx_limit: Tokens::new(8000),
        trust: "trusted".to_owned(),
        write_domain: "work".to_owned(),
        locks: vec!["work/a.txt".to_owned()],
        worktree: std::path::PathBuf::from("no-such-tree"),
        signals_pending: 2,
        provider_mode: ProviderMode::Normal,
        neighbours: 3,
    }
}

fn call() -> ToolCall {
    ToolCall {
        id: "s1".to_owned(),
        name: ToolName::parse("status").unwrap(),
        args: Payload::new(Map::new()).unwrap(),
    }
}

#[test]
fn a_call_for_another_tool_is_refused() {
    let tool = StatusTool::new(snapshot()).unwrap();
    let mut wrong = call();
    wrong.name = ToolName::parse("edit").unwrap();
    assert_eq!(
        *match tool.invoke(&wrong) {
            Err(err) => err,
            Ok(_) => panic!("identity is fail-closed"),
        }
        .code(),
        AxCode::InvalidArgs
    );
}

fn asking(value: Value) -> ToolCall {
    let mut args = Map::new();
    args.insert("measure_worktree".to_owned(), value);
    ToolCall {
        args: Payload::new(args).unwrap(),
        ..call()
    }
}

fn report(tool: &StatusTool, request: &ToolCall) -> String {
    tool.invoke(request).unwrap().result.as_map()["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_caller_can_skip_only_the_worktree_walk() {
    let tree = tempfile::tempdir().unwrap();
    std::fs::write(tree.path().join("a"), b"data").unwrap();
    let mut at = snapshot();
    at.worktree = tree.path().to_owned();
    let tool = StatusTool::new(at).unwrap();
    let full = report(&tool, &call());
    assert_eq!(full.lines().count(), 14);
    assert!(full.contains("(4 bytes)"));
    assert_eq!(full, report(&tool, &asking(true.into())));
    let quick = report(&tool, &asking(false.into()));
    assert_eq!(quick, full.replace("(4 bytes)", "(size not requested)"));
    std::fs::write(tree.path().join("b"), b"more").unwrap();
    assert_eq!(
        report(&tool, &call()),
        full.replace("(4 bytes)", "(8 bytes)")
    );
    let missing = StatusTool::new(snapshot()).unwrap();
    assert!(report(&missing, &call()).contains("size unreadable:"));
    assert!(report(&missing, &asking(false.into())).contains("size not requested"));
}

#[test]
fn multiline_values_stay_inside_their_status_fields() {
    let root = tempfile::tempdir().unwrap();
    let mut at = snapshot();
    at.worktree = root.path().join("work\nfiles");
    let scope = at.addr.clone();
    let backlog = Backlog::default();
    let command = "dir C:\\work\\new\r\necho first\rcatalog: second";
    let id = backlog.enrol_run(&scope, command.to_owned()).unwrap();
    let tool = StatusTool::new(at).unwrap().reporting(backlog.clone());
    for request in [call(), asking(false.into())] {
        let text = report(&tool, &request);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 14);
        assert!(lines[6].contains(r"work\nfiles ("));
        assert_eq!(
            lines[12],
            format!(r"backlog: {id} dir C:\work\new\r\necho first\rcatalog: second (run)")
        );
        assert_eq!(lines[13], "catalog: not frozen");
    }
    assert_eq!(backlog.standing(&scope).unwrap()[0].what, command);
}

#[test]
fn invalid_measurement_requests_are_refused_before_reading_children() {
    let tool = StatusTool::watching(snapshot(), Box::new(|| panic!("unexpected read"))).unwrap();
    for bad in [Value::Null, "false".into(), 0.into()] {
        let error = tool.invoke(&asking(bad)).unwrap_err();
        assert_eq!(error.code(), &AxCode::InvalidArgs);
    }
}

#[test]
#[ignore = "a local timing instrument for repeated status calls"]
#[allow(
    clippy::disallowed_methods,
    reason = "a timing instrument reads the wall clock"
)]
fn instrument_status_walks() {
    for directories in [0, 8, 64] {
        let tree = tempfile::tempdir().unwrap();
        for index in 0..directories {
            let dir = tree.path().join(index.to_string());
            std::fs::create_dir(&dir).unwrap();
            for file in 0..128 {
                std::fs::write(dir.join(file.to_string()), b"data").unwrap();
            }
        }
        let mut at = snapshot();
        at.worktree = tree.path().to_owned();
        let tool = StatusTool::new(at).unwrap();
        let default = call();
        let quick = asking(false.into());
        let mut times = [[0u128; 31]; 2];
        for round in 0..31 {
            for (slot, request) in times.iter_mut().zip([&default, &quick]) {
                let began = std::time::Instant::now();
                std::hint::black_box(tool.invoke(request).unwrap());
                if let Some(sample) = slot.get_mut(round) {
                    *sample = began.elapsed().as_micros();
                }
            }
        }
        for (label, mut readings) in ["default", "skip"].into_iter().zip(times) {
            readings.sort_unstable();
            println!(
                "status {label} files={} calls=31 p50_us={} p95_us={}",
                directories * 128,
                readings[15],
                readings[29]
            );
        }
    }
}
