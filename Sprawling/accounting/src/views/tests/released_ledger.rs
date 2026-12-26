// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::{
    Address, B3Hash, EventDraft, EventKind, Ledger, Locator, Payload, RunId, Seq, TimeMs,
};
use serde_json::{Value, json};
use wire::{Answer, Query};

use crate::views::Views;

fn append(dir: &Path, run: RunId, kind: EventKind, data: Value) -> Seq {
    let mut ledger = storage::JsonlLedger::open(dir, TimeMs::new(9)).unwrap().0;
    ledger
        .append(EventDraft {
            run,
            t: TimeMs::new(99),
            who: "city".to_owned(),
            addr: Some(Address::parse("lab/room").unwrap()),
            kind,
            data: Payload::of(&data).unwrap(),
            ig: false,
        })
        .unwrap()
        .seq()
}

fn before_writing(
    query: impl FnOnce(RunId, Seq) -> Query,
    kind: EventKind,
    data: Value,
) -> (Answer, Answer, Answer) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = crate::worker::fixture::init_city(tmp.path())
        .unwrap()
        .ledger_dir;
    let run = RunId::from_bytes([46; 16]);
    let start = append(
        &dir,
        run,
        EventKind::RunStarted,
        json!({"task":"check the guide"}),
    );
    let question = query(run, start);
    let views = Views::rebuild(&dir).unwrap();
    let first = views.prepare(&question).finish();
    let (as_of, deferred) = views.prepare_at(&question);
    drop(views);
    let written = append(&dir, run, kind, data);
    assert_eq!(as_of, written);
    let later = Views::rebuild(&dir).unwrap().prepare(&question).finish();
    (first, deferred.finish(), later)
}

fn same_until_published(query: impl FnOnce(RunId, Seq) -> Query, kind: EventKind, data: Value) {
    let (first, deferred, later) = before_writing(query, kind, data);
    assert_ne!(first, later, "the next view should see what was appended");
    assert_eq!(
        deferred, first,
        "a later append changed an answer that was already prepared"
    );
}

#[test]
fn city_history_ends_at_the_announced_height() {
    same_until_published(
        |_, _| Query::History {
            before: None,
            limit: 1,
        },
        EventKind::RunFrozen,
        json!({"completion":"done"}),
    );
}

#[test]
fn one_runs_history_ends_at_the_announced_height() {
    same_until_published(
        |run, _| Query::RunHistory {
            run,
            before: None,
            limit: 1,
        },
        EventKind::RunFrozen,
        json!({"completion":"done"}),
    );
}

#[test]
fn a_range_never_promises_an_unpublished_next_record() {
    same_until_published(
        |_, start| Query::HistoryRange {
            from: start,
            to: start.next().unwrap(),
            limit: 2,
        },
        EventKind::RunFrozen,
        json!({"completion":"done"}),
    );
}

#[test]
fn rounds_do_not_close_before_their_freeze_is_published() {
    same_until_published(
        |run, _| Query::Rounds { run },
        EventKind::RunFrozen,
        serde_json::to_value(kernel::event::record::RunFrozen::lost()).unwrap(),
    );
}

#[test]
fn evidence_waits_for_the_publication_of_the_screenshot() {
    same_until_published(
        |run, _| Query::Evidence { run, before: None },
        EventKind::ToolResult,
        json!({
            "name":"screenshot", "tool_use_id":"tc-1",
            "result":{"image": Locator::cas(B3Hash::digest(b"image")).to_string()}
        }),
    );
}

#[test]
fn tool_usage_waits_for_the_publication_of_the_call() {
    same_until_published(
        |_, _| Query::McpUsage { server: None },
        EventKind::ToolCalled,
        json!({
            "id":"tc-1","name":"tracker_list","args":{},"effect":{"connector":{"label":"tracker"}}
        }),
    );
}

#[test]
fn a_view_that_has_not_folded_genesis_cannot_read_it_from_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let views = Views::new(tmp.path());
    let (as_of, deferred) = views.prepare_at(&Query::History {
        before: None,
        limit: 1,
    });
    assert_eq!(as_of, Seq::FIRST);
    crate::worker::fixture::init_city(tmp.path()).unwrap();
    let Answer::History(page) = deferred.finish() else {
        panic!("missing the empty page")
    };
    assert!(page.records.is_empty());
    assert!(page.earlier.is_none());
}

#[test]
fn explicit_cursors_clamp_to_the_snapshot_and_page_without_repeating_the_boundary() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = crate::worker::fixture::init_city(tmp.path())
        .unwrap()
        .ledger_dir;
    let run = RunId::from_bytes([27; 16]);
    let first = append(
        &dir,
        run,
        EventKind::RunStarted,
        json!({"task":"check the guide"}),
    );
    let second = append(
        &dir,
        run,
        EventKind::RunFrozen,
        json!({"completion":"done"}),
    );
    let views = Views::rebuild(&dir).unwrap();
    let after = append(&dir, run, EventKind::PrOpened, json!({"branch":"later"}));
    let upper = Some(Seq::new(u64::MAX));
    for before in [None, upper, Some(after)] {
        for query in [
            Query::History { before, limit: 1 },
            Query::RunHistory {
                run,
                before,
                limit: 1,
            },
        ] {
            let Answer::History(page) = views.prepare(&query).finish() else {
                panic!("missing history page")
            };
            assert_eq!(page.records.len(), 1);
            assert_eq!(page.records[0].seq(), second);
            assert_eq!(page.earlier, Some(second));
        }
    }
    let Answer::History(page) = views
        .prepare(&Query::RunHistory {
            run,
            before: Some(second),
            limit: 1,
        })
        .finish()
    else {
        panic!("missing earlier page")
    };
    assert_eq!(page.records.len(), 1);
    assert_eq!(page.records[0].seq(), first);
    assert!(page.earlier.is_none());
    for (from, record, next) in [
        (first, Some(first), Some(second)),
        (second, Some(second), None),
        (after, None, None),
    ] {
        let Answer::HistoryRange(range) = views
            .prepare(&Query::HistoryRange {
                from,
                to: after,
                limit: 1,
            })
            .finish()
        else {
            panic!("missing recovery page")
        };
        assert_eq!((range.from, range.to, range.next), (from, after, next));
        assert_eq!(
            range
                .records
                .iter()
                .map(kernel::EventRecord::seq)
                .collect::<Vec<_>>(),
            record.into_iter().collect::<Vec<_>>()
        );
    }
}

fn replace_row(dir: &Path, at: Seq, change: impl FnOnce(&mut Value)) {
    let path = dir.join("ledger-00000000000000000000.jsonl");
    let intact = std::fs::read_to_string(&path).unwrap();
    let original = intact
        .lines()
        .find(|line| {
            kernel::EventRecord::parse_line(line.as_bytes())
                .unwrap()
                .seq()
                == at
        })
        .unwrap();
    let mut row: Value = serde_json::from_str(original).unwrap();
    change(&mut row);
    let changed = serde_json::to_string(&row).unwrap();
    kernel::EventRecord::parse_line(changed.as_bytes()).unwrap();
    assert_eq!(original.len(), changed.len());
    assert_ne!(original, changed);
    std::fs::write(&path, intact.replacen(original, &changed, 1)).unwrap();
}

#[test]
fn an_index_slot_cannot_deliver_a_record_beyond_the_published_view() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = crate::worker::fixture::init_city(tmp.path())
        .unwrap()
        .ledger_dir;
    let run = RunId::from_bytes([55; 16]);
    let at = append(
        &dir,
        run,
        EventKind::RunStarted,
        json!({"task":"check the guide"}),
    );
    let views = Views::rebuild(&dir).unwrap();
    let (as_of, history) = views.prepare_at(&Query::History {
        before: None,
        limit: 1,
    });
    let range = views.prepare(&Query::HistoryRange {
        from: at,
        to: as_of,
        limit: 1,
    });
    let ledger = views.ledger_ask();
    assert_eq!(ledger.recalled(run).unwrap().run, run);
    replace_row(&dir, at, |row| row["seq"] = json!(as_of));
    assert!(matches!(history.finish(), Answer::History(page) if page.records.is_empty()));
    assert!(matches!(range.finish(), Answer::HistoryRange(page)
        if page.records.is_empty() && page.next.is_none()));
    assert!(ledger.recalled(run).is_err());
}

#[test]
fn a_different_run_in_an_index_slot_cannot_supply_a_bill() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = crate::worker::fixture::init_city(tmp.path())
        .unwrap()
        .ledger_dir;
    let run = RunId::from_bytes([56; 16]);
    let at = append(
        &dir,
        run,
        EventKind::RunStarted,
        json!({"task":"check the guide"}),
    );
    let views = Views::rebuild(&dir).unwrap();
    let ledger = views.ledger_ask();
    assert!(ledger.recalled_bill(run).is_ok());
    replace_row(&dir, at, |row| {
        row["run"] = json!(RunId::from_bytes([57; 16]))
    });
    assert!(ledger.recalled_bill(run).is_err());
}

#[test]
fn an_unpublished_seq_in_a_cached_slot_cannot_supply_usage() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = crate::worker::fixture::init_city(tmp.path())
        .unwrap()
        .ledger_dir;
    let run = RunId::from_bytes([58; 16]);
    let question = Query::McpUsage { server: None };
    let before = Views::rebuild(&dir).unwrap().prepare(&question).finish();
    let at = append(
        &dir,
        run,
        EventKind::ToolCalled,
        json!({
            "id":"tc-1","name":"tracker_list","args":{},"effect":{"connector":{"label":"tracker"}}
        }),
    );
    let views = Views::rebuild(&dir).unwrap();
    assert_ne!(before, views.prepare(&question).finish());
    let (as_of, deferred) = views.prepare_at(&question);
    replace_row(&dir, at, |row| row["seq"] = json!(as_of));
    assert_eq!(before, deferred.finish());
}
