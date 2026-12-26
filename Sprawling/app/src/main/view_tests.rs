// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::{Audience, Selection, write_records, write_secret_findings};
use kernel::{Address, B3Hash, EventDraft, EventKind, EventRecord, Payload, RunId, Seq, TimeMs};
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn run(n: u8) -> RunId {
    RunId::parse(&format!("0198f6a2-7c4a-7bbb-9d1e-0000000000{n:02}")).unwrap()
}

fn question(asker: RunId) -> (Value, Value) {
    let cluster = kernel::ClusterKey {
        class: kernel::ApprovalClass::Question,
        detail: "push".to_owned(),
    };
    let item = kernel::ApprovalItem {
        id: kernel::ApprovalId::of(&asker, Seq::new(1)),
        actor: "tester".to_owned(),
        action_desc: "push".to_owned(),
        artifact: kernel::Locator::Cas {
            hash: B3Hash::digest(b""),
            range: None,
        },
        cluster_key: cluster.clone(),
        created: TimeMs::new(0),
        tainted: false,
    };
    let answer = kernel::event::record::ApprovalResolved {
        id: item.id.clone(),
        verdict: kernel::Ruling::Allow,
        cluster,
    };
    (
        serde_json::to_value(item).unwrap(),
        serde_json::to_value(answer).unwrap(),
    )
}

pub(super) fn write_city_ledger(dir: &Path) -> Vec<Vec<u8>> {
    let lab = Some(Address::parse("lab/a").unwrap());
    let yard = Some(Address::parse("yard/b").unwrap());
    let (asked_by_3, _) = question(run(3));
    let (asked_by_2, answered_2) = question(run(2));
    let script: Vec<(RunId, Option<Address>, EventKind, Value)> = vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (
            run(1),
            lab.clone(),
            EventKind::RunStarted,
            json!({"task": "E_TOOL x"}),
        ),
        (
            run(1),
            lab.clone(),
            EventKind::ToolCalled,
            json!({"tool": "read"}),
        ),
        (run(2), yard.clone(), EventKind::RunStarted, json!({})),
        (
            run(1),
            lab.clone(),
            EventKind::ToolCalled,
            json!({"tool": "E_TOOL"}),
        ),
        (
            run(3),
            lab.clone(),
            EventKind::RunForked,
            json!({"from": run(1).to_string(), "at_seq": 2}),
        ),
        (
            run(2),
            yard.clone(),
            EventKind::ToolCalled,
            json!({"tool": "write"}),
        ),
        (
            RunId::CITY,
            lab.clone(),
            EventKind::SessionOpened,
            json!({"carried": false}),
        ),
        (
            run(4),
            lab.clone(),
            EventKind::RunStarted,
            json!({"predecessor": run(1).to_string(), "parent": run(2).to_string()}),
        ),
        (
            run(1),
            lab.clone(),
            EventKind::RunFrozen,
            json!({"completion": "done"}),
        ),
        (
            run(4),
            lab.clone(),
            EventKind::ToolCalled,
            json!({"tool": "E_TOOL"}),
        ),
        (run(3), lab, EventKind::ApprovalRequested, asked_by_3),
        (run(2), yard, EventKind::ApprovalRequested, asked_by_2),
        (RunId::CITY, None, EventKind::ApprovalResolved, answered_2),
    ];
    let mut prev = kernel::GENESIS_PREV;
    let mut blob = Vec::new();
    let mut lines = Vec::new();
    for (seq, (run, addr, kind, data)) in script.into_iter().enumerate() {
        let draft = EventDraft {
            run,
            t: TimeMs::new(u64::try_from(seq).unwrap()),
            who: "tester".to_owned(),
            addr,
            kind,
            data: Payload::new(data.as_object().cloned().unwrap()).unwrap(),
            ig: false,
        };
        let line = EventRecord::from_draft(draft, Seq::new(u64::try_from(seq).unwrap()), prev)
            .canonical_line()
            .unwrap();
        prev = B3Hash::digest(&line);
        blob.extend_from_slice(&line);
        blob.push(b'\n');
        lines.push(line);
    }
    std::fs::write(dir.join("ledger-00000000000000000000.jsonl"), &blob).unwrap();
    lines
}

pub(super) fn viewed(dir: &Path, chosen: &Selection, audience: Audience) -> Vec<u8> {
    let mut out = Vec::new();
    write_records(dir, chosen, audience, &mut out).unwrap();
    out
}

pub(super) fn grepped(
    lines: &[Vec<u8>],
    keep: impl Fn(&Value, &[u8]) -> bool,
    tail: usize,
) -> Vec<u8> {
    let kept: Vec<&Vec<u8>> = lines
        .iter()
        .filter(|line| keep(&serde_json::from_slice(line).unwrap(), line))
        .collect();
    let skip = kept.len().saturating_sub(tail);
    kept.into_iter()
        .skip(skip)
        .flat_map(|line| line.iter().copied().chain(*b"\n"))
        .collect()
}

#[test]
fn secrets_lists_committed_and_refused_findings_without_the_matched_text() {
    let dir = tempfile::tempdir().unwrap();
    let finding = kernel::event::record::CheckpointFinding {
        path: "lab/SPEC.md".to_owned(),
        offset: 9,
        len: 24,
        line: 1,
        reason: "high entropy".to_owned(),
    };
    let committed =
        kernel::event::record::CheckpointCommitted::Committed(kernel::event::record::Commit {
            oid: kernel::GitOid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
            tree: None,
            by: kernel::event::record::CommitAttribution::default(),
            scope: vec!["lab".to_owned()],
            files: vec!["lab/SPEC.md".to_owned()],
            withheld: vec![finding.clone()],
        });
    let refused = kernel::event::record::SecretEgressBlocked::checkpoint(
        vec!["lab".to_owned()],
        vec![kernel::event::record::CheckpointFinding {
            reason: "anthropic".to_owned(),
            ..finding
        }],
    );
    let records = [
        (
            EventKind::CheckpointCommitted,
            Payload::of(&committed).unwrap(),
        ),
        (
            EventKind::SecretEgressBlocked,
            Payload::of(&refused).unwrap(),
        ),
    ];
    let mut prev = kernel::GENESIS_PREV;
    let mut bytes = Vec::new();
    for (seq, (kind, data)) in records.into_iter().enumerate() {
        let draft = EventDraft {
            run: run(1),
            t: TimeMs::new(u64::try_from(seq).unwrap()),
            who: "tester".to_owned(),
            addr: Some(Address::parse("lab/a").unwrap()),
            kind,
            data,
            ig: false,
        };
        let line = EventRecord::from_draft(draft, Seq::new(u64::try_from(seq).unwrap()), prev)
            .canonical_line()
            .unwrap();
        prev = B3Hash::digest(&line);
        bytes.extend_from_slice(&line);
        bytes.push(b'\n');
    }
    std::fs::write(dir.path().join("ledger-00000000000000000000.jsonl"), bytes).unwrap();

    let mut out = Vec::new();
    write_secret_findings(dir.path(), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        lines,
        vec![
            json!({
                "run": run(1).to_string(), "seq": 0, "outcome": "committed",
                "scope": ["lab"], "path": "lab/SPEC.md", "offset": 9,
                "len": 24, "line": 1, "reason": "high entropy"
            }),
            json!({
                "run": run(1).to_string(), "seq": 1, "outcome": "refused",
                "code": "E_SECRET_EGRESS", "scope": ["lab"], "path": "lab/SPEC.md",
                "offset": 9, "len": 24, "line": 1, "reason": "anthropic"
            }),
        ]
    );
    let matched = ["Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat();
    assert!(!text.contains(&matched));
}
