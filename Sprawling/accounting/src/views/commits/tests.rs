// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use kernel::{B3Hash, EventDraft, Payload, TimeMs};

fn record_by(
    kind: EventKind,
    data: serde_json::Map<String, serde_json::Value>,
    (seq, addr): (u64, &str),
    run: RunId,
) -> EventRecord {
    let draft = EventDraft {
        run,
        t: TimeMs::new(7),
        who: "resident".to_owned(),
        addr: Some(Address::parse(addr).unwrap()),
        kind,
        data: Payload::new(data).unwrap(),
        ig: false,
    };
    EventRecord::from_draft(draft, Seq::new(seq), B3Hash::digest(b""))
}

fn checkpoint_by(seq: u64, oid: &str, run: u8) -> EventRecord {
    let mut data = serde_json::Map::new();
    data.insert("oid".to_owned(), serde_json::Value::String(oid.to_owned()));
    record_by(
        EventKind::CheckpointCommitted,
        data,
        (seq, "lab/room1"),
        RunId::from_bytes([run; 16]),
    )
}

fn oid_at(seq: u64) -> String {
    format!("{seq:02x}").repeat(20)
}

#[test]
fn a_page_of_commits_carries_each_ones_message_from_git() {
    let dir = tempfile::tempdir().unwrap();
    let repo = git2::Repository::init(
        storage::ProjectRepository::at(dir.path(), &Address::parse("lab").unwrap())
            .unwrap()
            .root(),
    )
    .unwrap();
    let signature = git2::Signature::now("city", "city@example.invalid").unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    let said = "checkpoint: wave 2

Sprawling-Actor: lab/room1
";
    let made = repo
        .commit(Some("HEAD"), &signature, &signature, said, &tree, &[])
        .unwrap();
    let mut views = super::super::holding::Views::new(dir.path());
    views
        .fold_commit(&checkpoint_by(3, &made.to_string(), 1))
        .unwrap();
    views.fold_commit(&checkpoint_by(5, &oid_at(5), 1)).unwrap();
    let asked = wire::Query::Commits {
        building: None,
        before: None,
        limit: 20,
    };
    let wire::Answer::Commits(page) = views.prepare(&asked).finish() else {
        panic!("a page of commits");
    };
    let messages: Vec<(u64, Option<String>)> = page
        .commits
        .into_iter()
        .map(|commit| (commit.seq.value(), commit.message))
        .collect();
    assert_eq!(messages, vec![(5, None), (3, Some(said.to_owned()))]);
}

#[test]
fn only_a_merge_can_override_the_actors_project() {
    let owner = Address::parse("lab").unwrap();
    let remote = Address::parse("garden").unwrap();
    let run = RunId::from_bytes([1; 16]);
    for (kind, data, expected) in [
        (
            EventKind::CheckpointCommitted,
            serde_json::json!({"oid":oid_at(1),"project":"garden"}),
            &owner,
        ),
        (
            EventKind::PrMerged,
            serde_json::json!({"commit":oid_at(2)}),
            &owner,
        ),
        (
            EventKind::PrMerged,
            serde_json::json!({"commit":oid_at(3),"project":"garden"}),
            &remote,
        ),
    ] {
        let event = record_by(
            kind,
            data.as_object().unwrap().clone(),
            (4, "lab/room1"),
            run,
        );
        let (oid, facts) = commit_facts(&event).unwrap().unwrap();
        assert_eq!(facts.worked_under(&owner), expected == &owner);
        assert_eq!(facts.worked_under(&remote), expected == &remote);
        assert!(!facts.worked_under(&Address::parse("la").unwrap()));
        let answer = facts.answer(oid, vec![run], UsdMicros::new(0));
        assert_eq!(answer.actor.as_str(), "lab/room1");
        assert_eq!(answer.session.unwrap().as_str(), "room1");
    }
}
