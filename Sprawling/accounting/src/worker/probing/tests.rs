// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn two_empty_readings_are_not_four_matching_answers() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let empty = probe.answered(vec![" ".to_owned(); 4])?;
    let comparison = probe::compare(&empty, &empty)?;
    assert_eq!(comparison.kept, 0);
    assert!(comparison.lost.is_empty());
    Ok(())
}

#[test]
fn answer_numbers_pin_omissions_even_out_of_order() {
    assert_eq!(
        answers_from("3. continue\n1. task\n4. GUIDE.md", 4),
        ["task", "", "continue", "GUIDE.md"]
    );
    assert_eq!(
        answers_from("1. task\n2.\n3. next\n3. other\n4. file\n5. extra", 4),
        ["task", "", "", "file"]
    );
    assert_eq!(
        answers_from("task\n\nnext\nfile", 4),
        ["task", "", "next", "file"]
    );
}

#[test]
fn missing_and_different_positions_are_disjoint_on_the_ledger() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let before = probe.answered(answers_from("1. task\n2. checked guide\n4. file", 4))?;
    let after = probe.answered(answers_from("1. task \n2. guide checked\n3. next", 4))?;
    let comparison = probe::compare(&before, &after)?;
    let record = eval_payload(
        &probe,
        RunId::from_bytes([1; 16]),
        (&before, &after),
        &comparison,
    );
    let payload = kernel::Payload::of(&record)?;
    assert_eq!(record.version, 2);
    assert_eq!(record.kept, 1);
    assert_eq!(record.lost, vec![1]);
    assert_eq!(
        payload.as_map().get("coverage"),
        Some(&serde_json::json!({
            "before_available": true, "after_available": true, "missing": [2, 3]
        }))
    );
    Ok(())
}

#[test]
fn a_failed_call_is_distinct_from_an_answer_sheet_left_blank() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let no_model = reading(&probe, None)?;
    let blank = probe.answered(answers_from("", 4))?;
    for (before, after) in [
        (&no_model, &blank),
        (&blank, &no_model),
        (&no_model, &no_model),
    ] {
        let comparison = probe::compare(before, after)?;
        assert!(comparison.lost.is_empty());
        assert_eq!(comparison.kept, 0);
        let record = eval_payload(
            &probe,
            RunId::from_bytes([1; 16]),
            (before, after),
            &comparison,
        );
        assert_eq!(
            record.coverage,
            Some(EvalCoverage {
                before_available: before == &blank,
                after_available: after == &blank,
                missing: vec![0, 1, 2, 3],
            })
        );
    }
    Ok(())
}

#[test]
fn a_different_edition_cannot_enter_the_same_comparison() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let old = probe::Probe::new(
        probe::ProbeId {
            name: "handoff".to_owned(),
            version: 1,
        },
        probe.questions().to_vec(),
    )?;
    assert!(probe::compare(&old.unavailable(), &probe.unavailable()).is_err());
    Ok(())
}
