// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn response(text: &str) -> Result<kernel::ModelReturn, AxError> {
    let message = kernel::model::message_payload(&[kernel::ContentBlock::Text {
        text: text.to_owned(),
    }])?;
    Ok(kernel::ModelReturn::bare(message, Vec::new()))
}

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
fn compact_localized_answers_stay_with_their_question() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let returned = response("1.任务\n3.下一步\n4.GUIDE.md")?;
    let read = reading(&probe, Some(&returned))?;
    assert_eq!(read.answers(), ["任务", "", "下一步", "GUIDE.md"]);
    assert_eq!(
        answers_from("4）notes.md\n1、查链接\n2．已核对\n3. report", 4),
        ["查链接", "已核对", "report", "notes.md"]
    );
    assert_eq!(
        answers_from("1.任务\n3.下一步\n3.修改\n4. 文件", 4),
        ["任务", "", "", "文件"]
    );
    Ok(())
}

#[test]
fn decimals_and_a_lone_numbered_filename_do_not_renumber_a_sheet() {
    assert_eq!(
        answers_from("task\n3.14 seconds\nnext\n1.md", 4),
        ["task", "3.14 seconds", "next", "1.md"]
    );
    assert_eq!(
        answers_from("1. task\n2.3 seconds\n4. 1.md", 4),
        ["task", "", "", "1.md"]
    );
}

#[test]
fn only_in_range_numbers_can_select_numbered_answers() {
    assert_eq!(
        answers_from("2026. review\nchecked\nnext\nnotes.md", 4),
        ["2026. review", "checked", "next", "notes.md"]
    );
    assert_eq!(
        answers_from("0. preamble\n3. continue\n5. extra", 4),
        ["", "", "continue", ""]
    );
}

#[test]
fn a_compact_duplicate_cannot_turn_into_a_match() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let before = reading(
        &probe,
        Some(&response("1. task\n2. done\n3. next\n4. file")?),
    )?;
    let after = reading(
        &probe,
        Some(&response("1. task\n1.other\n2. done\n3.next\n4.file")?),
    )?;
    let comparison = probe::compare(&before, &after)?;
    assert_eq!(comparison.kept, 3);
    assert_eq!(comparison.missing, [0]);
    assert!(comparison.lost.is_empty());
    Ok(())
}

#[test]
fn a_response_without_text_is_unavailable_even_if_the_call_succeeded() -> Result<(), AxError> {
    let probe = probe::handoff_probe()?;
    let message = kernel::model::message_payload(&[kernel::ContentBlock::Thinking {
        thinking: "not an answer".to_owned(),
        signature: String::new(),
    }])?;
    let mut returned = kernel::ModelReturn::bare(message, Vec::new());
    returned.stop = Some(kernel::StopReason::MaxTokens);
    let read = reading(&probe, Some(&returned))?;
    assert_eq!(read, probe.unavailable());
    assert!(reading(&probe, Some(&response(" ")?))?.available());
    Ok(())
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
    let blank = reading(&probe, Some(&response("")?))?;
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
