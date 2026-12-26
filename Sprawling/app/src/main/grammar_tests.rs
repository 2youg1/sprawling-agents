// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::panic)]

use super::super::verbs::Verb;
use super::{Invocation, LineError, parse};

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn a_verb_of_two_words_is_read_from_two_words() {
    let exported = parse(&words(&["playback", "export", "city", "--run", "r"]));
    let helped = parse(&words(&["help", "playback", "check"]));
    let alone = parse(&words(&["playback"]));
    let mistyped = parse(&words(&["playback", "expot"]));
    let under = vec!["playback export", "playback check"];
    assert_eq!(
        (
            exported.map(|invocation| {
                let Invocation::Run(verb, read) = invocation else {
                    panic!("{invocation:?} is not a run");
                };
                (
                    Some(verb),
                    read.positional(1).cloned(),
                    read.value("--run").map(str::to_owned),
                )
            }),
            helped,
            alone,
            mistyped,
        ),
        (
            Ok((
                Some(Verb::PlaybackExport),
                Some("city".to_owned()),
                Some("r".to_owned())
            )),
            Ok(Invocation::Help(Verb::PlaybackCheck)),
            Err(LineError::UnknownVerb {
                given: "playback".to_owned(),
                nearest: under.clone(),
            }),
            Err(LineError::UnknownVerb {
                given: "playback expot".to_owned(),
                nearest: under,
            }),
        )
    );
}

#[test]
fn replay_can_measure_one_handoff_without_changing_plain_verification() {
    let run = "0198f6a2-7c4a-7bbb-9d1e-000000000001";
    let selected = parse(&words(&["replay", "--handoff", run, "ledger"]));
    assert_eq!(
        selected.map(|invocation| {
            let Invocation::Run(Verb::Replay, read) = invocation else {
                panic!("{invocation:?} is not replay");
            };
            (
                read.positional(1).cloned(),
                read.value("--handoff").map(str::to_owned),
            )
        }),
        Ok((Some("ledger".to_owned()), Some(run.to_owned())))
    );
    assert!(parse(&words(&["replay", "ledger", "--handoff"])).is_err());
}
