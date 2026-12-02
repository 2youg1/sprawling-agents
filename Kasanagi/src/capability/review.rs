// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::{OptionalExtension, Row, Transaction, params};

use super::effects::{Destination, check_provenance_readers};
use super::grant::Source;
use super::*;
use crate::project_store::DraftId;

pub struct AgentOutput {
    pub receipt: String,
    pub receipt_id: u128,
    pub holder: AgentId,
    pub task: TaskId,
    pub sources: Vec<NoteAnchor>,
    pub body: String,
    pub stage: ReportStage,
    pub git_oid: Option<String>,
    pub child_receipt: Option<String>,
}

pub fn list_agent_discussion(
    store: &mut ProjectStore,
    anchor: NoteAnchor,
) -> Result<Vec<AgentOutput>, CapabilityError> {
    review(store, Some(anchor), None, false)
}

pub fn list_agent_results(store: &mut ProjectStore) -> Result<Vec<AgentOutput>, CapabilityError> {
    review(store, None, None, false)
}

pub fn list_agent_task_results(
    store: &mut ProjectStore,
    task: TaskId,
) -> Result<Vec<AgentOutput>, CapabilityError> {
    review(store, None, Some(task), false)
}

pub fn list_latest_agent_task_results(
    store: &mut ProjectStore,
    task: TaskId,
) -> Result<Vec<AgentOutput>, CapabilityError> {
    review(store, None, Some(task), true)
}

fn review(
    store: &mut ProjectStore,
    discussion: Option<NoteAnchor>,
    task: Option<TaskId>,
    latest: bool,
) -> Result<Vec<AgentOutput>, CapabilityError> {
    let (tx, authority, device) = store.capability_transaction()?;
    let reviewer = device.public_key();
    if !authority.is_verified_member(reviewer) {
        return Err(CapabilityError::Unauthorized);
    }
    let action = if let Some(anchor) = discussion {
        let readers = authority
            .readers_for(anchor)
            .map_err(|_| CapabilityError::ResourceDenied)?;
        if !readers.contains(&reviewer) {
            return Err(CapabilityError::Unauthorized);
        }
        CapabilityAction::DiscussionPost
    } else {
        CapabilityAction::ResultReturn
    };
    let effects = metadata(&tx, action, task, latest)?;
    if effects.is_empty() {
        return Ok(Vec::new());
    }
    let mut read_body = tx.prepare("SELECT body FROM capability_effects WHERE receipt=?1")?;
    let mut values = Vec::new();
    for effect in effects {
        let target: Destination = serde_json::from_slice(&effect.destination)?;
        let (stage, git_oid, child_receipt) = match target {
            Destination::Discussion { source }
                if discussion == Some(source.anchor.to_note(authority.project()))
                    && source.readers.contains(reviewer.as_bytes()) =>
            {
                (ReportStage::Completed, None, None)
            }
            Destination::Result {
                reviewer: target,
                stage,
                git_oid,
                child_receipt,
            } if discussion.is_none() && &target == reviewer.as_bytes() => {
                (stage, git_oid, child_receipt)
            }
            Destination::Discussion { .. }
            | Destination::Result { .. }
            | Destination::Draft { .. }
            | Destination::Child { .. } => continue,
        };
        let provenance: Vec<Source> = serde_json::from_slice(&effect.provenance)?;
        match check_provenance_readers(authority, &provenance, std::iter::once(&reviewer)) {
            Ok(()) => {}
            Err(CapabilityError::DisclosureDenied) => continue,
            Err(problem) => return Err(problem),
        }
        let body = read_body.query_row([effect.receipt], |row| row.get(0))?;
        let receipt = u128::from_be_bytes(effect.receipt);
        values.push(AgentOutput {
            receipt: format!("{receipt:032x}"),
            receipt_id: receipt,
            holder: AgentId(u128::from_be_bytes(effect.holder)),
            task: TaskId(u128::from_be_bytes(effect.task)),
            sources: provenance
                .into_iter()
                .map(|source| source.anchor.to_note(authority.project()))
                .collect(),
            body,
            stage,
            git_oid,
            child_receipt: child_receipt.map(|receipt| format!("{receipt:032x}")),
        });
    }
    Ok(values)
}

pub fn adopt_agent_result(
    store: &mut ProjectStore,
    receipt: u128,
    destination: NoteAnchor,
) -> Result<DraftId, CapabilityError> {
    let (tx, authority, device) = store.capability_transaction()?;
    let reviewer = device.public_key();
    if !authority.is_verified_member(reviewer) {
        return Err(CapabilityError::Unauthorized);
    }
    let readers = authority
        .readers_for(destination)
        .map_err(|_| CapabilityError::ResourceDenied)?;
    if !readers.contains(&reviewer) {
        return Err(CapabilityError::DisclosureDenied);
    }
    let id = receipt.to_be_bytes();
    let target: Vec<u8> = tx.query_row(
        "SELECT destination FROM capability_effects WHERE receipt=?1 AND action='result_return'",
        [id], |row| row.get(0),
    ).optional()?.ok_or(CapabilityError::ResourceDenied)?;
    let target: Destination = serde_json::from_slice(&target)?;
    match target {
        Destination::Result {
            reviewer: local,
            stage,
            ..
        } if &local == reviewer.as_bytes() => {
            if stage != ReportStage::Completed {
                return Err(CapabilityError::ActionDenied);
            }
        }
        Destination::Discussion { .. }
        | Destination::Result { .. }
        | Destination::Draft { .. }
        | Destination::Child { .. } => {
            return Err(CapabilityError::Unauthorized);
        }
    }
    check_linked_draft(&tx, authority, receipt, destination)?;
    let project = authority.project();
    let page = destination.page.0.to_be_bytes();
    let paragraph = destination.paragraph.0.to_be_bytes();
    let page_version = destination.page_version.as_stored().to_be_bytes();
    let paragraph_version = destination.paragraph_version.0.to_be_bytes();
    let inserted = tx.execute(
        "INSERT INTO drafts(id,page_id,paragraph_id,page_version,paragraph_version,body,revision,agent_origin)
         SELECT receipt,?2,?3,?4,?5,body,?6,receipt FROM capability_effects WHERE receipt=?1
         ON CONFLICT(id) DO NOTHING",
        params![id, page, paragraph, page_version, paragraph_version, 1_u64.to_be_bytes()],
    )?;
    if inserted == 1 {
        tx.commit()?;
    } else {
        let same_draft: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM drafts WHERE id=?1 AND agent_origin=?1
             AND page_id=?2 AND paragraph_id=?3 AND page_version=?4 AND paragraph_version=?5)",
            params![id, page, paragraph, page_version, paragraph_version],
            |row| row.get(0),
        )?;
        if !same_draft {
            return Err(CapabilityError::RequestConflict);
        }
    }
    Ok(DraftId::from_ids(project, receipt))
}

struct Metadata {
    receipt: [u8; 16],
    holder: [u8; 16],
    task: [u8; 16],
    destination: Vec<u8>,
    provenance: Vec<u8>,
}

fn metadata(
    tx: &Transaction<'_>,
    action: CapabilityAction,
    task: Option<TaskId>,
    latest: bool,
) -> Result<Vec<Metadata>, CapabilityError> {
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='capability_effects')",
        [],
        |row| row.get(0),
    )?;
    if !exists {
        return Ok(Vec::new());
    }
    let mut query = tx.prepare(
        "SELECT receipt,holder,task,destination,provenance FROM capability_effects
         WHERE action=?1 AND (?2 IS NULL OR task=?2)
           AND (?3=0 OR rowid IN (SELECT MAX(rowid) FROM capability_effects WHERE action=?1 AND task=?2 GROUP BY holder))
         ORDER BY rowid",
    )?;
    Ok(query
        .query_map(
            params![action.name(), task.map(|task| task.0.to_be_bytes()), latest],
            decode,
        )?
        .collect::<Result<_, _>>()?)
}

fn decode(row: &Row<'_>) -> rusqlite::Result<Metadata> {
    Ok(Metadata {
        receipt: row.get(0)?,
        holder: row.get(1)?,
        task: row.get(2)?,
        destination: row.get(3)?,
        provenance: row.get(4)?,
    })
}
