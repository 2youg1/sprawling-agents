// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::tools::{EditDesk, EditTool, PathLocks};

fn run(root: &Path) -> (ReadTool, EditTool, ReadShown) {
    let seen = ReadStamps::default();
    let shown = ReadShown::default();
    let (reader, _catalog) = tool(root);
    let reader = reader
        .recalling(shown.clone())
        .clocking(Arc::new(|| Ok(TimeMs::new(u64::MAX))));
    let work = kernel::Address::parse("work").unwrap();
    let editor = EditTool::new(
        root,
        work.clone(),
        kernel::WriteDomain::new(vec![work]).unwrap(),
        EditDesk {
            policy: crate::PolicyCell::new(kernel::RunPolicy::of(kernel::Mode::Work)).reader(),
            seen: seen.clone(),
            locks: PathLocks::default(),
        },
    )
    .unwrap();
    (reader.noting(seen), editor, shown)
}

fn edit(path: &str, old: &str, new: &str) -> ToolCall {
    let mut args = Map::new();
    for (key, value) in [
        ("file_path", path),
        ("old_string", old),
        ("new_string", new),
    ] {
        args.insert(key.to_owned(), Value::String(value.to_owned()));
    }
    ToolCall {
        id: "call-2".to_owned(),
        name: ToolName::parse("edit").unwrap(),
        args: Payload::new(args).unwrap(),
    }
}

#[test]
fn a_whole_read_admits_the_runs_edit_and_answers_no_version() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("work")).unwrap();
    std::fs::write(dir.path().join("work").join("a.txt"), "one\n").unwrap();
    let (reader, editor, _) = run(dir.path());

    let refused = editor
        .invoke(&edit("work/a.txt", "one", "two"))
        .unwrap_err();
    let answer = reader.invoke(&call("work/a.txt")).unwrap();
    let landed = editor.invoke(&edit("work/a.txt", "one", "two"));

    assert_eq!(
        (
            *refused.code(),
            answer.result.as_map().contains_key("version"),
            landed.is_ok(),
            std::fs::read_to_string(dir.path().join("work").join("a.txt")).unwrap(),
        ),
        (AxCode::InvalidArgs, false, true, "two\n".to_owned())
    );
}
