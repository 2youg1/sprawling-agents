// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_run_still_in_progress_cannot_be_a_predecessor() {
    let mut lines = prefix();
    lines.pop();
    assert!(handoff(written(lines).path(), prior()).is_err());
}

#[test]
fn partial_or_unconfirmed_text_is_not_an_observed_file() {
    let target = location('a');
    for (args, result) in [
        (
            json!({"file_path":target,"offset":2}),
            json!({"path":target,"text":"tail"}),
        ),
        (
            json!({"file_path":target}),
            json!({"path":target,"text":"partial","total_lines":3}),
        ),
        (
            json!({"file_path":target}),
            json!({"path":target,"text":"cached","unchanged":true}),
        ),
        (
            json!({"file_path":target}),
            json!({"path":target,"text":"failed","error":{"code":"E_TIMEOUT"}}),
        ),
    ] {
        let report = measured(vec![
            line(
                next(),
                EventKind::ToolCalled,
                json!({
                    "id":"read", "name":"read", "effect":"read", "args":args
                }),
            ),
            line(
                next(),
                EventKind::ToolResult,
                json!({
                    "tool_use_id":"read", "name":"read", "result":result
                }),
            ),
        ]);
        assert_eq!(report.first_required_file, Observation::Unknown);
    }
}

#[test]
fn unknown_external_effects_cannot_be_counted_as_success() {
    for outcome in [json!(true), json!("unknown"), json!(1), Value::Null] {
        let report = measured(vec![
            request(next(), "private host"),
            line(
                next(),
                EventKind::ToolResult,
                json!({
                    "tool_use_id":"external", "name":"browser",
                    "result":{"_meta":{"sprawling/effect-unknown":outcome}}
                }),
            ),
        ]);
        assert_eq!(report.repeated_external_request, Observation::Unknown);
    }
}

#[test]
fn a_parent_split_cannot_clear_the_child_claim_recorded_before_settlement() {
    let mut lines = prefix();
    lines.insert(2, claim(prior(), "1.1"));
    lines.extend([
        line(prior(), EventKind::RoadmapSplit, json!({"by":"lab/test","node":"1","verb":"split","children":["private plan","test the element"]})),
        open(next()), claim(next(), "1.1"),
    ]);
    let report = handoff(written(lines).path(), prior()).unwrap();
    assert_eq!(
        report.first_roadmap_claim,
        Observation::Matched {
            before: Seq::new(2),
            after: Seq::new(9)
        }
    );
}

#[test]
fn a_successor_cannot_also_be_the_direct_predecessor() {
    let pair = |parent: RunId| {
        written(vec![
            line(
                prior(),
                EventKind::RunStarted,
                json!({"predecessor": parent}),
            ),
            frozen(prior()),
            open(next()),
            frozen(next()),
        ])
    };
    let other = pair(RunId::from_bytes([3; 16]));
    assert_eq!(
        handoff(other.path(), prior()).unwrap().successor,
        Some(next())
    );
    let cycle = pair(next());
    assert!(handoff(cycle.path(), prior()).is_err());
}

#[test]
fn a_self_referential_opening_does_not_establish_a_pair() {
    let mut lines = vec![open(prior()), frozen(prior())];
    assert!(handoff(written(lines.clone()).path(), prior()).is_err());
    lines.push(open(next()));
    assert!(handoff(written(lines).path(), prior()).is_err());
}

#[test]
fn a_picture_receipt_is_not_a_text_read() {
    let target = location('a');
    let caption = format!("[picture attached: image/png 4x4, {target}]");
    let result = measured(vec![
        reading(&target),
        line(
            next(),
            EventKind::ToolResult,
            json!({
                "tool_use_id":"open","name":"read",
                "result":{"path":target,"text":caption,"bytes":caption.len()},
                "attachments":[{"locator":target,"width":4,"height":4,"media_type":"png"}]
            }),
        ),
    ]);
    assert_eq!(result.first_required_file, Observation::Unknown);
}

#[test]
fn unmatched_answers_leave_their_own_comparisons_open() {
    let entries = || {
        vec![
            reading(&location('b')),
            received(&location('b')),
            request(next(), "other host"),
            confirmed(next()),
        ]
    };
    let mut files = entries();
    files.push(line(
        next(),
        EventKind::ToolResult,
        json!({
            "tool_use_id":"missing","name":"read","result":{"text":"data","path":location('a')}
        }),
    ));
    let report = measured(files);
    assert_eq!(report.first_required_file, Observation::Unknown);
    assert!(matches!(
        report.repeated_external_request,
        Observation::Different { .. }
    ));
    let mut effects = entries();
    effects.push(line(
        next(),
        EventKind::ToolResult,
        json!({
            "tool_use_id":"missing","name":"browser","result":{"title":"private page"}
        }),
    ));
    let report = measured(effects);
    assert_eq!(report.repeated_external_request, Observation::Unknown);
    assert!(matches!(
        report.first_required_file,
        Observation::Different { .. }
    ));
}

#[test]
fn a_missing_or_different_room_invalidates_the_relation() {
    for addr in [None, Some(Address::parse("lab/other").unwrap())] {
        let mut successor = open(next());
        successor.addr = addr;
        let mut lines = prefix();
        lines.push(successor);
        assert!(handoff(written(lines).path(), prior()).is_err());
    }
    let mut no_address = line(prior(), EventKind::RunStarted, json!({}));
    no_address.addr = None;
    let mut lines = prefix();
    lines.insert(0, no_address);
    assert!(handoff(written(lines).path(), prior()).is_err());
}

#[test]
fn a_parent_link_alone_is_not_a_handoff() {
    let mut lines = prefix();
    lines.push(line(
        next(),
        EventKind::RunStarted,
        json!({"parent":prior()}),
    ));
    lines.extend([
        reading(&location('a')),
        received(&location('a')),
        claim(next(), "1"),
        frozen(next()),
    ]);
    let report = handoff(written(lines).path(), prior()).unwrap();
    assert_eq!(report.successor, None);
    assert_eq!(report.first_required_file, Observation::Unknown);
    assert_eq!(report.first_roadmap_claim, Observation::Unknown);
}

fn compare_requests(effect: Value, arg: &str, id: &str) -> Observation {
    let request = |run| {
        line(
            run,
            EventKind::ToolCalled,
            json!({
                "id":id,"name":"remote","args":{"filters":[{"search":arg}]},"effect":effect
            }),
        )
    };
    let result = |run| {
        line(
            run,
            EventKind::ToolResult,
            json!({
                "tool_use_id":id,"name":"remote","result":{
                    "content":[{"type":"text","text":"done"}],"isError":false,
                    "_meta":{"sprawling/effect-unknown":false}
                }
            }),
        )
    };
    let mut lines = vec![line(prior(), EventKind::RunStarted, json!({}))];
    lines.extend([
        request(prior()),
        result(prior()),
        frozen(prior()),
        open(next()),
        request(next()),
        result(next()),
        frozen(next()),
    ]);
    handoff(written(lines).path(), prior())
        .unwrap()
        .repeated_external_request
}

#[test]
fn a_complete_external_answer_is_accepted_for_each_external_effect() {
    for effect in [
        json!("egress"),
        json!("spend"),
        json!({"connector":{"label":"remote"}}),
        json!({"attach_user_browser":{"address":null}}),
    ] {
        assert!(matches!(
            compare_requests(effect, "data", "request"),
            Observation::Matched { .. }
        ));
    }
}

#[test]
fn redacted_request_keys_and_pairing_ids_are_not_identity() {
    for (arg, id) in [
        ("secret:redacted/value", "request"),
        ("data", "secret:redacted/id"),
        ("data", " "),
    ] {
        assert_eq!(
            compare_requests(json!("egress"), arg, id),
            Observation::Unknown
        );
    }
}

#[test]
fn an_empty_text_file_is_a_full_read_but_a_missing_text_field_is_not() {
    let target = location('a');
    let read = |result| {
        measured(vec![
            reading(&target),
            line(
                next(),
                EventKind::ToolResult,
                json!({"tool_use_id":"open","name":"read","result":result}),
            ),
        ])
        .first_required_file
    };
    let confirmed = Observation::Matched {
        before: Seq::new(4),
        after: Seq::new(8),
    };
    assert_eq!(
        read(json!({"path":target,"text":"","bytes":0,"total_lines":0})),
        confirmed
    );
    assert_eq!(read(json!({"path":target,"text":""})), confirmed);
    for incomplete in [
        json!({"path":target,"bytes":0}),
        json!({"path":target,"text":"","offset":7,"total_lines":7}),
        json!({"path":target,"text":"","total_lines":1}),
        json!({"path":target,"text":"abc","bytes":6}),
        json!({"path":target,"text":null}),
    ] {
        assert_eq!(read(incomplete), Observation::Unknown);
    }
}
