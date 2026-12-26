// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::unwrap_used, reason = "test fixtures")]

use kernel::{EventDraft, Payload, TimeMs};
use serde_json::{Value, json};
use storage::{JsonlLedger, ledger_segments_at};

use super::*;

fn prior() -> RunId {
    RunId::from_bytes([1; 16])
}

fn next() -> RunId {
    RunId::from_bytes([2; 16])
}

fn line(run: RunId, kind: EventKind, data: Value) -> EventDraft {
    EventDraft {
        run,
        kind,
        t: TimeMs::new(12),
        who: "worker".to_owned(),
        addr: Some(Address::parse("lab/test").unwrap()),
        data: Payload::of(&data).unwrap(),
        ig: false,
    }
}

fn location(byte: char) -> String {
    format!("cas:b3-{}", byte.to_string().repeat(64))
}

fn claim(run: RunId, node: &str) -> EventDraft {
    line(
        run,
        EventKind::RoadmapClaimed,
        json!({
            "by":"lab/test", "node":node, "verb":"claimed", "item":"private plan"
        }),
    )
}

fn request(run: RunId, link: &str) -> EventDraft {
    line(
        run,
        EventKind::ToolCalled,
        json!({
            "id":"external", "name":"browser","effect":"egress","args":{"url":link}
        }),
    )
}

fn confirmed(run: RunId) -> EventDraft {
    line(
        run,
        EventKind::ToolResult,
        json!({
            "tool_use_id":"external", "name":"browser","result":{"title":"private page"}
        }),
    )
}

fn reading(path: &str) -> EventDraft {
    line(
        next(),
        EventKind::ToolCalled,
        json!({
            "id":"open", "name":"read","effect":"read","args":{"file_path":path}
        }),
    )
}

fn received(path: &str) -> EventDraft {
    line(
        next(),
        EventKind::ToolResult,
        json!({
            "tool_use_id":"open", "name":"read","result":{"text":"private text","path":path}
        }),
    )
}

fn frozen(run: RunId) -> EventDraft {
    line(run, EventKind::RunFrozen, json!({"completion":"done"}))
}

fn open(run: RunId) -> EventDraft {
    line(
        run,
        EventKind::RunStarted,
        json!({"task":"private task","predecessor":prior()}),
    )
}

fn prefix() -> Vec<EventDraft> {
    vec![
        line(
            prior(),
            EventKind::RunStarted,
            json!({"task":"private task"}),
        ),
        claim(prior(), "1"),
        request(prior(), "private host"),
        confirmed(prior()),
        line(
            prior(),
            EventKind::HandoffWritten,
            json!({
                "must_read":[location('a'),location('b')], "overview":"private task",
                "progress":"", "context":"", "next_step":""
            }),
        ),
        frozen(prior()),
    ]
}

fn written(lines: Vec<EventDraft>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let (mut ledger, _) = JsonlLedger::open(dir.path(), TimeMs::new(0)).unwrap();
    ledger.append_all(lines).unwrap();
    dir
}

fn measured(extra: Vec<EventDraft>) -> HandoffReport {
    let mut lines = prefix();
    lines.push(open(next()));
    lines.extend(extra);
    lines.push(frozen(next()));
    handoff(written(lines).path(), prior()).unwrap()
}

#[test]
fn a_verified_pair_reports_evidence_locations_and_no_content() {
    let report = measured(vec![
        reading(&location('a')),
        received(&location('a')),
        claim(next(), "1"),
        request(next(), "private host"),
        confirmed(next()),
    ]);
    assert_eq!(report.verified_lines, 13);
    assert_eq!(report.successor, Some(next()));
    let matched = |a, b| Observation::Matched {
        before: Seq::new(a),
        after: Seq::new(b),
    };
    assert_eq!(report.first_required_file, matched(4, 8));
    assert_eq!(report.first_roadmap_claim, matched(1, 9));
    assert_eq!(report.repeated_external_request, matched(3, 11));
    let printed = serde_json::to_string(&report).unwrap();
    assert!(!printed.contains("private"));
    assert!(!printed.contains(&location('a')));
    assert!(!printed.contains("lab/test"));
}

#[test]
fn different_material_and_first_claim_are_not_overwritten_by_later_work() {
    let report = measured(vec![
        reading(&location('b')),
        received(&location('b')),
        claim(next(), "2"),
        claim(next(), "1"),
        request(next(), "another host"),
        confirmed(next()),
    ]);
    assert!(matches!(
        report.first_required_file,
        Observation::Different { .. }
    ));
    assert!(matches!(
        report.first_roadmap_claim,
        Observation::Different { .. }
    ));
    assert!(matches!(
        report.repeated_external_request,
        Observation::Different { .. }
    ));
}

#[test]
fn failed_or_unmatched_calls_and_a_sibling_do_not_count() {
    let other = RunId::from_bytes([3; 16]);
    let report = measured(vec![
        reading(&location('a')),
        received(&location('b')),
        claim(other, "1"),
        request(next(), "private host"),
        confirmed(other),
        line(
            next(),
            EventKind::ToolResult,
            json!({
                "tool_use_id":"external", "name":"browser", "error":{"code":"E_TOOL_OUTCOME_UNKNOWN"}
            }),
        ),
        confirmed(next()),
    ]);
    assert_eq!(report.first_required_file, Observation::Unknown);
    assert_eq!(report.first_roadmap_claim, Observation::Unknown);
    assert_eq!(report.repeated_external_request, Observation::Unknown);
}

#[test]
fn no_opening_no_successor_and_a_second_successor_are_distinct() {
    let dir = written(prefix());
    let report = handoff(dir.path(), prior()).unwrap();
    assert_eq!(report.successor, None);
    assert_eq!(report.first_required_file, Observation::Unknown);
    assert!(handoff(dir.path(), next()).is_err());
    let mut lines = prefix();
    lines.push(open(next()));
    lines.push(open(RunId::from_bytes([4; 16])));
    assert!(handoff(written(lines).path(), prior()).is_err());
}

#[test]
fn a_stopped_claim_and_an_ambiguous_tool_result_give_no_verdict() {
    let mut lines = prefix();
    lines.extend([
        line(prior(), EventKind::RoadmapBlocked, json!({"node":"1"})),
        open(next()),
        claim(next(), "1"),
        request(next(), "private host"),
        line(
            next(),
            EventKind::ToolResult,
            json!({
                "tool_use_id":"external", "name":"browser",
                "result":{"_meta":{"sprawling/effect-unknown":true}}
            }),
        ),
        frozen(next()),
        reading(&location('a')),
        received(&location('a')),
    ]);
    let report = handoff(written(lines).path(), prior()).unwrap();
    assert_eq!(report.first_roadmap_claim, Observation::Unknown);
    assert_eq!(report.repeated_external_request, Observation::Unknown);
    assert_eq!(report.first_required_file, Observation::Unknown);
}

#[test]
fn no_report_is_returned_if_the_chain_breaks_after_the_pair() {
    let mut lines = prefix();
    lines.extend([open(next()), claim(next(), "1"), frozen(next())]);
    let dir = written(lines);
    let tail = ledger_segments_at(dir.path()).unwrap().pop().unwrap();
    let mut bytes = std::fs::read(&tail).unwrap();
    bytes.extend_from_slice(b"broken\n");
    std::fs::write(&tail, &bytes).unwrap();
    assert!(handoff(dir.path(), prior()).is_err());
    assert_eq!(std::fs::read(tail).unwrap(), bytes);
}

#[test]
fn an_overlapping_id_cannot_credit_a_redacted_request_to_an_earlier_call() {
    let result = measured(vec![
        request(next(), "private host"),
        request(next(), "secret:redacted"),
        confirmed(next()),
    ]);
    assert_eq!(result.repeated_external_request, Observation::Unknown);
}

#[test]
fn a_partial_read_cannot_turn_an_inconclusive_comparison_into_a_difference() {
    let target = location('a');
    let report = measured(vec![
        reading(&location('b')),
        received(&location('b')),
        line(
            next(),
            EventKind::ToolCalled,
            json!({
                "id":"remaining", "name":"read", "effect":"read", "args":{"file_path":target}
            }),
        ),
        line(
            next(),
            EventKind::ToolResult,
            json!({
                "tool_use_id":"remaining", "name":"read",
                "result":{"text":"private","path":target,"next_offset":54}
            }),
        ),
    ]);
    assert_eq!(report.first_required_file, Observation::Unknown);
}

#[test]
fn a_failed_external_call_does_not_mask_two_observable_file_versions() {
    let report = measured(vec![
        reading(&location('b')),
        received(&location('b')),
        request(next(), "private host"),
        line(
            next(),
            EventKind::ToolResult,
            json!({
                "tool_use_id":"external", "name":"browser", "error":{"code":"E_TOOL_OUTCOME_UNKNOWN"}
            }),
        ),
    ]);
    assert!(matches!(
        report.first_required_file,
        Observation::Different { .. }
    ));
    assert_eq!(report.repeated_external_request, Observation::Unknown);
}

#[test]
fn calls_beyond_the_bound_cannot_turn_a_gap_into_a_negative() {
    let mut many = vec![reading(&location('b')), received(&location('b'))];
    many.extend((0..1024).map(|ordinal| {
        line(
            next(),
            EventKind::ToolCalled,
            json!({
                "id":ordinal.to_string(), "name":"status", "args":{}, "effect":"read"
            }),
        )
    }));
    many.push(line(
        next(),
        EventKind::ToolCalled,
        json!({
            "id":"late", "name":"read", "args":{"file_path":location('a')}, "effect":"read"
        }),
    ));
    many.push(line(next(), EventKind::ToolResult, json!({
        "tool_use_id":"late", "name":"read", "result":{"path":location('a'),"text":"private text"}
    })));
    assert_eq!(measured(many).first_required_file, Observation::Unknown);
}

mod evidence;
