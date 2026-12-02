// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::cmp::Ordering;
use std::collections::BTreeSet;

use openmls::prelude::{ProcessedMessageContent, Sender};
use rusqlite::{Connection, OptionalExtension, params};
use zeroize::Zeroizing;

use crate::identity::ProjectPublicKey;
use crate::project_store::{PageRef, ProjectStore};
use crate::publication::{
    NoteAnchor, PageId, PageVersion, ParagraphId, ParagraphVersion, PublicationAuthority,
    RequestKey,
};

use super::attachment::{AttachmentContext, read_attachment};
use super::checkpoint::{GroupFreshness, check_current, require_current};
use super::{DeviceSigner, GroupError, GroupNote, GroupRef, WireEnvelope, load_group, to_wire};

use super::note_wire::{decode_note, encode_note};
use super::storage::{GroupState, group_members, open_provider, save_provider};

impl ProjectStore {
    pub fn stage_group_note(
        &mut self,
        route: GroupRef,
        request: RequestKey,
        freshness: &mut GroupFreshness,
    ) -> Result<(), GroupError> {
        let result = self.stage_note(route, request, None, freshness);
        freshness.spend();
        result
    }

    pub fn send_page_note(
        &mut self,
        page: PageRef,
        request: RequestKey,
        freshness: &mut GroupFreshness,
        relay: &mut dyn FnMut(&WireEnvelope) -> Result<(), GroupError>,
    ) -> Result<(), GroupError> {
        let route = self.group_for_page(page)?.ok_or(GroupError::Held)?;
        if let Err(error) = self.stage_note(route, request, Some(page.page_id()), freshness) {
            freshness.spend();
            return Err(error);
        }
        self.dispatch_group_note(route, request, freshness, relay)
    }

    fn stage_note(
        &mut self,
        route: GroupRef,
        request: RequestKey,
        page: Option<PageId>,
        freshness: &GroupFreshness,
    ) -> Result<(), GroupError> {
        self.check_group_project(route)?;
        let (tx, authority, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let mut group = load_group(&provider, route)?;
        let state = GroupState {
            route,
            group: &group,
        };
        let note = approved_note(
            &tx,
            authority,
            state,
            StoredNote {
                request,
                author: device.public_key(),
            },
        )?;
        if page.is_some_and(|page_id| page_id != note.anchor.page) {
            return Err(GroupError::Held);
        }
        check_witness(authority, freshness)?;
        check_current(state, device, freshness)?;
        let current = group.epoch().as_u64().to_be_bytes();
        let policy = authority.policy_checkpoint().to_be_bytes();
        if let Some(prior) = read_pending(&tx, route, request)? {
            if prior.epoch != current || prior.policy != policy {
                return Err(GroupError::Held);
            }
            return Ok(());
        }
        group.set_aad(request.0.to_be_bytes().to_vec());
        let file = read_attachment(&tx, request)?;
        let payload = Zeroizing::new(encode_note(&note, file.as_ref())?);
        let message = group
            .create_message(&provider, &DeviceSigner(device), &payload)
            .map_err(|_| GroupError::Mls)?;
        tx.execute("INSERT INTO group_outbox (group_id, request, epoch, policy, bytes) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![route.id, request.0.to_be_bytes(), current, policy, to_wire(&message)?])?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(())
    }

    pub fn dispatch_group_note(
        &mut self,
        route: GroupRef,
        request: RequestKey,
        freshness: &mut GroupFreshness,
        relay: &mut dyn FnMut(&WireEnvelope) -> Result<(), GroupError>,
    ) -> Result<(), GroupError> {
        self.check_group_project(route)?;
        let (tx, authority, device) = self.capability_transaction()?;
        let pending = read_pending(&tx, route, request)?.ok_or(GroupError::Held)?;
        if pending.delivered {
            return Ok(());
        }
        check_witness(authority, freshness)?;
        let provider = open_provider(&tx)?;
        let group = load_group(&provider, route)?;
        if pending.epoch != group.epoch().as_u64().to_be_bytes()
            || pending.policy != authority.policy_checkpoint().to_be_bytes()
        {
            return Err(GroupError::Held);
        }
        let state = GroupState {
            route,
            group: &group,
        };
        approved_note(
            &tx,
            authority,
            state,
            StoredNote {
                request,
                author: device.public_key(),
            },
        )?;
        require_current(
            GroupState {
                route,
                group: &group,
            },
            device,
            freshness,
        )?;
        relay(&WireEnvelope::from_ciphertext(
            route,
            request,
            pending.bytes,
        )?)?;
        tx.execute(
            "UPDATE group_outbox SET delivered=1 WHERE group_id=?1 AND request=?2",
            params![route.id, request.0.to_be_bytes()],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn receive_group_note(
        &mut self,
        envelope: &WireEnvelope,
        freshness: &mut GroupFreshness,
    ) -> Result<Option<GroupNote>, GroupError> {
        self.receive_group_note_at(envelope, None, freshness)
    }

    pub fn receive_page_group_note(
        &mut self,
        page: PageRef,
        envelope: &WireEnvelope,
        freshness: &mut GroupFreshness,
    ) -> Result<Option<GroupNote>, GroupError> {
        if page != PageRef::from_ids(self.project(), page.page_id()) {
            return Err(GroupError::WrongProject);
        }
        self.receive_group_note_at(envelope, Some(page.page_id()), freshness)
    }

    fn receive_group_note_at(
        &mut self,
        envelope: &WireEnvelope,
        page: Option<PageId>,
        freshness: &mut GroupFreshness,
    ) -> Result<Option<GroupNote>, GroupError> {
        let route = envelope.group();
        let request = envelope.request();
        self.check_group_project(route)?;
        let protocol = envelope.application()?;
        let (tx, authority, device) = self.capability_transaction()?;
        check_witness(authority, freshness)?;
        let provider = open_provider(&tx)?;
        let mut group = load_group(&provider, route)?;
        if let Some(page) = page {
            check_group_page(
                &tx,
                authority,
                GroupState {
                    route,
                    group: &group,
                },
                page,
            )?;
        }
        require_current(
            GroupState {
                route,
                group: &group,
            },
            device,
            freshness,
        )?;
        let known: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM group_inbox WHERE group_id=?1 AND request=?2 AND bytes=?3
             UNION ALL SELECT 1 FROM group_outbox WHERE group_id=?1 AND request=?2 AND bytes=?3)",
            params![route.id, request.0.to_be_bytes(), envelope.ciphertext()],
            |row| row.get(0),
        )?;
        if known {
            return Ok(None);
        }
        match protocol.epoch().cmp(&group.epoch()) {
            Ordering::Less => return Err(GroupError::ObsoleteEpoch),
            Ordering::Greater => return Err(GroupError::FutureEpoch),
            Ordering::Equal => {}
        }
        let plaintext = group
            .process_message(&provider, protocol)
            .map_err(|_| GroupError::InvalidWire)?;
        if plaintext.aad() != request.0.to_be_bytes() {
            return Err(GroupError::InvalidWire);
        }
        let Sender::Member(index) = plaintext.sender() else {
            return Err(GroupError::UnverifiedMember);
        };
        let member = group
            .members()
            .find(|member| member.index == *index)
            .ok_or(GroupError::UnverifiedMember)?;
        let key_bytes: [u8; 32] = member
            .signature_key
            .try_into()
            .map_err(|_| GroupError::UnverifiedMember)?;
        let author = ProjectPublicKey::from_stored_bytes(route.project, key_bytes);
        if plaintext.credential().serialized_content() != key_bytes
            || !authority.is_verified_member(author)
        {
            return Err(GroupError::UnverifiedMember);
        }
        let ProcessedMessageContent::ApplicationMessage(message) = plaintext.into_content() else {
            return Err(GroupError::InvalidWire);
        };
        let body = message.into_bytes();
        let (note, attachment) = decode_note(route.project, author, request, &body)?;
        if let Some(attachment) = attachment {
            drop(Zeroizing::new(attachment.open(AttachmentContext {
                project: route.project,
                request,
            })?));
        }
        let wrote = tx.execute(
            "INSERT OR IGNORE INTO group_inbox VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                route.id,
                key_bytes,
                request.0.to_be_bytes(),
                envelope.ciphertext(),
                body
            ],
        )?;
        if wrote != 1 {
            return Err(GroupError::RequestConflict);
        }
        if let Some(page) = page {
            tx.execute(
                "INSERT INTO group_inbox_pages(page, group_id, author, request) VALUES (?1, ?2, ?3, ?4)",
                params![page.0.to_be_bytes(), route.id, key_bytes, request.0.to_be_bytes()],
            )?;
        }
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(Some(note))
    }

    pub fn cached_group_note(
        &self,
        route: GroupRef,
        author: ProjectPublicKey,
        request: RequestKey,
    ) -> Result<Option<GroupNote>, GroupError> {
        self.check_group_project(route)?;
        if route.project != author.project() {
            return Err(GroupError::WrongProject);
        }
        let stored = cached_payload(self.cache_connection()?, route, author, request)?;
        stored
            .map(|body| decode_note(route.project, author, request, &body).map(|(note, _)| note))
            .transpose()
    }
}

pub(super) fn check_witness(
    authority: &PublicationAuthority,
    freshness: &GroupFreshness,
) -> Result<(), GroupError> {
    if !authority.is_verified_member(freshness.witness) {
        return Err(GroupError::StaleCheckpoint);
    }
    Ok(())
}

pub(super) fn check_group_page(
    db: &Connection,
    authority: &PublicationAuthority,
    state: GroupState<'_>,
    page: PageId,
) -> Result<(), GroupError> {
    let GroupState { route, group } = state;
    let related: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM group_pages WHERE page_id=?1 AND group_id=?2)",
        params![page.0.to_be_bytes(), route.id],
        |row| row.get(0),
    )?;
    let current_readers = authority.page_readers(page).map_err(|_| GroupError::Held)?;
    if !related || *current_readers != group_members(group, route.project)? {
        return Err(GroupError::Held);
    }
    Ok(())
}

pub(super) fn cached_payload(
    db: &Connection,
    group: GroupRef,
    author: ProjectPublicKey,
    request: RequestKey,
) -> Result<Option<Vec<u8>>, GroupError> {
    Ok(db
        .query_row(
            "SELECT body FROM group_inbox WHERE group_id=?1 AND author=?2 AND request=?3",
            params![group.id, author.as_bytes(), request.0.to_be_bytes()],
            |row| row.get(0),
        )
        .optional()?)
}

struct StoredNote {
    request: RequestKey,
    author: ProjectPublicKey,
}

fn approved_note(
    db: &Connection,
    authority: &PublicationAuthority,
    state: GroupState<'_>,
    locator: StoredNote,
) -> Result<GroupNote, GroupError> {
    let StoredNote { request, author } = locator;
    let GroupState { route, group } = state;
    let (mut note, agent_receipt) = db
        .query_row(
            "SELECT n.page_id, n.page_version, n.paragraph_id, n.paragraph_version, n.body, n.agent_origin
         FROM notes AS n JOIN held_outbox AS h ON h.note_id=n.id WHERE n.id=?1 AND n.author=?2",
            params![request.0.to_be_bytes(), author.as_bytes()],
            |row| {
                let agent_receipt: Option<[u8; 16]> = row.get(5)?;
                Ok((GroupNote {
                    author,
                    request,
                    anchor: NoteAnchor {
                        project: route.project,
                        page: PageId(u128::from_be_bytes(row.get(0)?)),
                        page_version: PageVersion::from_stored(u64::from_be_bytes(row.get(1)?)),
                        paragraph: ParagraphId(u128::from_be_bytes(row.get(2)?)),
                        paragraph_version: ParagraphVersion(u64::from_be_bytes(row.get(3)?)),
                    },
                    body: row.get(4)?,
                    agent_assisted: agent_receipt.is_some(),
                    attachment: None,
                    original_passage: None,
                }, agent_receipt))
            },
        )
        .optional()?
        .ok_or(GroupError::Held)?;
    let policy_readers = authority
        .readers_for(note.anchor)
        .map_err(|_| GroupError::Held)?;
    let mut query = db.prepare("SELECT reader FROM note_readers WHERE note_id=?1")?;
    let signed_readers: BTreeSet<_> = query
        .query_map([request.0.to_be_bytes()], |row| {
            Ok(ProjectPublicKey::from_stored_bytes(
                route.project,
                row.get(0)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let actual_readers = group_members(group, route.project)?;
    if *policy_readers != signed_readers || signed_readers != actual_readers {
        return Err(GroupError::Held);
    }
    if let Some(receipt) = agent_receipt {
        crate::capability::check_linked_draft(
            db,
            authority,
            u128::from_be_bytes(receipt),
            note.anchor,
        )
        .map_err(|_| GroupError::Held)?;
    }
    note.original_passage = crate::project_store::read_passage(db, request, note.anchor)?;
    Ok(note)
}

struct Pending {
    epoch: [u8; 8],
    policy: [u8; 8],
    bytes: Vec<u8>,
    delivered: bool,
}

fn read_pending(
    db: &Connection,
    group: GroupRef,
    request: RequestKey,
) -> Result<Option<Pending>, GroupError> {
    let prior = db
        .query_row(
            "SELECT group_id, epoch, policy, bytes, delivered FROM group_outbox WHERE request=?1",
            [request.0.to_be_bytes()],
            |row| {
                Ok((
                    row.get::<_, [u8; 16]>(0)?,
                    Pending {
                        epoch: row.get(1)?,
                        policy: row.get(2)?,
                        bytes: row.get(3)?,
                        delivered: row.get(4)?,
                    },
                ))
            },
        )
        .optional()?;
    match prior {
        None => Ok(None),
        Some((previous_group, pending)) if previous_group == group.id => Ok(Some(pending)),
        Some(_) => Err(GroupError::RequestConflict),
    }
}
