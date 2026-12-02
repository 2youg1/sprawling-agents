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

fn own_receipt(reply: CapabilityReply) -> Result<u128, CapabilityError> {
    let CapabilityReply::Receipt { receipt, .. } = reply else {
        return Err(CapabilityError::InvalidRecord);
    };
    u128::from_str_radix(&receipt, 16).map_err(|_| CapabilityError::InvalidRecord)
}

#[test]
fn each_parent_forwards_the_direct_child_after_checking_current_lineage()
-> Result<(), CapabilityError> {
    let fixture = Fixture::create()?;
    let anchors = vec![fixture.private, fixture.wide];
    let mut root = fixture.scope(21, anchors.clone(), CHILD_ACTIONS);
    let mut secondary = fixture.scope(22, anchors.clone(), CHILD_ACTIONS);
    secondary.expires_at = PublicationTime(190);
    let worker = fixture.scope(23, anchors, [CapabilityAction::ResultReturn]);
    secondary.child = Some(Box::new(GrantScope {
        expires_at: PublicationTime(180),
        ..worker
    }));
    root.child = Some(Box::new(secondary));

    let (mut root, _) = fixture.issue(root)?;
    let mut secondary = spawn(&mut root)?;
    let mut worker = spawn(&mut secondary)?;
    assert!(matches!(
        root.call(CapabilityCall::ChildResultGet, NOW)?,
        CapabilityReply::ChildResult { report: None }
    ));

    let progress = own_receipt(worker.call(submit(ReportStage::Progress, 3, None), NOW)?)?;
    assert!(
        matches!(secondary.call(CapabilityCall::ChildResultGet, NOW)?,
        CapabilityReply::ChildResult { report: Some(report) } if report.stage == ReportStage::Progress && report.sources.len() == 2)
    );
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    assert!(matches!(
        adopt_agent_result(&mut store, progress, fixture.private),
        Err(CapabilityError::ActionDenied)
    ));
    drop(store);
    assert!(matches!(
        secondary.call(submit(ReportStage::Completed, 4, Some(progress)), NOW),
        Err(CapabilityError::InvalidScope)
    ));

    let completed = own_receipt(worker.call(submit(ReportStage::Completed, 4, None), NOW)?)?;
    assert!(matches!(
        worker.call(submit(ReportStage::Progress, 4, None), NOW),
        Err(CapabilityError::RequestConflict)
    ));
    assert!(matches!(
        worker.call(submit(ReportStage::Progress, 5, None), NOW),
        Err(CapabilityError::ActionDenied)
    ));
    assert!(matches!(
        root.call(submit(ReportStage::Completed, 6, Some(completed)), NOW),
        Err(CapabilityError::ResourceDenied)
    ));
    let forwarded =
        own_receipt(secondary.call(submit(ReportStage::Completed, 7, Some(completed)), NOW)?)?;
    assert!(
        matches!(root.call(CapabilityCall::ChildResultGet, NOW)?, CapabilityReply::ChildResult { report: Some(report) }
        if report.stage == ReportStage::Completed && report.child_receipt.as_deref() == Some(&format!("{completed:032x}")))
    );
    let terminal = root.call(submit(ReportStage::Completed, 8, Some(forwarded)), NOW)?;
    assert!(matches!(
        terminal,
        CapabilityReply::Receipt {
            replayed: false,
            ..
        }
    ));
    assert!(matches!(
        root.call(submit(ReportStage::Completed, 8, Some(forwarded)), NOW)?,
        CapabilityReply::Receipt { replayed: true, .. }
    ));
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    revoke_capability(&mut store, worker.token.revocation())?;
    drop(store);
    assert!(matches!(
        root.call(CapabilityCall::ChildResultGet, NOW),
        Err(CapabilityError::Revoked)
    ));
    Ok(())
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
