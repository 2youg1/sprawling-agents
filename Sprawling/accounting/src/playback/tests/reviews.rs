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

use kernel::{EventKind, RunId};
use serde_json::{Value, json};

use super::super::export;
use super::{Line, confidential, lines, parsed, person, run, seqs, write};

fn offers() -> Vec<Line> {
    vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (
            run(1),
            Some("lab/writer"),
            EventKind::PrOpened,
            json!({
                "node":"work","project":"lab","implementer":"lab/writer","branch":"topic","commit":"a"
            }),
        ),
        (
            run(2),
            Some("garden/writer"),
            EventKind::PrOpened,
            json!({
                "node":"work","project":"garden","implementer":"garden/writer","branch":"topic","commit":"b"
            }),
        ),
    ]
}

fn moments(script: Vec<Line>) -> Vec<Value> {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), &lines(script), b"");
    let bundle = parsed(export(dir.path(), &person()).unwrap().bytes());
    bundle["moments"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["family"] == "pr")
        .cloned()
        .collect()
}

fn merged() -> Value {
    json!({
        "node":"work","project":"lab","implementer":"lab/writer","branch":"topic",
        "reviewed_commit":"a","commit":"m","verified_by":"garden/checker"
    })
}

#[test]
fn decisions_follow_the_offer_in_the_right_project() {
    let mut script = offers();
    script.push((
        run(3),
        Some("garden/checker"),
        EventKind::PrMerged,
        merged(),
    ));
    script.push((
        run(4),
        Some("lab/checker"),
        EventKind::PrRejected,
        json!({
            "node":"work","project":"garden","implementer":"garden/writer","branch":"topic",
            "commit":"b","by":"lab/checker","why":"still broken"
        }),
    ));
    let seen = moments(script);
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0]["key"], "topic@1");
    assert_eq!(seen[0]["seqs"], json!(["1", "3"]));
    assert_eq!(seen[1]["key"], "topic@2");
    assert_eq!(seen[1]["seqs"], json!(["2", "4"]));
}

#[test]
fn a_stale_decision_cannot_consume_a_newer_offer_or_close_it_twice() {
    let mut script = offers();
    let mut renewal = script[1].clone();
    renewal.3["commit"] = json!("new");
    script.push(renewal);
    let old = merged();
    let mut valid = old.clone();
    valid["reviewed_commit"] = json!("new");
    for decision in [old, valid.clone(), valid] {
        script.push((
            run(3),
            Some("garden/checker"),
            EventKind::PrMerged,
            decision,
        ));
    }
    let seen = moments(script);
    assert_eq!(seen.len(), 5);
    assert_eq!(seen[2]["seqs"], json!(["3", "5"]));
    assert_eq!(seen[3]["opened"], "missing");
    assert_eq!(seen[4]["opened"], "missing");
}

#[test]
fn old_decisions_need_a_project_but_may_precede_reviewed_commits() {
    let mut script = offers();
    let mut legacy = merged();
    legacy.as_object_mut().unwrap().remove("reviewed_commit");
    let mut unknown = legacy.clone();
    unknown.as_object_mut().unwrap().remove("project");
    script.push((run(3), Some("garden/checker"), EventKind::PrMerged, unknown));
    script.push((run(4), Some("garden/checker"), EventKind::PrMerged, legacy));
    let seen = moments(script);
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0]["seqs"], json!(["1", "4"]));
    assert_eq!(seen[1]["closed"], "pending");
    assert_eq!(seen[2]["opened"], "missing");
    assert_eq!(seen[2]["seqs"], json!(["3"]));
}

#[test]
fn an_unrelated_private_offer_cannot_hide_a_public_decision() {
    let dir = tempfile::tempdir().unwrap();
    let mut script = offers();
    let mut decision = merged();
    decision["verified_by"] = json!("lab/checker");
    script.push((run(3), Some("lab/checker"), EventKind::PrMerged, decision));
    write(dir.path(), &lines(script), b"");
    confidential(dir.path(), "garden");
    let bundle = parsed(export(dir.path(), &person()).unwrap().bytes());
    assert_eq!(seqs(&bundle["events"]), ["0", "1", "3"]);
    let moment = bundle["moments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["family"] == "pr")
        .unwrap();
    assert_eq!(moment["seqs"], json!(["1", "3"]));
    assert_eq!(moment["closed"], json!({"at":"3"}));
}

#[test]
fn an_unscoped_offer_never_replaces_a_scoped_one() {
    let mut script = offers();
    let mut older = script[1].clone();
    older.3.as_object_mut().unwrap().remove("project");
    let mut rejected = older.3.clone();
    rejected["by"] = json!("lab/checker");
    rejected["why"] = json!("unfinished");
    script.push(older);
    script.push((run(3), Some("lab/checker"), EventKind::PrRejected, rejected));
    script.push((
        run(4),
        Some("garden/checker"),
        EventKind::PrMerged,
        merged(),
    ));
    let seen = moments(script);
    assert_eq!(seen.len(), 4);
    assert_eq!(seen[0]["seqs"], json!(["1", "5"]));
    assert_eq!(seen[1]["closed"], "pending");
    assert_eq!(seen[2]["closed"], "pending");
    assert_eq!(seen[3]["opened"], "missing");
}
