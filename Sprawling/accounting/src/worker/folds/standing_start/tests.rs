// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{Address, RunId, Seq};
use storage::StoredSnapshot;

use super::*;
use crate::views::snapshot::start::snapshot_dir;
use crate::worker::RunWorker;

fn raise(worker: &mut RunWorker, names: std::ops::Range<u8>) {
    for n in names {
        let create = |name: &str, key: u8| wire::Command::CreateBuilding {
            addr: Address::parse(name).unwrap(),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, Seq::FIRST, &[n, key]),
        };
        worker.handle(create(&format!("lab{n}"), 0)).unwrap();
        let repeat = worker.handle(create("lab0", 1));
        assert!(n == 0 || repeat.is_err(), "{repeat:?}");
    }
}

#[test]
fn a_worker_refuses_a_line_rewritten_before_the_snapshot_in_a_sealed_segment() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = crate::worker::fixture::init_city(dir.path())
        .unwrap()
        .ledger_dir;
    let open = || {
        RunWorker::new(
            dir.path(),
            runtime::diagnostics::Diagnostics::off(),
            crate::worker::fixture::hands(),
        )
    };
    raise(&mut open().unwrap(), 0..3);
    Standing::fold(&ledger).unwrap();
    let StoredSnapshot::Present(cut) =
        storage::read_snapshot(&snapshot_dir::<StandingFolds>(dir.path())).unwrap()
    else {
        panic!("the fold cut no snapshot");
    };
    let segment = storage::ledger_segments_at(&ledger).unwrap().remove(0);
    let bytes = std::fs::read(&segment).unwrap();
    let lines: Vec<&[u8]> = bytes.split_inclusive(|held| *held == b'\n').collect();
    let (sealed, open_segment) = lines.split_at(usize::try_from(cut.seq().value()).unwrap());
    let mut sealed = sealed.concat();
    let at = sealed
        .windows(4)
        .position(|held| held == b"\"t\":")
        .unwrap()
        + 4;
    assert!(at < lines[0].len(), "the first line carries no timestamp");
    sealed[at] = if sealed[at] == b'1' { b'2' } else { b'1' };
    std::fs::write(&segment, sealed).unwrap();
    std::fs::write(
        ledger.join(format!("ledger-{:020}.jsonl", cut.seq().value())),
        open_segment.concat(),
    )
    .unwrap();

    let refused = open().map(|_| ());

    assert_eq!(refused, Err(storage::LineFault::ChainBreak.into_ax(2)));
}

fn candidates() -> (
    collab::OpenRequest,
    collab::OpenRequest,
    collab::OpenRequest,
) {
    let first = collab::OpenRequest {
        project: Address::parse("lab").unwrap(),
        node: collab::NodeId::parse("tree-a").unwrap(),
        implementer: "writer".to_owned(),
        branch: "tree-a".to_owned(),
        commit: "a".repeat(40),
    };
    let other = collab::OpenRequest {
        project: Address::parse("garden").unwrap(),
        ..first.clone()
    };
    let renewed = collab::OpenRequest {
        commit: "b".repeat(40),
        ..first.clone()
    };
    (first, other, renewed)
}

fn after_review(
    records: impl IntoIterator<Item = (kernel::EventKind, kernel::Payload)>,
) -> Vec<collab::OpenRequest> {
    let mut folds = StandingFolds::empty(Path::new("."));
    for (seq, (kind, data)) in (1..).zip(records) {
        folds
            .absorb(&EventRecord::from_draft(
                kernel::EventDraft {
                    run: RunId::from_bytes([8; 16]),
                    t: kernel::TimeMs::new(1),
                    who: "checker".to_owned(),
                    addr: Some(Address::parse("lab/room2").unwrap()),
                    kind,
                    data,
                    ig: false,
                },
                Seq::new(seq),
                B3Hash::digest(b"prev"),
            ))
            .unwrap();
    }
    folds.collaboration.requests
}

#[test]
fn stale_reviews_do_not_complete_another_project_or_a_newer_commit() {
    use kernel::EventKind::{PrMerged, PrOpened, PrRejected};
    let (first, other, renewed) = candidates();
    let merge = first
        .merged_payload(
            "c".repeat(40),
            "checker".to_owned(),
            kernel::event::record::CommitAttribution::default(),
        )
        .unwrap();
    let reject = first
        .rejected_payload("checker".to_owned(), "replace".to_owned())
        .unwrap();
    for (kind, closing) in [(PrMerged, merge.clone()), (PrRejected, reject)] {
        let open = after_review([
            (PrOpened, first.payload().unwrap()),
            (PrOpened, other.payload().unwrap()),
            (PrOpened, renewed.payload().unwrap()),
            (kind, closing),
        ]);
        assert_eq!(open, [other.clone(), renewed.clone()]);
    }
    let mut legacy = merge.into_map();
    legacy.remove("reviewed_commit");
    let open = after_review([
        (PrOpened, first.payload().unwrap()),
        (PrOpened, other.payload().unwrap()),
        (PrMerged, kernel::Payload::new(legacy).unwrap()),
    ]);
    assert_eq!(open, [other]);
}

fn encoding_fixture() -> StandingFolds {
    let room = Address::parse("lab/room1").unwrap();
    let signal = collab::Signal::new(
        kernel::event::record::SignalId::parse("sig-1").unwrap(),
        kernel::event::record::SignalKind::Thread,
        "lab/room2".to_owned(),
        room.clone(),
        kernel::Version::new(1),
        kernel::Payload::new(serde_json::Map::new()).unwrap(),
        kernel::TimeMs::new(1_000),
    )
    .unwrap();
    let claimed = kernel::Payload::of(&kernel::event::record::RoadmapMoved {
        by: room.as_str().to_owned(),
        node: kernel::NodeId::parse("1").unwrap(),
        step: kernel::event::record::RoadmapStep::Claimed {
            item: "parse the input".to_owned(),
        },
    })
    .unwrap();
    let (first, other, renewed) = candidates();
    let records = [
        (kernel::EventKind::PrOpened, first.payload().unwrap()),
        (kernel::EventKind::PrOpened, other.payload().unwrap()),
        (kernel::EventKind::PrOpened, renewed.payload().unwrap()),
        (
            kernel::EventKind::PrRejected,
            first
                .rejected_payload("checker".to_owned(), "replace".to_owned())
                .unwrap(),
        ),
        (
            kernel::EventKind::SignalEnqueued,
            signal.enqueued_payload().unwrap(),
        ),
        (kernel::EventKind::RoadmapClaimed, claimed),
        (
            kernel::EventKind::RulesChanged,
            kernel::Payload::new(
                crate::views::snapshot::tests::rules_changed()
                    .as_object()
                    .unwrap()
                    .clone(),
            )
            .unwrap(),
        ),
    ];
    let mut folds = StandingFolds::empty(Path::new("."));
    for (seq, (run, kind, data)) in (1..).zip(
        records
            .into_iter()
            .map(|(kind, data)| (RunId::from_bytes([7; 16]), kind, data))
            .chain(
                crate::views::snapshot::tests::proposal_dispositions()
                    .into_iter()
                    .chain(crate::views::snapshot::tests::provider_registrations())
                    .map(|(run, kind, value)| {
                        (
                            run,
                            kind,
                            kernel::Payload::new(value.as_object().unwrap().clone()).unwrap(),
                        )
                    }),
            ),
    ) {
        let record = EventRecord::from_draft(
            kernel::EventDraft {
                run,
                t: kernel::TimeMs::new(1_000),
                who: room.as_str().to_owned(),
                addr: Some(room.clone()),
                kind,
                data,
                ig: false,
            },
            Seq::new(seq),
            B3Hash::digest(b"prev"),
        );
        folds.absorb(&record).unwrap();
    }
    folds
}

#[test]
fn the_fold_rules_name_carries_the_digest_of_the_standing_encoding() {
    let fixture = encoding_fixture();
    let encoded = fixture.encode().unwrap();
    let restored = StandingFolds::decode(Path::new("."), &encoded).unwrap();
    assert_eq!(
        restored.collaboration.requests,
        fixture.collaboration.requests
    );
    let digest = B3Hash::digest(&encoded).to_string();

    let expected = format!("standing-fold-{}", digest.get(..16).unwrap());

    assert_eq!(
        STANDING_FOLD_RULES, expected,
        "the encoding of the standing folds changed: set STANDING_FOLD_RULES to the expected \
         value, so every snapshot cut under the old encoding is refused"
    );
}
