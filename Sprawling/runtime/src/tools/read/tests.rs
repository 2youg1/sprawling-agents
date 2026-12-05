// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::interval::{Interval, LINE_CAP};
use super::*;

mod doors;
mod instruments;
mod locators;
mod looks;
mod pictures;
mod same_bytes;
mod unchanged;

fn tool(root: &Path) -> (ReadTool, Arc<Mutex<Catalog>>) {
    let catalog = Arc::new(Mutex::new(Catalog::new()));
    let everywhere: ReadBound = Arc::new(|_: &kernel::Address| kernel::ReadVerdict::Open);
    let tool = ReadTool::new(
        root,
        Arc::clone(&catalog),
        everywhere,
        &kernel::layout::CityLayout::new(root).cas(),
    )
    .unwrap()
    .storing_pictures(storage::BlockOrigin {
        run: kernel::RunId::from_bytes([7; 16]),
        building: kernel::Address::parse("lab").unwrap(),
    });
    (tool, catalog)
}

fn call(path: &str) -> ToolCall {
    let mut args = Map::new();
    args.insert("file_path".to_owned(), Value::String(path.to_owned()));
    ToolCall {
        id: "call-1".to_owned(),
        name: ToolName::parse("read").unwrap(),
        args: Payload::new(args).unwrap(),
    }
}

fn interval(path: &str, index: u64, limit: Option<u64>) -> ToolCall {
    let mut args = Map::new();
    args.insert("file_path".to_owned(), Value::String(path.to_owned()));
    args.insert(
        "offset".to_owned(),
        Value::Number(index.checked_add(1).unwrap().into()),
    );
    if let Some(limit) = limit {
        args.insert("limit".to_owned(), Value::Number(limit.into()));
    }
    ToolCall {
        id: "call-1".to_owned(),
        name: ToolName::parse("read").unwrap(),
        args: Payload::new(args).unwrap(),
    }
}

#[test]
fn a_wide_file_is_cut_on_a_line_end_and_continues_without_a_gap() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("lab")).unwrap();

    let wide: String = (0..400)
        .map(|n| format!("{n:04}{}\n", "x".repeat(1_019)))
        .collect();
    std::fs::write(dir.path().join("lab").join("Wide.md"), &wide).unwrap();
    let (tool, _catalog) = tool(dir.path());

    let first = tool.invoke(&call("lab/Wide.md")).unwrap();
    let map = first.result.as_map();
    let text = map["text"].as_str().unwrap();
    let cap = kernel::consts_policy::INTERVAL_CAP_BYTES;
    assert!(text.len() <= cap, "{} bytes came back", text.len());
    assert!(
        text.lines().count() < 400,
        "the byte budget has to bind before the line cap does"
    );
    assert!(text.ends_with('\n'), "the cut lands on a line end");

    let delivered = text.lines().count();
    assert_eq!(map["next_offset"], serde_json::json!(delivered));
    let rest = tool
        .invoke(&interval(
            "lab/Wide.md",
            u64::try_from(delivered).unwrap(),
            None,
        ))
        .unwrap();
    let next = rest.result.as_map()["text"].as_str().unwrap();
    assert!(
        next.starts_with(&format!("{delivered:04}")),
        "continuation starts at the first line the cut withheld"
    );
}
