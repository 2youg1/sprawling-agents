// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::json;

use kernel::{EventKind, Seq};

use super::Usage;
use super::tests::{fixture, hash, library, now, record};

#[test]
fn a_skill_whose_content_changed_is_asked_to_re_audit() {
    let mut ledger = fixture();
    ledger.push(record(
        now(14, 3),
        EventKind::SkillAudited,
        json!({ "skill": "kiln", "digest": hash("kiln v1").to_string(), "source": "skill_spector",
                "scanner": "skillspector 1", "verdict": "pass" }),
    ));
    let usage = Usage::fold(&ledger);
    let audit = |text: &str| {
        usage.skills(&[library("kiln", text)], Some("kiln")).skills[0].held[0]
            .audit
            .clone()
    };
    assert_eq!(
        audit("kiln v1"),
        wire::SkillAudit::Audited {
            verdict: kernel::event::record::AuditVerdict::Pass,
            at: Seq::new(14)
        }
    );
    assert_eq!(
        audit("kiln v2"),
        wire::SkillAudit::Stale {
            audited: hash("kiln v1")
        }
    );
}
