// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;

use aws_lc_rs::rand;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use zeroize::Zeroizing;

use super::grant::{Anchor, Authorization, LiveGrant, Source, authorize, insert};
use super::*;
use crate::publication::PublicationAuthority;

const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Deserialize, Serialize)]
pub(super) enum Destination {
    Draft {
        anchor: Anchor,
        reviewer: [u8; 32],
    },
    Discussion {
        source: Source,
    },
    Child {
        holder: u128,
    },
    Result {
        reviewer: [u8; 32],
        #[serde(default)]
        stage: ReportStage,
        #[serde(default)]
        git_oid: Option<String>,
        #[serde(default)]
        child_receipt: Option<u128>,
    },
}

impl Destination {
    fn action(&self) -> CapabilityAction {
        match self {
            Self::Draft { .. } => CapabilityAction::DraftCreate,
            Self::Discussion { .. } => CapabilityAction::DiscussionPost,
            Self::Child { .. } => CapabilityAction::TaskDelegate,
            Self::Result { .. } => CapabilityAction::ResultReturn,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Submission<'a> {
    pub(super) key: RequestKey,
    pub(super) body: &'a str,
}

pub(super) struct Receipt {
    pub(super) id: [u8; 16],
    pub(super) replayed: bool,
}

impl Receipt {
    pub(super) fn reply(self) -> CapabilityReply {
        CapabilityReply::Receipt {
            receipt: format!("{:032x}", u128::from_be_bytes(self.id)),
            replayed: self.replayed,
        }
    }
}

pub(super) fn call(
    store: &mut ProjectStore,
    token: &CapabilityToken,
    call: CapabilityCall,
    now: PublicationTime,
) -> Result<CapabilityReply, CapabilityError> {
    let instance = store.capability_instance();
    let (tx, authority, device) = store.capability_transaction()?;
    let auth = Authorization {
        tx: &tx,
        authority,
        device,
        instance,
        now,
    };
    let grant = authorize(&auth, token)?;
    let action = call.action();
    if !grant.scope.actions.contains(&action) {
        return Err(CapabilityError::ActionDenied);
    }
    let reply = match call {
        CapabilityCall::PlanList => return plan_list(&tx, &grant),
        CapabilityCall::ParagraphGet { source } => {
            return paragraph_get(&tx, grant.scope.source(source)?);
        }
        CapabilityCall::DraftCreate {
            source,
            body,
            request,
        } => create_draft(
            &auth,
            &grant,
            source,
            Submission {
                key: request,
                body: &body,
            },
        )?
        .reply(),
        CapabilityCall::DiscussionPost { body, request } => {
            let source = grant
                .scope
                .discussion
                .as_ref()
                .ok_or(CapabilityError::ActionDenied)?;
            check_readers(&grant, &source.readers)?;
            write(
                &tx,
                &grant,
                Destination::Discussion {
                    source: source.clone(),
                },
                Submission {
                    key: request,
                    body: &body,
                },
            )?
            .reply()
        }
        CapabilityCall::TaskDelegate { request } => delegate(&auth, &grant, request)?.reply(),
        CapabilityCall::ResultReturn { body, request } => reports::record(
            &auth,
            &grant,
            ResultReport {
                body,
                stage: ReportStage::Completed,
                git_oid: None,
                child_receipt: None,
            },
            request,
        )?,
        CapabilityCall::ReportReturn { report, request } => {
            reports::record(&auth, &grant, report, request)?
        }
        CapabilityCall::ChildResultGet => return reports::latest_child(&auth, &grant),
    };
    if !matches!(&reply, CapabilityReply::Receipt { replayed: true, .. }) {
        tx.commit()?;
    }
    Ok(reply)
}

fn create_draft(
    auth: &Authorization<'_, '_>,
    grant: &LiveGrant,
    requested: ResourceSelector,
    submission: Submission<'_>,
) -> Result<Receipt, CapabilityError> {
    if auth.device.public_key().as_bytes() != &grant.scope.reviewer {
        return Err(CapabilityError::DisclosureDenied);
    }
    let source = grant.scope.source(requested)?;
    check_readers(grant, &source.readers)?;
    let anchor = source.anchor;
    let destination = Destination::Draft {
        anchor,
        reviewer: grant.scope.reviewer,
    };
    let receipt = write(auth.tx, grant, destination, submission)?;
    if !receipt.replayed {
        auth.tx.execute(
            "INSERT INTO drafts(id,page_id,paragraph_id,page_version,paragraph_version,body,revision,agent_origin)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?1)",
            params![receipt.id, anchor.page.to_be_bytes(), anchor.paragraph.to_be_bytes(),
                anchor.page_version.to_be_bytes(), anchor.revision.to_be_bytes(), submission.body, 1_u64.to_be_bytes()],
        )?;
    }
    Ok(receipt)
}

pub(crate) fn check_linked_draft(
    db: &Connection,
    authority: &PublicationAuthority,
    receipt: u128,
    destination: NoteAnchor,
) -> Result<(), CapabilityError> {
    let readers = authority
        .readers_for(destination)
        .map_err(|_| CapabilityError::DisclosureDenied)?;
    let stored: Vec<u8> = db.query_row(
        "SELECT provenance FROM capability_effects WHERE receipt=?1 AND action IN ('draft_create','result_return')",
        [receipt.to_be_bytes()],
        |row| row.get(0),
    )?;
    let provenance: Vec<Source> = serde_json::from_slice(&stored)?;
    check_provenance_readers(authority, &provenance, readers.iter())
}

pub(super) fn check_provenance_readers<'reader>(
    authority: &PublicationAuthority,
    provenance: &[Source],
    readers: impl Clone + IntoIterator<Item = &'reader ProjectPublicKey>,
) -> Result<(), CapabilityError> {
    for source in provenance {
        let available = authority
            .readers_for(source.anchor.to_note(authority.project()))
            .map_err(|_| CapabilityError::DisclosureDenied)?;
        if readers.clone().into_iter().any(|reader| {
            !available.contains(reader) || !source.readers.contains(reader.as_bytes())
        }) {
            return Err(CapabilityError::DisclosureDenied);
        }
    }
    Ok(())
}

fn plan_list(tx: &Transaction<'_>, grant: &LiveGrant) -> Result<CapabilityReply, CapabilityError> {
    let mut plans = BTreeMap::new();
    let mut read = tx.prepare("SELECT plans.id, plans.title FROM plans JOIN pages ON pages.plan_id=plans.id WHERE pages.id=?1")?;
    for source in &grant.scope.sources {
        let Anchor {
            page,
            paragraph,
            revision,
            ..
        } = source.anchor;
        let (id, title): ([u8; 16], String) =
            read.query_row([page.to_be_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let id = u128::from_be_bytes(id);
        let plan = plans.entry(id).or_insert_with(|| PlanSummary {
            id: format!("{id:032x}"),
            title,
            sources: Vec::new(),
        });
        plan.sources.push(GrantedParagraph {
            page_id: format!("{page:032x}"),
            paragraph_id: format!("{paragraph:032x}"),
            revision: format!("{revision:016x}"),
        });
    }
    let items = plans.into_values().collect();
    Ok(CapabilityReply::Plans {
        items,
        next_cursor: None,
    })
}

fn paragraph_get(
    tx: &Transaction<'_>,
    source: &Source,
) -> Result<CapabilityReply, CapabilityError> {
    let anchor = source.anchor;
    let body = tx.query_row(
        "SELECT body FROM paragraphs WHERE page_id=?1 AND id=?2 AND revision=?3",
        params![
            anchor.page.to_be_bytes(),
            anchor.paragraph.to_be_bytes(),
            anchor.revision.to_be_bytes()
        ],
        |row| row.get(0),
    )?;
    Ok(CapabilityReply::Paragraph {
        page_id: format!("{:032x}", anchor.page),
        paragraph_id: format!("{:032x}", anchor.paragraph),
        revision: format!("{:016x}", anchor.revision),
        body,
    })
}

fn check_readers<'reader>(
    grant: &LiveGrant,
    readers: impl IntoIterator<Item = &'reader [u8; 32]>,
) -> Result<(), CapabilityError> {
    for reader in readers {
        if grant
            .provenance
            .iter()
            .any(|source| !source.readers.contains(reader))
        {
            return Err(CapabilityError::DisclosureDenied);
        }
    }
    Ok(())
}

pub(super) fn write(
    tx: &Transaction<'_>,
    grant: &LiveGrant,
    destination: Destination,
    submission: Submission<'_>,
) -> Result<Receipt, CapabilityError> {
    let Submission { key, body } = submission;
    if body.len() > MAX_BODY_BYTES {
        return Err(CapabilityError::BodyTooLarge);
    }
    let action = destination.action();
    let destination = serde_json::to_vec(&destination)?;
    let fingerprint = effect_fingerprint(grant, action, &destination, body);
    let holder = grant.scope.holder.to_be_bytes();
    let request = key.0.to_be_bytes();
    let prior: Option<([u8; 16], [u8; 32])> = tx
        .query_row(
            "SELECT receipt,fingerprint FROM capability_effects WHERE holder=?1 AND request=?2",
            params![holder, request],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((id, existing)) = prior {
        if existing != fingerprint {
            return Err(CapabilityError::RequestConflict);
        }
        return Ok(Receipt { id, replayed: true });
    }
    let mut id = [0_u8; 16];
    rand::fill(&mut id).map_err(|_| CapabilityError::CredentialGeneration)?;
    let provenance = serde_json::to_vec(&grant.provenance)?;
    tx.execute(
        "INSERT INTO capability_effects(receipt,holder,request,digest,task,action,destination,provenance,fingerprint,body) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![id, holder, request, grant.digest, grant.scope.task.to_be_bytes(), action.name(), destination, provenance, fingerprint, body],
    )?;
    Ok(Receipt {
        id,
        replayed: false,
    })
}

fn effect_fingerprint(
    grant: &LiveGrant,
    action: CapabilityAction,
    destination: &[u8],
    body: &str,
) -> [u8; 32] {
    let destination_digest = blake3::hash(destination);
    let mut hash = blake3::Hasher::new_derive_key("Kasanagi Project agent write v1");
    hash.update(&grant.digest)
        .update(&grant.scope.task.to_be_bytes())
        .update(action.name().as_bytes())
        .update(b"\0");
    hash.update(destination_digest.as_bytes())
        .update(body.as_bytes());
    *hash.finalize().as_bytes()
}

fn delegate(
    auth: &Authorization<'_, '_>,
    grant: &LiveGrant,
    request: RequestKey,
) -> Result<Receipt, CapabilityError> {
    let tx = auth.tx;
    let child = grant
        .scope
        .child
        .as_deref()
        .ok_or(CapabilityError::ActionDenied)?;
    let destination = Destination::Child {
        holder: child.holder,
    };
    let receipt = write(
        tx,
        grant,
        destination,
        Submission {
            key: request,
            body: "",
        },
    )?;
    if receipt.replayed {
        return Ok(receipt);
    }
    if auth.now.0 >= child.expires_at {
        return Err(CapabilityError::Expired);
    }
    let spent = tx
        .query_row(
            "SELECT 1 FROM capabilities WHERE parent=?1",
            [grant.digest],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    if spent.is_some() {
        return Err(CapabilityError::ActionDenied);
    }
    let token = CapabilityToken::mint(auth.authority.project(), auth.instance)?;
    insert(auth, &token, Some(grant.digest), child.clone())?;
    tx.execute(
        "INSERT INTO capability_launches(receipt,parent,secret) VALUES(?1,?2,?3)",
        params![receipt.id, grant.digest, token.secret.as_slice()],
    )?;
    Ok(receipt)
}

pub(super) struct PendingChild {
    pub(super) receipt: u128,
    pub(super) task: TaskId,
    pub(super) holder: AgentId,
    pub(super) token: CapabilityToken,
}

pub(super) fn take_child(
    store: &mut ProjectStore,
    token: &CapabilityToken,
    receipt: Option<u128>,
    now: PublicationTime,
) -> Result<Option<PendingChild>, CapabilityError> {
    let instance = store.capability_instance();
    let (tx, authority, device) = store.capability_transaction()?;
    let auth = Authorization {
        tx: &tx,
        authority,
        device,
        instance,
        now,
    };
    let grant = authorize(&auth, token)?;
    if !grant
        .scope
        .actions
        .contains(&CapabilityAction::TaskDelegate)
    {
        return Err(CapabilityError::ActionDenied);
    }
    let pending: Option<([u8; 16], [u8; 32])> = tx
        .query_row(
            "SELECT receipt,secret FROM capability_launches WHERE parent=?1 AND (?2 IS NULL OR receipt=?2)",
            params![grant.digest, receipt.map(u128::to_be_bytes)],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((id, secret)) = pending else {
        return Ok(None);
    };
    let child = CapabilityToken {
        project: token.project,
        instance,
        secret: Zeroizing::new(secret),
    };
    let child_scope = authorize(&auth, &child)?.scope;
    tx.execute("DELETE FROM capability_launches WHERE receipt=?1", [id])?;
    tx.commit()?;
    Ok(Some(PendingChild {
        receipt: u128::from_be_bytes(id),
        task: TaskId(child_scope.task),
        holder: AgentId(child_scope.holder),
        token: child,
    }))
}
