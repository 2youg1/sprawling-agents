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

use kernel::{EventKind, RunId, Seq};
use proptest::prelude::*;
use serde_json::json;

use super::super::encode::encode;
use super::super::project::Scanning;
use super::super::{Projected, Request, Selection, project};
use super::{Line, lines, parsed, person, run, write};

fn credential() -> String {
    format!("sk-ant-{}", "a1B2c3D4e5".repeat(9))
}

#[derive(Debug, Clone, Copy)]
enum Op {
    ToolCalled,
    ToolResult,
    ModelCalled,
    ModelReturned,
    Member,
}

type Step = (u8, Op, u16, bool);

fn line_of((which, op, key, secret): Step) -> Line {
    let note = if secret {
        credential()
    } else {
        "plain".to_owned()
    };
    let (kind, data) = match op {
        Op::ToolCalled => (
            EventKind::ToolCalled,
            json!({"id": format!("c{key}"), "name": "read", "note": note}),
        ),
        Op::ToolResult => (
            EventKind::ToolResult,
            json!({"tool_use_id": format!("c{key}"), "note": note}),
        ),
        Op::ModelCalled => (
            EventKind::ModelCalled,
            json!({"model": format!("m{key}"), "note": note}),
        ),
        Op::ModelReturned => (EventKind::ModelReturned, json!({"note": note})),
        Op::Member => (EventKind::ModelSelected, json!({"note": note})),
    };
    (run(which), Some("lab/a"), kind, data)
}

fn opening() -> Vec<Line> {
    vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (
            RunId::CITY,
            Some("lab"),
            EventKind::BuildingCreated,
            json!({"addr": "lab", "template": "builds"}),
        ),
        (run(1), Some("lab/a"), EventKind::RunStarted, json!({})),
        (run(2), Some("lab/a"), EventKind::RunStarted, json!({})),
    ]
}

fn exported(steps: &[Step], selection: &Selection, scanning: Scanning) -> (Vec<u8>, u64) {
    let dir = tempfile::tempdir().unwrap();
    let script = opening()
        .into_iter()
        .chain(steps.iter().copied().map(line_of))
        .collect();
    write(dir.path(), &lines(script), b"");
    let request = Request {
        selection: selection.clone(),
        ..person()
    };
    match project(dir.path(), &request, scanning).unwrap() {
        Projected::Whole { document, scans } => {
            (encode(&document).unwrap().bytes().to_vec(), scans)
        }
        Projected::EndsAt(reached) => panic!("the ledger ended at {reached:?}"),
    }
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::ToolCalled),
        Just(Op::ToolResult),
        Just(Op::ModelCalled),
        Just(Op::ModelReturned),
        Just(Op::Member),
    ]
}

fn step() -> impl Strategy<Value = Step> {
    (1u8..=2, op(), 0u16..3, prop::bool::weighted(0.3))
}

fn history() -> impl Strategy<Value = (Vec<Step>, Selection)> {
    prop::collection::vec(step(), 1..24).prop_flat_map(|steps| {
        let last = u64::try_from(steps.len()).unwrap().saturating_add(3);
        (Just(steps), 0..=last, 0..=last, prop::option::of(1u8..=2)).prop_map(
            |(steps, a, b, which)| {
                let selection = Selection::new(
                    Some(Seq::new(a.min(b))),
                    Some(Seq::new(a.max(b))),
                    which.map(run),
                    None,
                )
                .unwrap();
                (steps, selection)
            },
        )
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn the_lazy_scan_exports_the_bundle_the_full_scan_does((steps, selection) in history()) {
        let (full, full_scans) = exported(&steps, &selection, Scanning::Full);
        let (lazy, lazy_scans) = exported(&steps, &selection, Scanning::Lazy);
        prop_assert_eq!(parsed(&lazy), parsed(&full));
        prop_assert!(lazy_scans <= full_scans, "{lazy_scans} scans against {full_scans}");
    }
}
