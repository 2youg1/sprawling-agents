// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::fs;

use kernel::{EventDraft, EventKind, Payload, RunId, TimeMs};

use super::*;
use crate::jsonl::{CheckedLine, LineFault, ledger_segments_at, read_line};

fn draft(t: u64) -> EventDraft {
    EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(t),
        who: "city".to_string(),
        addr: None,
        kind: EventKind::GateChecked,
        data: Payload::empty(),
        ig: false,
    }
}

fn four_segment_ledger(dir: &Path) -> JsonlLedger {
    let (mut ledger, _) = JsonlLedger::open(dir, TimeMs::new(0)).unwrap();
    ledger.set_roll_bytes_for_test(1);
    for t in 0..4 {
        ledger.append_all(vec![draft(t)]).unwrap();
    }
    ledger
}

#[test]
fn an_intact_chain_is_whole_across_segments_and_a_torn_tail_is_not_a_line() {
    let tmp = tempfile::tempdir().unwrap();
    let _ledger = four_segment_ledger(tmp.path());
    let last = ledger_segments_at(tmp.path()).unwrap().pop().unwrap();
    let mut bytes = fs::read(&last).unwrap();
    bytes.extend_from_slice(b"{\"v\":1,\"torn");
    fs::write(&last, bytes).unwrap();

    let mut seen = Vec::new();
    assert_eq!(
        audit_observing(tmp.path(), |record| seen.push(record.seq().value())).unwrap(),
        ChainAudit::Whole { lines: 4 }
    );
    assert_eq!(seen, [0, 1, 2, 3]);
    assert_eq!(
        audit_chain(tmp.path()).unwrap(),
        ChainAudit::Whole { lines: 4 }
    );
}

#[test]
fn an_early_line_changed_in_place_breaks_the_chain_at_the_line_after_it() {
    let tmp = tempfile::tempdir().unwrap();
    let _ledger = four_segment_ledger(tmp.path());
    let first = ledger_segments_at(tmp.path()).unwrap().remove(0);
    let tampered = fs::read_to_string(&first)
        .unwrap()
        .replace("\"who\":\"city\"", "\"who\":\"town\"");
    fs::write(&first, tampered).unwrap();

    assert_eq!(
        audit_chain(tmp.path()).unwrap(),
        ChainAudit::Broken(LineFault::ChainBreak.into_ax(2))
    );
}

#[test]
fn a_writer_awaiting_proof_refuses_until_the_chain_is_proved() {
    let tmp = tempfile::tempdir().unwrap();
    let mut ledger = four_segment_ledger(tmp.path());
    let halt = ChainHalt::awaiting_proof();
    ledger.halt_on(halt.clone());

    let before = ledger
        .append_all(vec![draft(9)])
        .map_err(|refused| *refused.into_ax().code());
    halt.prove();
    ledger.await_verdict();
    let after = ledger.append_all(vec![draft(10)]).map(|_| ());
    halt.trip(LineFault::ChainBreak.into_ax(2));
    let later = ledger.append_all(vec![draft(11)]).map(|_| ());

    assert_eq!(
        (
            before.err(),
            after.is_ok(),
            later.is_ok(),
            halt.proved(),
            halt.reason()
        ),
        (
            Some(kernel::AxCode::HistoryUnproven),
            true,
            true,
            true,
            None
        )
    );
    assert_eq!(ledger.read_raw_lines().unwrap().len(), 6);
}

fn verdict(checked: Result<CheckedLine, LineFault>) -> String {
    match checked {
        Ok(CheckedLine::Known(record)) => format!("known {}", record.seq().value()),
        Ok(CheckedLine::IgnoredUnknown(seq)) => format!("ignored {}", seq.value()),
        Err(LineFault::NotALine(_)) => "not a line".to_owned(),
        Err(LineFault::VersionAhead(v)) => format!("ahead {v}"),
        Err(LineFault::NotAVersion(v)) => format!("not a version {v}"),
        Err(LineFault::ChainBreak) => "chain break".to_owned(),
        Err(LineFault::SeqGap { found, expected }) => {
            format!("gap {} {}", found.value(), expected.value())
        }
        Err(LineFault::UnknownKind(kind)) => format!("unknown {kind}"),
        Err(LineFault::NotCanonical(_)) => "not canonical".to_owned(),
        Err(LineFault::SeqExhausted(_)) => "exhausted".to_owned(),
    }
}

#[test]
fn line_check_rules_pin_the_verdicts_of_a_fixed_fixture() {
    let mut prev = kernel::GENESIS_PREV;
    let mut lines: Vec<Vec<u8>> = Vec::new();
    for (at, kind) in [
        EventKind::CityInitialized,
        EventKind::RunStarted,
        EventKind::GateChecked,
    ]
    .into_iter()
    .enumerate()
    {
        let line = kernel::EventRecord::from_draft(
            EventDraft {
                kind,
                ..draft(1_000)
            },
            kernel::Seq::new(u64::try_from(at).unwrap()),
            prev,
        )
        .canonical_line()
        .unwrap();
        prev = kernel::ledger::chain_hash(&line);
        lines.push(line);
    }
    let mut check = LineCheck::at_genesis();
    let mut verdicts: Vec<String> = lines
        .iter()
        .map(|line| verdict(check.advance(line)))
        .collect();
    let first = String::from_utf8(lines[0].clone()).unwrap();
    let future = first.replace("\"city_initialized\"", "\"kind_from_the_future\"");
    let odd: Vec<Vec<u8>> = [
        future.clone(),
        format!("{},\"ig\":true}}", future.strip_suffix('}').unwrap()),
        first.replacen('{', "{ ", 1),
        first.replacen("{\"v\":", "{\"v\":9", 1),
    ]
    .into_iter()
    .map(String::into_bytes)
    .collect();
    verdicts.extend(odd.iter().map(|line| verdict(read_line(line))));
    let fixture: Vec<u8> = lines
        .iter()
        .chain(odd.iter())
        .flat_map(|line| line.iter().copied().chain(*b"\n"))
        .chain(verdicts.join("\n").into_bytes())
        .collect();

    let digest = kernel::B3Hash::digest(&fixture).to_string();
    assert_eq!(
        crate::verified_prefix::LINE_CHECK_RULES,
        format!("line-check-{}", digest.get(..16).unwrap()),
        "the per-line check changed what it accepts: set LINE_CHECK_RULES to this value"
    );
}
