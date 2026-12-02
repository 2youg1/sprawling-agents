// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::{OptionalExtension, params};

use super::effects::{Destination, Submission, write};
use super::grant::{Authorization, LiveGrant, Source, read};
use super::*;

pub(super) fn record(
    auth: &Authorization<'_, '_>,
    grant: &LiveGrant,
    report: ResultReport,
    request: RequestKey,
) -> Result<CapabilityReply, CapabilityError> {
    check_report(auth, grant, &report)?;
    let destination = Destination::Result {
        reviewer: grant.scope.reviewer,
        stage: report.stage,
        git_oid: report.git_oid,
        child_receipt: report.child_receipt,
    };
    let receipt = write(
        auth.tx,
        grant,
        destination,
        Submission {
            key: request,
            body: &report.body,
        },
    )?;
    if !receipt.replayed && was_completed(auth, grant, receipt.id)? {
        return Err(CapabilityError::ActionDenied);
    }
    Ok(receipt.reply())
}

fn check_report(
    auth: &Authorization<'_, '_>,
    grant: &LiveGrant,
    report: &ResultReport,
) -> Result<(), CapabilityError> {
    if report.git_oid.is_some() && report.git_oid != grant.scope.git_oid {
        return Err(CapabilityError::GitNotApproved);
    }
    if grant
        .provenance
        .iter()
        .any(|source| !source.readers.contains(&grant.scope.reviewer))
    {
        return Err(CapabilityError::DisclosureDenied);
    }
    if let Some(receipt) = report.child_receipt {
        if !grant
            .scope
            .actions
            .contains(&CapabilityAction::ChildResultGet)
        {
            return Err(CapabilityError::ActionDenied);
        }
        let forwarded =
            child_result(auth, grant, Some(receipt))?.ok_or(CapabilityError::ResourceDenied)?;
        if report.stage != forwarded.stage {
            return Err(CapabilityError::InvalidScope);
        }
        if report.git_oid.is_some() && report.git_oid != forwarded.git_oid {
            return Err(CapabilityError::GitNotApproved);
        }
    } else if report.stage == ReportStage::Completed
        && grant
            .scope
            .actions
            .contains(&CapabilityAction::ChildResultGet)
    {
        return Err(CapabilityError::InvalidScope);
    }
    Ok(())
}

fn was_completed(
    auth: &Authorization<'_, '_>,
    grant: &LiveGrant,
    inserted: [u8; 16],
) -> Result<bool, CapabilityError> {
    let last: Option<Vec<u8>> = auth
        .tx
        .query_row(
            "SELECT destination FROM capability_effects
         WHERE digest=?1 AND action='result_return' AND receipt<>?2 ORDER BY rowid DESC LIMIT 1",
            params![grant.digest, inserted],
            |row| row.get(0),
        )
        .optional()?;
    let Some(last) = last else { return Ok(false) };
    let details: Destination = serde_json::from_slice(&last)?;
    Ok(matches!(
        details,
        Destination::Result {
            stage: ReportStage::Completed,
            ..
        }
    ))
}

pub(super) fn latest_child(
    auth: &Authorization<'_, '_>,
    grant: &LiveGrant,
) -> Result<CapabilityReply, CapabilityError> {
    let report = child_result(auth, grant, None)?
        .map(|receipt| receipt.release(auth))
        .transpose()?;
    Ok(CapabilityReply::ChildResult { report })
}

fn child_result(
    auth: &Authorization<'_, '_>,
    parent: &LiveGrant,
    wanted: Option<u128>,
) -> Result<Option<AdmittedReport>, CapabilityError> {
    let scope = &parent.scope;
    let child = scope.child.as_ref().ok_or(CapabilityError::ActionDenied)?;
    let row: Option<ChildRow> = auth.tx.query_row(
        "SELECT effect.receipt,effect.destination,effect.provenance,issuer.digest
         FROM capability_effects AS effect JOIN capabilities AS issuer ON issuer.digest=effect.digest
         WHERE issuer.parent=?1 AND effect.holder=?2 AND effect.task=?3
           AND effect.action='result_return' AND (?4 IS NULL OR effect.receipt=?4)
         ORDER BY effect.rowid DESC LIMIT 1",
        params![parent.digest, child.holder.to_be_bytes(), scope.task.to_be_bytes(), wanted.map(u128::to_be_bytes)],
        |row| Ok(ChildRow { id: row.get(0)?, destination: row.get(1)?, provenance: row.get(2)?, issuer: row.get(3)? }),
    ).optional()?;
    let Some(row) = row else { return Ok(None) };
    let record = read(auth, row.issuer)?;
    if record.parent != Some(parent.digest)
        || child.as_ref() != &record.scope
        || !scope.narrows(&record.scope)
    {
        return Err(CapabilityError::InvalidRecord);
    }
    let target: Destination = serde_json::from_slice(&row.destination)?;
    let Destination::Result {
        reviewer,
        stage,
        git_oid,
        child_receipt,
    } = target
    else {
        return Err(CapabilityError::InvalidRecord);
    };
    let provenance: Vec<Source> = serde_json::from_slice(&row.provenance)?;
    if provenance != parent.provenance || (git_oid.is_some() && git_oid != record.scope.git_oid) {
        return Err(CapabilityError::InvalidRecord);
    }
    if reviewer != scope.reviewer
        || provenance
            .iter()
            .any(|source| !scope.sources.contains(source))
    {
        return Err(CapabilityError::DisclosureDenied);
    }
    if let Some(forwarded) = child_receipt {
        let child_grant = LiveGrant {
            digest: row.issuer,
            scope: record.scope,
            provenance: provenance.clone(),
        };
        let nested = child_result(auth, &child_grant, Some(forwarded))?
            .ok_or(CapabilityError::InvalidRecord)?;
        if stage != nested.stage || (git_oid.is_some() && git_oid != nested.git_oid) {
            return Err(CapabilityError::InvalidRecord);
        }
    }
    Ok(Some(AdmittedReport {
        id: row.id,
        holder: child.holder,
        task: scope.task,
        stage,
        git_oid,
        child_receipt,
        provenance,
    }))
}

struct ChildRow {
    id: [u8; 16],
    destination: Vec<u8>,
    provenance: Vec<u8>,
    issuer: [u8; 32],
}

struct AdmittedReport {
    id: [u8; 16],
    holder: u128,
    task: u128,
    stage: ReportStage,
    git_oid: Option<String>,
    child_receipt: Option<u128>,
    provenance: Vec<Source>,
}

impl AdmittedReport {
    fn release(self, auth: &Authorization<'_, '_>) -> Result<ChildReport, CapabilityError> {
        let body = auth.tx.query_row(
            "SELECT body FROM capability_effects WHERE receipt=?1",
            [self.id],
            |row| row.get(0),
        )?;
        Ok(ChildReport {
            receipt: format!("{:032x}", u128::from_be_bytes(self.id)),
            holder: format!("{:032x}", self.holder),
            task: format!("{:032x}", self.task),
            stage: self.stage,
            git_oid: self.git_oid,
            child_receipt: self.child_receipt.map(|receipt| format!("{receipt:032x}")),
            sources: self
                .provenance
                .into_iter()
                .map(|source| ReportedSource {
                    page_id: format!("{:032x}", source.anchor.page),
                    page_version: format!("{:016x}", source.anchor.page_version),
                    paragraph_id: format!("{:032x}", source.anchor.paragraph),
                    revision: format!("{:016x}", source.anchor.revision),
                })
                .collect(),
            body,
        })
    }
}
