// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::super::*;
use crate::worker::fixture::*;

use super::flight::{asked, history};

fn digest(text: &str) -> String {
    kernel::B3Hash::digest(text.as_bytes()).to_string()
}

fn books<'a>(
    lines: &'a [serde_json::Value],
    scope: &str,
    which: &str,
) -> Vec<&'a serde_json::Value> {
    lines
        .iter()
        .filter(|line| {
            line["kind"] == "rules_changed"
                && line["data"]["scope"] == scope
                && line["data"]["which"] == which
        })
        .collect()
}

#[test]
fn a_run_standing_up_books_the_rules_it_will_stand_under() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::create_dir_all(dir.path().join("lab").join("east")).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules("review = false\n"));
    let (base_url, _provider) = fake_openai(&["m-local"], vec![completion("done", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();

    let moved = ordinary_rules("review = true\n");
    std::fs::write(
        city::rules_path(dir.path(), &Address::parse("lab").unwrap()),
        &moved,
    )
    .unwrap();
    let (staged, _continuation) = worker
        .stage_dispatch(
            asked("lab/east"),
            "fire the kiln".to_owned(),
            "the kiln is fired".to_owned(),
        )
        .unwrap();
    drop(staged);

    let lines = history(&report.ledger_dir);
    let entries = books(&lines, "building:lab", "RULES.toml");
    assert_eq!(entries.len(), 1, "one hand, one entry: {entries:?}");
    assert_eq!(
        entries[0]["data"],
        serde_json::json!({
            "scope": "building:lab",
            "which": "RULES.toml",
            "after": digest(&moved),
            "bytes": moved.len(),
        }),
        "no `before`: nothing booked this document yet"
    );
}
