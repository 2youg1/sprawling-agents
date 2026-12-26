// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::super::terminal::Inside;
use super::helpers::*;
use kernel::{Address, EventKind, RunId, Seq, TimeMs};
use std::sync::Arc;

#[test]
fn a_question_this_city_refuses_comes_back_with_its_recovery() {
    let seen = typed("/wire cost_view\n", &terminal("127.0.0.1:2501", None));
    assert!(seen.contains("CostView is not scripted here"), "{seen}");
}

fn posted(script: &str) -> Vec<wire::Command> {
    let inside = inside();
    driven(script, &terminal("127.0.0.1:2501", None), &inside);
    take_commands(&inside)
}

fn take_commands(inside: &Inside) -> Vec<wire::Command> {
    std::iter::from_fn(|| match inside.desk.next(|_run| false) {
        accounting::worker::DeskWait::Command(posted, _underway) => Some(posted.command),
        accounting::worker::DeskWait::Idle
        | accounting::worker::DeskWait::Close(_)
        | accounting::worker::DeskWait::Gone => None,
    })
    .collect()
}

fn published(run: u64, room: &str, frozen: bool) -> wire::RunSummary {
    wire::RunSummary {
        run: RunId::parse(&format!("00000000-0000-0000-0000-{run:012x}")).unwrap(),
        who: room.to_owned(),
        frozen,
        last_seq: Seq::new(run),
        last_kind: if frozen {
            EventKind::RunFrozen
        } else {
            EventKind::RunStarted
        },
        addr: Some(Address::parse(room).unwrap()),
        started: Some(TimeMs::new(run)),
        completion: None,
        outcome: None,
        proof: None,
        pr: None,
        ask: None,
        task: None,
        goal: None,
        session_began: None,
        waiting: None,
    }
}

fn with_runs(runs: Vec<wire::RunSummary>) -> Inside {
    let mut inside = inside();
    inside.answering = Arc::new(move |query| {
        if let wire::Query::RunView { run } = query {
            let found = runs
                .iter()
                .find(|found| found.run == run)
                .cloned()
                .map(Box::new);
            return (Seq::new(20), Ok(wire::Answer::Run(found)));
        }
        assert!(matches!(query, wire::Query::CityView));
        (
            Seq::new(20),
            Ok(wire::Answer::City(wire::CityAnswer {
                runs: runs.clone(),
                active: 1,
                frozen: 0,
                buildings: Vec::new(),
                pursuits: Vec::new(),
                halted: Vec::new(),
                proved: Some(Seq::new(19)),
            })),
        )
    });
    inside
}

#[test]
fn a_reselected_room_stops_its_only_published_run() {
    let target = published(2, "hall/mayor", false);
    let run = target.run;
    let inside = with_runs(vec![
        published(1, "hall/mayor-side", false),
        target,
        published(3, "hall/mayor", true),
    ]);
    let said = driven(
        "/room hall/mayor-side/specific\n/stop\n/room hall/mayor\n/stop\n",
        &terminal("127.0.0.1:2501", None),
        &inside,
    );
    assert!(
        said.contains("no run is working in hall/mayor-side/specific"),
        "{said}"
    );
    assert!(
        matches!(take_commands(&inside).as_slice(), [wire::Command::Cancel { run: chosen, .. }] if *chosen == run),
        "the reselected room's active run is addressed: {said}"
    );
}

#[test]
fn a_wire_verb_without_a_key_gets_the_line_key() {
    let commands = posted("/wire halt {\"scope\":\"city\"}\n");
    assert!(
        matches!(commands.as_slice(), [wire::Command::Halt { .. }]),
        "the halt reaches the desk: {} command(s)",
        commands.len()
    );
}

#[test]
fn project_dispatch_only_has_a_goal_when_the_person_supplies_one() {
    let deliberate = |mode, goal: &str| {
        let body = serde_json::json!({
            "addr": "lab/review",
            "task": "check both guides",
            "goal": goal,
            "policy": wire::RunPolicy::of(mode)
        });
        format!("/wire dispatch {body}\n")
    };
    let mut script = "/room lab/review\ncheck both guides\n".to_owned();
    script.push_str(&deliberate(wire::Mode::Work, "list broken links"));
    script.push_str(&deliberate(wire::Mode::Chat, ""));
    let commands = posted(&script);
    let runs: Vec<_> = commands
        .iter()
        .filter_map(|command| {
            if let wire::Command::Dispatch {
                addr,
                task,
                goal,
                policy,
                ..
            } = command
            {
                Some((addr.as_str(), task.as_str(), goal.as_str(), policy.mode))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        runs,
        [
            ("lab/review", "check both guides", "", wire::Mode::Work),
            (
                "lab/review",
                "check both guides",
                "list broken links",
                wire::Mode::Work
            ),
            ("lab/review", "check both guides", "", wire::Mode::Chat),
        ]
    );
}
