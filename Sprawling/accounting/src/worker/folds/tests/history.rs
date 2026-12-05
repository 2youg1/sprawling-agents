// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::worker::*;

#[test]
fn a_run_history_that_stopped_early_says_where_to_resume_rather_than_that_it_ended() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    for n in 0..6u8 {
        worker
            .handle(wire::Command::CreateBuilding {
                addr: Address::parse(&format!("lab{n}")).unwrap(),
                template: wire::TemplateName::parse("minimal").unwrap(),
                rules: None,
                source: None,
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, &[n]),
            })
            .unwrap();
    }
    let views = crate::views::Views::rebuild(&report.ledger_dir).unwrap();

    let wire::Answer::History(page) = views
        .prepare(&wire::Query::RunHistory {
            run: RunId::CITY,
            before: None,
            limit: 1,
        })
        .finish()
    else {
        panic!("the run history query has an answer");
    };
    assert_eq!(page.records.len(), 1);
    let resume = page
        .earlier
        .expect("stopping on the limit is not reaching the beginning");
    assert!(
        resume.value() <= page.records[0].seq().value(),
        "resuming must not skip the records between"
    );

    let mut before = Some(resume);
    let mut guard = 0;
    while let Some(at) = before {
        let wire::Answer::History(page) = views
            .prepare(&wire::Query::RunHistory {
                run: RunId::CITY,
                before: Some(at),
                limit: 1,
            })
            .finish()
        else {
            panic!("the run history query has an answer");
        };
        before = page.earlier;
        guard += 1;
        assert!(guard < 1_000, "paging back does not terminate");
    }
}
