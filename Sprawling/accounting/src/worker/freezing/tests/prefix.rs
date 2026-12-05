// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::wildcard_enum_match_arm, reason = "test code")]

use super::super::*;
use crate::worker::fixture::*;
use crate::worker::*;

fn segments_of_a_review_dispatch() -> Vec<(String, String)> {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::create_dir_all(dir.path().join("lab").join("room1")).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules("review = true\n"));
    let (base_url, _provider) = fake_openai(&["m-local"], vec![completion("done", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "measure the thing".to_owned(),
            goal: "a number with a unit, then stop".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let assembled = verified
        .lines()
        .iter()
        .find_map(|line| match line {
            runtime::replay::VerifiedLine::Known { record, .. }
                if record.kind() == EventKind::PromptAssembled =>
            {
                Some(
                    record
                        .data()
                        .read::<kernel::event::record::PromptAssembled>()
                        .unwrap(),
                )
            }
            _ => None,
        })
        .expect("a dispatch assembles a prompt");
    assembled
        .segments
        .into_iter()
        .map(|segment| (segment.slot, segment.hash.to_string()))
        .collect()
}

#[test]
fn a_review_dispatch_freezes_the_prefix_it_froze_on_the_accounting_thread() {
    let pinned = [
        (
            "city",
            "abadbb252de76ade1cdc761aa6f59e69bd301f459eeee820a946b3793288e01f",
        ),
        (
            "building",
            "204ff6ab2fde14dfb3659bebae0a2e2ba4ecb5a538690b76db492ad6b3276913",
        ),
        (
            "resident",
            "8c1c559aa850afea1525b5b620e2534c03adf5a999b6542d5f77374866d8a1a0",
        ),
        (
            "run",
            "452aa91752bdd57c04a2a8165fff1de0148273fe25f9c1b87c2c4e8a78cbed57",
        ),
    ]
    .map(|(slot, hash)| (slot.to_owned(), hash.to_owned()));
    assert_eq!(segments_of_a_review_dispatch(), pinned);
}
