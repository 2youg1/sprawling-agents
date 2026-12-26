// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::event::Payload;

fn bytes(payload: &Payload) -> String {
    serde_json::to_string(payload).unwrap()
}

fn job() -> Locator {
    Locator::parse("file:sim/lobby/room1@8ea61adc1c8339d02a5c665ba8280a85151ee549").unwrap()
}

fn typed_started(parent: Option<RunId>, predecessor: Option<RunId>) -> RunStarted {
    RunStarted {
        pictures: Vec::new(),
        task: "walk two waves".to_owned(),
        goal: "let an intervention land between them".to_owned(),
        job: Some(job()),
        parent,
        predecessor,
        dispatched_by: None,
        policy: None,
        naming: None,
        opening: None,
        effort: None,
        generation: None,
        routing: None,
        agent: None,
        skills: vec![
            SkillPin {
                name: "read".to_owned(),
                hash: B3Hash::digest(b"read"),
            },
            SkillPin {
                name: "edit".to_owned(),
                hash: B3Hash::digest(b"edit"),
            },
        ],
    }
}

#[test]
fn a_run_started_line_records_its_policy() {
    use crate::model::{AdmissionRequirement, LandingPolicy, Mode};
    let started = RunStarted {
        policy: Some(RunPolicy {
            mode: Mode::Work,
            write: crate::WriteLimit::Create,
            admit: AdmissionRequirement::Tested,
            landing: LandingPolicy::Experiment,
        }),
        ..typed_started(None, None)
    };
    let payload = Payload::of(&started).unwrap();
    assert_eq!(
        serde_json::to_value(&payload).unwrap()["policy"],
        serde_json::json!({
            "mode": "work",
            "write": "create",
            "admit": "tested",
            "landing": "experiment",
        })
    );
    assert_eq!(payload.read::<RunStarted>().unwrap(), started);
}

#[test]
fn a_run_started_line_records_the_naming_it_froze() {
    let naming = B3Hash::digest(b"{\"person\":\"2youg1\"}");
    let started = RunStarted {
        naming: Some(naming),
        ..typed_started(None, None)
    };
    let payload = Payload::of(&started).unwrap();
    assert_eq!(
        serde_json::to_value(&payload).unwrap()["naming"],
        serde_json::json!(naming.to_string())
    );
    assert_eq!(payload.read::<RunStarted>().unwrap(), started);
    let bare = Payload::of(&typed_started(None, None)).unwrap();
    assert!(!bytes(&bare).contains("naming"), "{}", bytes(&bare));
}

#[test]
fn a_run_started_line_records_the_effort_it_froze() {
    let started = RunStarted {
        effort: Some(crate::model::Effort::High),
        ..typed_started(None, None)
    };
    let payload = Payload::of(&started).unwrap();
    assert_eq!(
        serde_json::to_value(&payload).unwrap()["effort"],
        serde_json::json!("high")
    );
    assert_eq!(payload.read::<RunStarted>().unwrap(), started);
    let bare = Payload::of(&typed_started(None, None)).unwrap();
    assert!(!bytes(&bare).contains("effort"), "{}", bytes(&bare));
}

#[test]
fn old_handoff_measurements_keep_their_original_counts_and_shape() {
    let legacy = serde_json::json!({
        "probe": "handoff",
        "version": 1,
        "predecessor": RunId::from_bytes([1; 16]),
        "kept": 4,
        "lost": [],
        "before": ["", "", "", ""],
        "after": ["", "", "", ""]
    });
    let reading: EvalRun = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(reading.kept, 4);
    assert!(reading.coverage.is_none());
    assert_eq!(serde_json::to_value(reading).unwrap(), legacy);
}
