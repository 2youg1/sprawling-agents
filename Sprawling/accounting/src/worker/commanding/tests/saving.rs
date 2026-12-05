// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "test code"
)]

use kernel::B3Hash;
use kernel::event::record::{ProposalOffered, ProposalWithdrawn};

use crate::worker::*;

const NOTES: &str = "hall/notes.md";

fn notes() -> Address {
    Address::parse(NOTES).unwrap()
}

fn key(name: &[u8]) -> kernel::IdemKey {
    kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, name)
}

fn city(text: &str) -> (tempfile::TempDir, RunWorker) {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::write(dir.path().join(NOTES), text).unwrap();
    let worker = reopen(dir.path());
    (dir, worker)
}

fn reopen(root: &Path) -> RunWorker {
    RunWorker::new(
        root,
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap()
}

fn kept(root: &Path, bytes: &[u8]) -> bool {
    storage::Cas::open(&kernel::layout::CityLayout::new(root).cas())
        .unwrap()
        .contains(&B3Hash::digest(bytes))
}

fn on_disk(root: &Path) -> String {
    std::fs::read_to_string(root.join(NOTES)).unwrap()
}

fn lines(root: &Path, kind: &str) -> Vec<serde_json::Value> {
    let ledger = kernel::layout::CityLayout::new(root).ledger();
    runtime::replay::verify_ledger_dir(&ledger)
        .unwrap()
        .raw_lines()
        .iter()
        .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
        .filter(|value| value["kind"] == kind)
        .map(|value| value["data"].clone())
        .collect()
}

fn put_range(baseline: &str, edit: (u64, u64, &str), idem: &[u8]) -> wire::Command {
    let (start, end, text) = edit;
    wire::Command::PutRange(wire::RangeWrite {
        doc: notes(),
        baseline: B3Hash::digest(baseline.as_bytes()),
        edits: vec![documents::TextEdit {
            span: documents::Span::new(start, end).unwrap(),
            text: text.to_owned(),
        }],
        idem: key(idem),
    })
}

fn offer(worker: &mut RunWorker, run: u8, source: &str, change: (usize, usize, &str)) -> B3Hash {
    let (start, end, after) = change;
    let offered = ProposalOffered {
        doc: notes(),
        baseline: B3Hash::digest(source.as_bytes()),
        start: u64::try_from(start).unwrap(),
        end: u64::try_from(end).unwrap(),
        before: source[start..end].to_owned(),
        after: after.to_owned(),
    };
    let run = RunId::from_bytes([run; 16]);
    let id = documents::Offer::of(run, &offered).unwrap().id();
    worker
        .record_for(
            run,
            crate::effect::Line {
                who: "resident".to_owned(),
                addr: Address::parse("hall/mayor").unwrap(),
                kind: EventKind::ProposalOffered,
                data: Payload::of(&offered).unwrap(),
            },
        )
        .unwrap();
    id
}

fn code(refused: &AxError) -> &'static str {
    refused.code().as_str()
}

#[test]
fn a_second_save_from_the_same_version_is_refused_and_the_first_stands() {
    let (dir, mut worker) = city("one two\n");
    worker
        .handle(put_range("one two\n", (0, 3, "ONE"), b"first"))
        .unwrap();
    let late = worker
        .handle(put_range("one two\n", (4, 7, "TWO"), b"second"))
        .unwrap_err();
    assert_eq!(
        (code(&late), on_disk(dir.path())),
        ("E_VERSION_CONFLICT", "ONE two\n".to_owned())
    );
    let written = lines(dir.path(), "document_written");
    assert_eq!(
        written,
        vec![serde_json::json!({
            "at": NOTES,
            "baseline": B3Hash::digest(b"one two\n").to_string(),
            "version": B3Hash::digest(b"ONE two\n").to_string(),
            "bytes": 8,
        })]
    );
    assert!(
        kept(dir.path(), b"ONE two\n"),
        "the version a save leaves is in the store (wire §8-83)"
    );
}

#[test]
fn a_save_inside_the_reserved_subtree_is_refused() {
    let (_dir, mut worker) = city("x");
    for doc in [".sprawling/CONFIG.toml", "hall/.sprawling/RULES.toml"] {
        let refused = worker
            .handle(wire::Command::PutRange(wire::RangeWrite {
                doc: Address::parse(doc).unwrap(),
                baseline: B3Hash::digest(b""),
                edits: Vec::new(),
                idem: key(doc.as_bytes()),
            }))
            .unwrap_err();
        assert_eq!(code(&refused), "E_OUTSIDE_WRITE_DOMAIN", "{doc}");
    }
}

#[test]
fn the_city_lists_its_open_cards_newest_first_with_their_offer_time() {
    let source = "One. Two. Three.\n";
    let (dir, mut worker) = city(source);
    let first = offer(&mut worker, 1, source, (0, 4, "Uno."));
    let taken_back = offer(&mut worker, 2, source, (5, 9, "Deux."));
    let last = offer(&mut worker, 3, source, (10, 16, "Trois."));
    worker
        .record_for(
            RunId::from_bytes([2; 16]),
            crate::effect::Line {
                who: "resident".to_owned(),
                addr: Address::parse("hall/mayor").unwrap(),
                kind: EventKind::ProposalWithdrawn,
                data: Payload::of(&ProposalWithdrawn {
                    proposal: taken_back,
                })
                .unwrap(),
            },
        )
        .unwrap();
    drop(worker);
    let wire::Answer::OpenProposals(answer) =
        crate::views::ask(dir.path(), &wire::Query::OpenProposals).unwrap()
    else {
        panic!("the open cards of the city");
    };
    let listed: Vec<(Address, B3Hash, bool)> = answer
        .open
        .iter()
        .map(|card| (card.doc.clone(), card.id, card.at.is_some()))
        .collect();
    assert_eq!(listed, vec![(notes(), last, true), (notes(), first, true)]);
}
