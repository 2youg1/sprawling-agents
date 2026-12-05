// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::let_underscore_must_use,
    clippy::let_underscore_untyped,
    reason = "test code"
)]

use super::*;
use kernel::{EventDraft, EventKind, GENESIS_PREV, Payload, RunId, Seq, TimeMs};

const PLAN: &str = "\
| # | Item | Weight | Needs | Status | Evidence |
|---|------|--------|-------|--------|----------|
| 1 | groundwork | 1 |  | Blocked |  |
| 2 | build | 1 | 1 | Not started |  |
| 3 | ship | 1 | 2 | Not started |  |
";

fn city(text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("lab");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("Roadmap.md"), text).unwrap();
    dir
}

fn addr() -> Address {
    Address::parse("lab").unwrap()
}

#[test]
fn a_record_with_no_address_stales_every_plan_it_could_have_moved() {
    let dir = city(PLAN);
    let mut view = PlanView::default();
    assert_eq!(view.of(dir.path(), &addr()).rows.len(), 3);
    std::fs::write(
        dir.path().join("lab").join("Roadmap.md"),
        PLAN.replace("| 3 | ship | 1 | 2 | Not started |  |\n", ""),
    )
    .unwrap();

    let draft = EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(0),
        who: "owner".into(),
        addr: None,
        kind: EventKind::CheckpointCommitted,
        data: Payload::new(serde_json::Map::new()).unwrap(),
        ig: false,
    };
    view.apply(&EventRecord::from_draft(draft, Seq::FIRST, GENESIS_PREV));
    assert_eq!(
        view.of(dir.path(), &addr()).rows.len(),
        2,
        "a record belonging to no building makes every parsed plan suspect"
    );
}

#[test]
fn every_event_kind_has_a_reach() {
    let moving: Vec<String> = EventKind::ALL
        .into_iter()
        .filter(|kind| may_move_plan(*kind) != PlanReach::Untouched)
        .map(|kind| format!("{kind:?}"))
        .collect();
    assert_eq!(
        moving,
        vec![
            "CityInitialized",
            "BuildingCreated",
            "CheckpointCommitted",
            "RunFrozen",
            "RoadmapClaimed",
            "RoadmapFinished",
            "RoadmapReleased",
            "RoadmapSplit",
            "RoadmapBlocked",
            "SpineDocumentWritten",
        ],
        "these kinds move a plan and every other kind leaves it where it was"
    );
}
