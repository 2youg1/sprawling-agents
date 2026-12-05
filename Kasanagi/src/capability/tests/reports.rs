// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const CHILD_ACTIONS: [CapabilityAction; 3] = [
    CapabilityAction::TaskDelegate,
    CapabilityAction::ResultReturn,
    CapabilityAction::ChildResultGet,
];

fn spawn(parent: &mut CapabilitySession) -> Result<CapabilitySession, CapabilityError> {
    let _receipt = parent.call(
        CapabilityCall::TaskDelegate {
            request: RequestKey(1),
        },
        NOW,
    )?;
    parent
        .take_next_child(NOW)?
        .map(|launch| launch.session)
        .ok_or(CapabilityError::InvalidRecord)
}

fn submit(phase: ReportStage, request: u128, receipt: Option<u128>) -> CapabilityCall {
    CapabilityCall::ReportReturn {
        report: ResultReport {
            body: "Approved task review".to_owned(),
            stage: phase,
            git_oid: None,
            child_receipt: receipt,
        },
        request: RequestKey(request),
    }
}

#[test]
fn proof_rejects_unreviewed_github_lookalike_oid_and_a_narrow_intermediate_cannot_read_inherited_context()
-> Result<(), CapabilityError> {
    let fixture = Fixture::create()?;
    let mut root = fixture.scope(31, vec![fixture.wide, fixture.private], CHILD_ACTIONS);
    let mut secondary = fixture.scope(32, vec![fixture.wide], CHILD_ACTIONS);
    secondary.expires_at = PublicationTime(190);
    let child = fixture.scope(33, vec![fixture.wide], [CapabilityAction::ResultReturn]);
    secondary.child = Some(Box::new(GrantScope {
        expires_at: PublicationTime(180),
        ..child
    }));
    root.child = Some(Box::new(secondary));
    let (mut root, _) = fixture.issue(root)?;
    let mut secondary = spawn(&mut root)?;
    let mut worker = spawn(&mut secondary)?;
    assert!(matches!(
        worker.call(
            CapabilityCall::ReportReturn {
                report: ResultReport {
                    body: "An invented commit".to_owned(),
                    stage: ReportStage::Completed,
                    git_oid: Some("1".repeat(40)),
                    child_receipt: None,
                },
                request: RequestKey(3),
            },
            NOW
        ),
        Err(CapabilityError::GitNotApproved)
    ));
    let _returned = worker.call(submit(ReportStage::Completed, 3, None), NOW)?;
    assert!(matches!(
        secondary.call(CapabilityCall::ChildResultGet, NOW),
        Err(CapabilityError::DisclosureDenied)
    ));
    assert!(matches!(
        root.call(CapabilityCall::ChildResultGet, NOW)?,
        CapabilityReply::ChildResult { report: None }
    ));
    Ok(())
}
