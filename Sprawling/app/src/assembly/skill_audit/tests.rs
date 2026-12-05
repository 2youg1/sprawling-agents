// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use kernel::event::record::AuditVerdict;
use kernel::{Ledger, TimeMs};
fn draft(kind: EventKind, data: Payload) -> EventDraft {
    EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(0),
        who: "city".into(),
        addr: None,
        kind,
        data,
        ig: false,
    }
}

fn open(root: &Path) -> storage::JsonlLedger {
    storage::JsonlLedger::open(
        &kernel::layout::CityLayout::new(root).ledger(),
        TimeMs::new(0),
    )
    .unwrap()
    .0
}

fn landed(root: &Path, slot: &city::Slot, body: &str) -> (PathBuf, B3Hash) {
    let source = tempfile::tempdir().unwrap();
    let path = source.path().join("kiln.md");
    std::fs::write(&path, body).unwrap();
    let store = kernel::layout::CityLayout::new(root).cas();
    let mut cas = storage::Cas::open(&store).unwrap();
    let installed = city::install_skill(root, slot, &path, &mut |bytes| {
        cas.put(bytes).map_err(storage::StorageError::into_ax)
    })
    .unwrap();
    let read = |digest: &B3Hash| cas.get(digest).map_err(storage::StorageError::into_ax);
    (
        city::materialize(root, &installed.hash, &read).unwrap(),
        installed.hash,
    )
}

fn local_report(request: &city::AuditRequest, verdict: AuditVerdict) -> city::AuditReport {
    city::AuditReport {
        records: vec![SkillAudited {
            local_only_reason: None,
            skill: request.skill.clone(),
            digest: request.digest,
            source: kernel::event::record::AuditSource::SkillSpector,
            scanner: "scripted scanner".into(),
            verdict,
            risk: None,
            audited_at: None,
            link: None,
        }],
        failures: vec![],
    }
}

struct RefusingLedger {
    writes: usize,
}
impl Ledger for &mut RefusingLedger {
    fn append(&mut self, _: EventDraft) -> Result<kernel::EventRef, AxError> {
        self.writes = self.writes.checked_add(1).unwrap();
        Err(AxError::failure(
            AxCode::StorageFatal,
            "append an audit",
            "scripted writer failure",
        )
        .with_recovery("restart the writer"))
    }
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(24))]
    #[test]
    fn background_claims_keep_nodup_for_notification_traces(count in 0usize..32) {
        let dir = tempfile::tempdir().unwrap();
        landed(dir.path(), &city::Slot::library("tools").unwrap(), "# kiln
");
        let ledger = open(dir.path());
        let (send, receive) = mpsc::channel();
        for index in 0..count {
            send.send(EventRecord::from_draft(draft(EventKind::RunStarted, Payload::empty()),
                Seq::new(u64::try_from(index).unwrap()), kernel::ledger::GENESIS_PREV)).unwrap();
        }
        drop(send);
        let mut calls = 0usize;
        serve(dir.path(), ledger, &receive, &mut |request: &city::AuditRequest| {
            calls = calls.checked_add(1).unwrap();
            local_report(request, AuditVerdict::Unreachable)
        }).unwrap();
        proptest::prop_assert_eq!(calls, 1);
    }
}
