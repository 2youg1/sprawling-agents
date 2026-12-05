// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;

use super::*;
use crate::tools::ReadShown;

fn reader(root: &Path) -> (ReadTool, ReadShown) {
    let shown = ReadShown::default();
    let reader = tool(root)
        .0
        .recalling(shown.clone())
        .clocking(Arc::new(|| Ok(TimeMs::new(u64::MAX))));
    (reader, shown)
}

fn long_text() -> String {
    (0..400)
        .map(|line| format!("line {line}: a substantial passage\n"))
        .collect()
}

fn confirm(shown: &ReadShown, call: &str) {
    shown.admit(call);
    shown.confirm(&BTreeSet::new());
}

#[test]
fn a_failed_retry_with_the_same_call_id_discards_the_earlier_claim() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("work")).unwrap();
    let text = long_text();
    std::fs::write(dir.path().join("work/long.txt"), &text).unwrap();
    let (reader, shown) = reader(dir.path());
    reader.invoke(&call("work/long.txt")).unwrap();
    let mut retry = call("work/long.txt");
    retry.args = Payload::empty();
    assert!(reader.invoke(&retry).is_err());
    confirm(&shown, "call-1");
    let answer = reader.invoke(&call("work/long.txt")).unwrap();
    assert_eq!(
        answer.result.as_map().get("text").and_then(Value::as_str),
        Some(text.as_str())
    );
}
