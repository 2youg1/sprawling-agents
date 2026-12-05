// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::addr;
use crate::worker::fixture::*;
use crate::worker::*;

fn a_mother_ran(city_root: &std::path::Path) -> (RunWorker, kernel::Origin, impl Sized) {
    crate::worker::fixture::init_city(city_root).unwrap();
    let (base_url, provider) =
        fake_openai(&["m-local"], vec![completion("the meter says 42", None)]);
    let mut worker = worker_with_provider(city_root, &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: addr("lab/room2"),
            task: "measure the meter".to_owned(),
            goal: "a number is written down".to_owned(),
            model: None,
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"mother"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
        })
        .unwrap();
    let started =
        runtime::replay::verify_ledger_dir(&kernel::layout::CityLayout::new(city_root).ledger())
            .unwrap()
            .lines()
            .iter()
            .find_map(|line| match line {
                runtime::replay::VerifiedLine::Known { record, .. }
                    if record.kind() == EventKind::RunStarted =>
                {
                    Some(kernel::Origin {
                        run: record.run(),
                        at_seq: record.seq(),
                    })
                }
                runtime::replay::VerifiedLine::Known { .. }
                | runtime::replay::VerifiedLine::IgnoredUnknown { .. } => None,
            })
            .expect("the mother ran");
    (worker, started, provider)
}

#[test]
fn checking_a_branch_origin_does_not_verify_the_history() {
    let dir = tempfile::tempdir().unwrap();
    let (mut worker, started, _provider) = a_mother_ran(dir.path());
    break_the_chain_after_genesis(dir.path());

    let checked = worker.origin_is_real(started);
    assert!(
        checked.is_ok(),
        "a branch check verified the history: {checked:?}"
    );
}
