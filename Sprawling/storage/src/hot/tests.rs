// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use kernel::{B3Hash, EventDraft, Payload, TimeMs};

fn record(run: RunId, seq: u64, kind: EventKind) -> EventRecord {
    let draft = EventDraft {
        run,
        t: TimeMs::new(seq),
        who: "resident".to_owned(),
        addr: None,
        kind,
        data: Payload::new(serde_json::Map::new()).unwrap(),
        ig: false,
    };
    EventRecord::from_draft(draft, Seq::new(seq), B3Hash::digest(b""))
}

#[derive(Debug, Clone, Copy)]
enum Line {
    WaitStarted(bool, u64),
    WaitEnded,
    Frozen,
    Other,
}

fn line() -> impl proptest::strategy::Strategy<Value = Line> {
    use proptest::prelude::*;
    prop_oneof![
        (any::<bool>(), 0u64..1_000_000).prop_map(|(on, deadline)| Line::WaitStarted(on, deadline)),
        Just(Line::WaitEnded),
        Just(Line::Frozen),
        Just(Line::Other),
    ]
}

fn room(first: bool) -> kernel::Address {
    kernel::Address::parse(if first { "lab/one" } else { "lab/two" }).unwrap()
}

fn written(run: RunId, seq: u64, line: Line) -> EventRecord {
    match line {
        Line::WaitStarted(on, deadline) => {
            let mut data = serde_json::Map::new();
            data.insert("on".to_owned(), room(on).as_str().into());
            data.insert("signal".to_owned(), "s-1".into());
            data.insert("deadline_ms".to_owned(), deadline.into());
            let draft = EventDraft {
                run,
                t: TimeMs::new(seq),
                who: "resident".to_owned(),
                addr: None,
                kind: EventKind::SignalWaitStarted,
                data: Payload::new(data).unwrap(),
                ig: false,
            };
            EventRecord::from_draft(draft, Seq::new(seq), B3Hash::digest(b""))
        }
        Line::WaitEnded => record(run, seq, EventKind::SignalWaitEnded),
        Line::Frozen => record(run, seq, EventKind::RunFrozen),
        Line::Other => record(run, seq, EventKind::ToolCalled),
    }
}

fn model(trace: &[Line]) -> Option<RunWaiting> {
    let (_, waiting) = trace
        .iter()
        .fold((false, None), |(frozen, waiting), line| match *line {
            Line::WaitStarted(on, deadline) if !frozen => (
                frozen,
                Some(RunWaiting {
                    on: room(on),
                    until: TimeMs::new(deadline),
                }),
            ),
            Line::WaitStarted(..) | Line::Other => (frozen, waiting),
            Line::WaitEnded => (frozen, None),
            Line::Frozen => (true, None),
        });
    waiting
}

proptest::proptest! {
    #[test]
    fn waiting_folds_as_the_model_does(trace in proptest::collection::vec(line(), 0..24)) {
        let run = RunId::from_bytes([9u8; 16]);
        let mut view = HotView::new();
        view.apply(&record(run, 0, EventKind::RunStarted)).unwrap();
        for (at, line) in trace.iter().enumerate() {
            view.apply(&written(run, u64::try_from(at).unwrap().checked_add(1).unwrap(), *line)).unwrap();
        }
        let hot = view.get(&run).unwrap();
        proptest::prop_assert_eq!(&hot.waiting, &model(&trace));
        if hot.phase == RunPhase::Frozen {
            proptest::prop_assert_eq!(&hot.waiting, &None);
        }
    }
}

fn with_data(run: RunId, seq: u64, kind: EventKind, data: serde_json::Value) -> EventRecord {
    let draft = EventDraft {
        run,
        t: TimeMs::new(7_000),
        who: "resident".to_owned(),
        addr: None,
        kind,
        data: Payload::new(data.as_object().unwrap().clone()).unwrap(),
        ig: false,
    };
    EventRecord::from_draft(draft, Seq::new(seq), B3Hash::digest(b""))
}

#[test]
fn the_request_time_clears_with_the_pending_question() {
    let run = RunId::from_bytes([1; 16]);
    let mut hot = HotView::new();
    let ask = with_data(
        run,
        2,
        EventKind::ApprovalRequested,
        serde_json::json!({"action_desc":"read"}),
    );
    hot.apply(&ask).unwrap();
    let state = serde_json::to_value(hot.get(&run)).unwrap();
    assert_eq!(state["outcome"]["at"], 7000);
    assert_eq!(state["outcome"]["seq"], 2);
    hot.apply(&record(run, 3, EventKind::ToolCalled)).unwrap();
    hot.apply(&ask).unwrap();
    let state = serde_json::to_value(hot.get(&run)).unwrap();
    assert!(state["outcome"].is_null());
    assert!(state["ask"].is_null());
}

#[test]
fn a_cancellation_only_reports_what_its_freeze_record_says() {
    for (data, cause, failed) in [
        (serde_json::json!({"completion":"cancelled"}), None, false),
        (
            serde_json::json!({"completion":"cancelled", "cause":"process_died"}),
            Some("process_died"),
            false,
        ),
        (
            serde_json::json!({"completion":"cancelled", "failure": {"code":"E_TIMEOUT"}}),
            None,
            true,
        ),
    ] {
        let run = RunId::from_bytes([1; 16]);
        let mut hot = HotView::new();
        let freeze = with_data(run, 7, EventKind::RunFrozen, data);
        hot.apply(&freeze).unwrap();
        hot.apply(&freeze).unwrap();
        hot.apply(&record(run, 8, EventKind::PrOpened)).unwrap();
        let state = serde_json::to_value(hot.get(&run)).unwrap();
        assert_eq!(
            state["outcome"],
            serde_json::json!({
                "at":7000,"seq":7,"cause":cause,"failed":failed
            })
        );
        assert_eq!(hot.frozen_count(), 1);
    }
}

#[test]
fn the_result_retains_check_scope_receipts_and_two_recorded_versions() {
    let run = RunId::from_bytes([12; 16]);
    let mut hot = HotView::new();
    let base = "a".repeat(40);
    let head = "b".repeat(40);
    let steps = [
        (
            EventKind::CheckpointCommitted,
            serde_json::json!({"oid":base}),
        ),
        (
            EventKind::RunStarted,
            serde_json::json!({"task":"verify docs"}),
        ),
        (
            EventKind::ToolCalled,
            serde_json::json!({"name":"exec","id":"private-id","args":{"command":"private-command","check":"work"}}),
        ),
        (
            EventKind::ToolResult,
            serde_json::json!({"name":"exec","tool_use_id":"private-id","result":{"check":"work","exit_code":0,"stdout":"private-output"}}),
        ),
        (
            EventKind::ModelReturned,
            serde_json::json!({"text":"private-reply"}),
        ),
        (
            EventKind::RunFrozen,
            serde_json::json!({"completion":"done","evidence":[{"seq":5,"kind":"model_returned"}]}),
        ),
        (
            EventKind::CheckpointCommitted,
            serde_json::json!({"oid":head,"files":["private-path"]}),
        ),
    ];
    for (seq, (kind, data)) in (1..).zip(steps) {
        let row = with_data(run, seq, kind, data);
        hot.apply(&row).unwrap();
        hot.apply(&row).unwrap();
    }
    let state = serde_json::to_value(hot.get(&run)).unwrap();
    let proof = &state["proof"];
    assert_eq!(
        proof["evidence"],
        serde_json::json!([{"seq":5,"kind":"model_returned"}])
    );
    assert_eq!(proof["check"]["called"], 3);
    assert_eq!(proof["check"]["answered"], 4);
    assert_eq!(proof["check"]["target"], "work");
    assert_eq!(proof["check"]["exit_code"], 0);
    assert_eq!(proof["check"]["changed_after"], true);
    assert_eq!(proof["first"]["oid"], base);
    assert_eq!(proof["last"]["oid"], head);
    assert!(!proof.to_string().contains("private"));
}

fn proof_of(rows: Vec<(EventKind, serde_json::Value)>) -> RunProof {
    let mut hot = HotView::new();
    let run = RunId::from_bytes([41; 16]);
    for (seq, (kind, data)) in (1..).zip(rows) {
        hot.apply(&with_data(run, seq, kind, data)).unwrap();
    }
    hot.get(&run).unwrap().proof.clone()
}

#[test]
fn a_declared_check_only_reports_an_unambiguous_exit_of_the_same_call_and_target() {
    use EventKind::{ToolCalled, ToolResult};
    use serde_json::json;
    let call = (
        ToolCalled,
        json!({"name":"exec","id":"a","args":{"check":"work"}}),
    );
    let result = |id: &str, name: &str, out: serde_json::Value| {
        (
            ToolResult,
            json!({"tool_use_id":id,"name":name,"result":out}),
        )
    };
    let ok = json!({"check":"work","exit_code":0});
    let pass = result("a", "exec", ok.clone());
    let ordinary = (
        ToolCalled,
        json!({"name":"exec","id":"a","args":{"command":"tests"}}),
    );
    assert!(
        proof_of(vec![ordinary.clone(), pass.clone()])
            .check
            .is_none()
    );
    for rows in [
        vec![call.clone()],
        vec![call.clone(), result("a", "exec", json!({"exit_code":0}))],
        vec![
            call.clone(),
            result(
                "a",
                "exec",
                json!({"check":"work","outcome":"signalled","exit_code":0}),
            ),
        ],
        vec![
            call.clone(),
            result("a", "exec", json!({"check":"work","exit_code":"0"})),
        ],
        vec![
            call.clone(),
            result(
                "a",
                "exec",
                json!({"check":"work","exit_code":4294967296_i64}),
            ),
        ],
        vec![call.clone(), result("a", "exec", json!({"check":"work"}))],
        vec![
            call.clone(),
            result("a", "exec", json!({"check":"a".repeat(40),"exit_code":0})),
        ],
        vec![call.clone(), result("b", "exec", ok.clone())],
        vec![call.clone(), result("a", "read", ok.clone())],
        vec![
            call.clone(),
            (
                ToolResult,
                json!({"name":"exec","tool_use_id":"a","error":{},"result":ok}),
            ),
        ],
        vec![call.clone(), call.clone(), pass.clone()],
        vec![call.clone(), pass.clone(), pass.clone()],
        vec![call.clone(), pass.clone(), ordinary.clone()],
        vec![ordinary.clone(), call.clone(), pass.clone()],
        vec![pass.clone(), call.clone(), pass.clone()],
        vec![
            call.clone(),
            (EventKind::RunFrozen, json!({"completion":"done"})),
            pass.clone(),
        ],
    ] {
        let check = proof_of(rows).check.unwrap();
        assert_eq!(check.exit_code, None);
    }
    for code in [-1, 0, 1, 127] {
        let answer = result("a", "exec", json!({"check":"work","exit_code":code}));
        let check = proof_of(vec![call.clone(), answer]).check.unwrap();
        assert_eq!(check.exit_code, Some(code));
        assert_eq!(check.answered, Some(Seq::new(2)));
    }
    let later = (
        ToolCalled,
        json!({"name":"exec","id":"b","args":{"check":"work"}}),
    );
    let check = proof_of(vec![call, later, pass]).check.unwrap();
    assert_eq!((check.called, check.exit_code), (Seq::new(2), None));
}

#[test]
fn evidence_belongs_to_this_run_is_recent_and_is_bounded() {
    use EventKind::{HarnessAnswered, ModelReturned, RunFrozen};
    use serde_json::json;
    let mut rows = vec![(ModelReturned, json!({})); 40];
    rows.push((HarnessAnswered, json!({})));
    rows.push((
        RunFrozen,
        json!({"completion":"done","evidence":[
            {"kind":"harness_answered","seq":41},
            {"kind":"model_returned","seq":40},
            {"kind":"model_returned","seq":40},
            {"kind":"model_returned","seq":1},
            {"kind":"tool_result","seq":37},
            {"kind":"model_returned","seq":43},
            {"kind":"run_started","seq":41}
        ]}),
    ));
    let proof = proof_of(rows);
    assert!(proof.incomplete);
    assert_eq!(proof.evidence.len(), 2);
    assert_eq!(proof.evidence[0].seq, Seq::new(41));
    assert_eq!(proof.evidence[1].seq, Seq::new(40));
    let mut rows = vec![(ModelReturned, json!({})); 12];
    let cites: Vec<_> = (1..=12)
        .map(|seq| json!({"seq":seq,"kind":"model_returned"}))
        .collect();
    rows.push((RunFrozen, json!({"completion":"done","evidence":cites})));
    let proof = proof_of(rows);
    assert!(proof.incomplete);
    assert_eq!(proof.evidence.len(), 8);
}

#[test]
fn a_full_call_index_or_an_unknown_version_never_fabricates_success() {
    use EventKind::{CheckpointCommitted, ToolCalled, ToolResult};
    use serde_json::json;
    let mut rows: Vec<_> = (0..300)
        .map(|i| (ToolCalled, json!({"name":"read","id":i.to_string()})))
        .collect();
    rows.push((
        ToolCalled,
        json!({"name":"exec","id":"a","args":{"check":"work"}}),
    ));
    rows.push((
        ToolResult,
        json!({"name":"exec","tool_use_id":"a","result":{"check":"work","exit_code":0}}),
    ));
    assert_eq!(proof_of(rows).check.unwrap().exit_code, None);
    let mark = (CheckpointCommitted, json!({"oid":"0".repeat(40)}));
    for bad in [
        json!({"job":"pinned","oid":"1".repeat(40)}),
        json!({"oid":"zz"}),
        json!({"oid":"2".repeat(40),"files":"blur"}),
        json!({"oid":"2".repeat(40),"withheld":[true]}),
        json!({"job":42}),
        json!({"job":"brief"}),
        json!({}),
    ] {
        let proof = proof_of(vec![mark.clone(), (CheckpointCommitted, bad), mark.clone()]);
        assert_eq!((proof.first, proof.last), (None, None));
    }
    let proof = proof_of(vec![
        mark.clone(),
        (
            CheckpointCommitted,
            json!({"job": kernel::Locator::cas(B3Hash::digest(b"brief"))}),
        ),
        mark,
    ]);
    assert_eq!(proof.first.unwrap().seq, Seq::new(1));
    assert_eq!(proof.last.unwrap().seq, Seq::new(3));
}

#[test]
fn a_landing_that_keeps_the_checked_tree_does_not_ask_for_another_check() {
    use EventKind::{CheckpointCommitted, ToolCalled, ToolResult};
    use serde_json::json;
    let check = |landed: serde_json::Value| {
        proof_of(vec![
            (
                CheckpointCommitted,
                json!({"oid":"1".repeat(40),"tree":"a".repeat(40),"files":["first"]}),
            ),
            (
                ToolCalled,
                json!({"name":"exec","id":"a","args":{"check":"work"}}),
            ),
            (
                ToolResult,
                json!({"name":"exec","tool_use_id":"a","result":{"check":"work","exit_code":0}}),
            ),
            (
                CheckpointCommitted,
                json!({"oid":"2".repeat(40),"tree":"a".repeat(40),"files":[]}),
            ),
            (EventKind::RunFrozen, json!({"completion":"done"})),
            (CheckpointCommitted, landed),
        ])
        .check
        .unwrap()
    };
    let same = check(json!({"oid":"3".repeat(40),"tree":"a".repeat(40),"files":["first"]}));
    assert_eq!(same.exit_code, Some(0));
    assert!(!same.changed_after);
    for newer in [
        json!({"oid":"3".repeat(40),"tree":"b".repeat(40),"files":[]}),
        json!({"oid":"3".repeat(40),"files":["first"]}),
        json!({"oid":"3".repeat(40),"tree":"broken"}),
    ] {
        assert!(check(newer).changed_after);
    }
}
