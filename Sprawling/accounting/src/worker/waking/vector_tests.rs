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

use std::collections::BTreeSet;
use std::sync::{Arc, Condvar, Mutex};

use super::super::*;
use crate::worker::fixture::*;
use crate::worker::waking::handing::{GraphAfter, Handing};

const PARENT: &str = "lab/room1";

fn diamond() -> Vec<collab::NodeContract> {
    [
        ("n1", &[][..]),
        ("n2", &["n1"][..]),
        ("n3", &["n1"][..]),
        ("n4", &["n2", "n3"][..]),
    ]
    .into_iter()
    .map(|(id, deps)| {
        collab::NodeContract::new(
            collab::NodeId::parse(&format!("lab/{id}")).unwrap(),
            format!("produce {id}"),
            deps.iter()
                .map(|dep| collab::NodeId::parse(&format!("lab/{dep}")).unwrap())
                .collect::<BTreeSet<_>>(),
            Vec::new(),
            Address::parse(&format!("lab/{id}")).unwrap(),
            PARENT.to_owned(),
            format!("{id} is checked"),
            format!("stop when {id} is checked"),
        )
        .unwrap()
    })
    .collect()
}

fn laid_out(
    dir: &std::path::Path,
    stopping: &[&str],
    pace: Pace,
) -> (RunWorker, std::path::PathBuf, Box<dyn std::any::Any>) {
    let report = crate::worker::fixture::init_city(dir).unwrap();
    let routes = ["n1", "n2", "n3", "n4"].map(|id| {
        let reply = if stopping.contains(&id) { "" } else { "done" };
        (format!("{id} is checked"), vec![completion(reply, None)])
    });
    let (base_url, provider) = fake_openai_paced(
        &["m-local"],
        routes
            .iter()
            .map(|(key, replies)| (key.as_str(), replies.clone()))
            .collect(),
        vec![completion("done", None)],
        pace,
    );
    let mut worker = worker_with_provider(dir, &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::CreateBuilding {
            addr: Address::parse("lab").unwrap(),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"create"),
        })
        .unwrap();
    let parent = Address::parse(PARENT).unwrap();
    let mut delegates = collab::DelegateDesk::new(
        kernel::Depth::Root,
        Address::parse("lab").unwrap(),
        collab::StartCheck::new(|_room: &Address| Ok(())),
    );
    let mut workshop =
        collab::WorkshopDesk::new(PARENT.to_owned(), collab::FanIn::new(), BTreeSet::new());
    workshop.lay_out(diamond(), &mut delegates).unwrap();
    let at = Assignment {
        addr: parent,
        session: None,
        resume: None,
        pictures: Vec::new(),
        effort: None,
        difficulty: None,
        model: None,
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        origin: None,
        parent: None,
        succession: None,
        taint: kernel::TaintSet::empty(),
        dispatched_by: kernel::event::Who::City,
    };
    let handing = Handing::new(
        &at,
        Arc::new(Mutex::new(delegates)),
        Arc::new(Mutex::new(workshop)),
        &Owing::unasked(Unasked::Schedule),
    );
    worker.collaborating.handing.insert(RunId::CITY, handing);
    worker.hand_over_at_call(RunId::CITY).unwrap();
    (worker, report.ledger_dir, Box::new(provider))
}

fn handed(ledger_dir: &std::path::Path) -> Vec<String> {
    runtime::replay::verify_ledger_dir(ledger_dir)
        .unwrap()
        .raw_lines()
        .iter()
        .filter_map(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
        .filter(|line| line["kind"] == "run_started")
        .filter_map(|line| line["addr"].as_str().map(str::to_owned))
        .collect()
}

type Gate = Arc<(Mutex<bool>, Condvar)>;

fn holding(key: &'static str, gate: &Gate) -> Pace {
    let gate = Arc::clone(gate);
    Arc::new(move |request: &str| {
        if !request.contains(key) {
            return;
        }
        let (opened, opening) = &*gate;
        drop(
            opening
                .wait_timeout_while(
                    opened.lock().unwrap(),
                    std::time::Duration::from_secs(10),
                    |opened| !*opened,
                )
                .unwrap(),
        );
    })
}

fn open(gate: &Gate) {
    *gate.0.lock().unwrap() = true;
    gate.1.notify_all();
}

fn joined(worker: &RunWorker) -> usize {
    worker
        .collaborating
        .joins
        .get(&Address::parse(PARENT).unwrap())
        .map_or(0, |join| join.artifacts().count())
}

fn until_joined(worker: &mut RunWorker, count: usize) {
    while joined(worker) < count && worker.driving() {
        worker
            .serve_flight(crate::worker::relay::Patience::Unbounded)
            .unwrap();
    }
}

fn refused_branches(held: &[&str]) {
    let dir = tempfile::tempdir().unwrap();
    let (mut worker, ledger, _provider) = laid_out(dir.path(), &[], Arc::new(|_| {}));
    for child in held {
        worker
            .set_admission(
                &wire::HaltScope::Workshop(Address::parse(child).unwrap()),
                kernel::event::record::Admittance::Halted,
            )
            .unwrap();
    }
    let landing = worker.land_the_rest();
    let order = handed(&ledger);
    assert!(!order.iter().any(|room| room == "lab/n4"), "{order:?}");
    assert_eq!(order.iter().filter(|room| *room == "lab/n1").count(), 1);
    for room in ["lab/n2", "lab/n3"] {
        assert_eq!(
            order.iter().filter(|started| *started == room).count(),
            usize::from(!held.contains(&room)),
            "{order:?}"
        );
    }

    let verified = runtime::replay::verify_ledger_dir(&ledger).unwrap();
    let mut trigger = None;
    let mut returned = BTreeSet::new();
    let mut landed = BTreeSet::new();
    for line in verified.lines() {
        let runtime::replay::VerifiedLine::Known { record, .. } = line else {
            continue;
        };
        if record.kind() == kernel::EventKind::RunStarted
            && record.addr().is_some_and(|room| room.as_str() == "lab/n1")
        {
            trigger = Some(record.run());
        }
        if record.kind() == kernel::EventKind::SignalLanded {
            let entry = record
                .data()
                .read::<kernel::event::record::SignalLanded>()
                .unwrap();
            assert!(landed.insert(entry.signal.as_str().to_owned()));
        }
        if record.kind() != kernel::EventKind::SignalEnqueued {
            continue;
        }
        let signal = collab::Signal::from_payload(record.data()).unwrap();
        if !held.contains(&signal.from()) {
            continue;
        }
        assert_eq!(record.run(), RunId::CITY);
        assert_eq!(signal.room().as_str(), PARENT);
        let Some(collab::Handback::Stopped { claim, because }) =
            collab::Handback::from_signal(&signal).unwrap()
        else {
            panic!("a refused node must not join");
        };
        assert!(because.contains("halted"), "{because}");
        assert_eq!(claim.node().as_str(), signal.from());
        let at = if signal.from() == "lab/n2" { 0 } else { 1 };
        assert_eq!(
            signal.id().as_str(),
            format!("handback-{}-after-{}-{at}", RunId::CITY, trigger.unwrap())
        );
        assert!(returned.insert(signal.id().as_str().to_owned()));
    }
    assert_eq!(returned.len(), held.len());
    assert!(returned.is_subset(&landed));
    landing.unwrap();
    assert_eq!(joined(&worker), 3 - held.len());
}

#[test]
fn a_refusal_in_the_next_wave_reaches_the_parent_and_the_other_room_still_runs() {
    refused_branches(&["lab/n2"]);
    refused_branches(&["lab/n3"]);
}

#[test]
fn the_original_desk_keeps_its_numeric_place_and_later_waves_have_their_own_names() {
    use crate::worker::dispatching::handback::RequestPlace;
    let first = RunId::from_bytes([1; 16]);
    let second = RunId::from_bytes([2; 16]);
    assert_eq!(RequestPlace::Desk(7).to_string(), "7");
    let place = |trigger| RequestPlace::After { trigger, offset: 7 }.to_string();
    assert_eq!(place(first), format!("after-{first}-7"));
    assert_ne!(place(first), place(second));
}

#[test]
fn two_refusals_in_one_wave_return_two_distinct_letters_and_never_join() {
    refused_branches(&["lab/n2", "lab/n3"]);
}

#[test]
fn vector_failed_hands_nothing_after_the_parent_fails() {
    let dir = tempfile::tempdir().unwrap();
    let gate = Gate::default();
    let (mut worker, ledger, _provider) =
        laid_out(dir.path(), &[], holding("n3 is checked", &gate));
    until_joined(&mut worker, 2);
    let failed =
        Err(
            kernel::AxError::failure(kernel::AxCode::Provider, "drive the parent", PARENT)
                .with_recovery("none: the parent stands in for a failed drive"),
        );
    worker
        .end_hand_over(RunId::CITY, GraphAfter::of(&failed))
        .unwrap();
    open(&gate);
    worker.land_the_rest().unwrap();
    let order = handed(&ledger);
    assert_eq!(order.len(), 3, "{order:?}");
    assert_eq!(order[0], "lab/n1");
    assert_eq!(
        order[1..].iter().cloned().collect::<BTreeSet<_>>(),
        ["lab/n2".to_owned(), "lab/n3".to_owned()].into()
    );
    assert_eq!(joined(&worker), 3, "a node in flight still hands back");
    assert!(
        !worker
            .collaborating
            .workshops
            .contains_key(&Address::parse(PARENT).unwrap())
    );
}

#[test]
fn a_stopped_branch_names_what_waits_for_it_and_who_can_intervene() {
    let dir = tempfile::tempdir().unwrap();
    let (mut worker, ledger, _provider) = laid_out(dir.path(), &["n2"], Arc::new(|_| {}));
    worker.land_the_rest().unwrap();
    assert_eq!(joined(&worker), 2);
    let order = handed(&ledger);
    assert_eq!(order.len(), 3, "{order:?}");
    assert!(!order.iter().any(|node| node == "lab/n4"));

    let verified = runtime::replay::verify_ledger_dir(&ledger).unwrap();
    let back = verified
        .lines()
        .iter()
        .filter_map(|line| match line {
            runtime::replay::VerifiedLine::Known { record, .. }
                if record.kind() == kernel::EventKind::SignalEnqueued =>
            {
                Some(collab::Signal::from_payload(record.data()).unwrap())
            }
            runtime::replay::VerifiedLine::Known { .. }
            | runtime::replay::VerifiedLine::IgnoredUnknown { .. } => None,
        })
        .find(|signal| signal.from() == "lab/n2")
        .unwrap();
    let Some(collab::Handback::Stopped { claim, because }) =
        collab::Handback::from_signal(&back).unwrap()
    else {
        panic!("a stopped node cannot become a result")
    };
    let text = back.payload().as_map()["text"].as_str().unwrap();
    assert!(because.contains("limit"), "{because}");
    assert!(!because.contains("done check"), "{because}");
    assert!(because.contains("lab/n4 waits for lab/n2"), "{because}");
    assert!(because.contains("owner: lab/room1"), "{because}");
    assert!(text.contains(&because), "{text}");
    assert!(text.contains("owner: lab/room1"), "{text}");
    assert!(text.contains(&claim.at().to_string()), "{text}");
    assert!(!text.contains("lab/n3"), "{text}");
    assert!(
        worker
            .collaborating
            .workshops
            .contains_key(&Address::parse(PARENT).unwrap())
    );
}

#[test]
fn a_stop_without_a_graph_reports_the_run_ending_instead_of_a_failed_project_check() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let parent = Address::parse(PARENT).unwrap();
    for (id, completion, reason) in [
        (1, kernel::Completion::Limit, "limit"),
        (2, kernel::Completion::Cancelled, "cancelled"),
    ] {
        let child = Dispatched {
            run: RunId::from_bytes([id; 16]),
            addr: Address::parse("lab/helper").unwrap(),
            who: "lab/helper".to_owned(),
            completion,
        };
        let arrived = worker.deliver_handback(&parent, &child).unwrap();
        let signal = arrived.signal();
        let Some(collab::Handback::Stopped { claim, because }) =
            collab::Handback::from_signal(signal).unwrap()
        else {
            panic!("a stopped child must not join")
        };
        assert!(because.contains(reason), "{because}");
        assert!(!because.contains("done check"), "{because}");
        assert!(!because.contains("waits for"), "{because}");
        let body = signal.payload().as_map()["text"].as_str().unwrap();
        assert!(body.contains(&because));
        assert!(body.contains(&claim.at().to_string()));
        assert!(!worker.collaborating.joins.contains_key(&parent));
    }
}
