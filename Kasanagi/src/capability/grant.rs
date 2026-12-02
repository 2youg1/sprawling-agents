// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;

use aws_lc_rs::rand;
use rusqlite::{OptionalExtension, Transaction, params};
use zeroize::Zeroizing;

use super::*;
use crate::identity::ProjectDeviceKey;
use crate::project_store::RepositoryError;
use crate::publication::{PageVersion, PublicationAuthority};

const MAX_DEPTH: usize = 8;
const MAX_SOURCES: usize = 256;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS capabilities(
    digest BLOB PRIMARY KEY CHECK(length(digest) = 32),
    holder BLOB UNIQUE NOT NULL CHECK(length(holder) = 16),
    scope BLOB NOT NULL,
    signature BLOB NOT NULL CHECK(length(signature) = 64),
    parent BLOB UNIQUE REFERENCES capabilities(digest),
    revoked INTEGER NOT NULL DEFAULT 0 CHECK(revoked IN (0, 1))
) STRICT;
CREATE TABLE IF NOT EXISTS capability_effects(
    receipt BLOB PRIMARY KEY CHECK(length(receipt) = 16),
    holder BLOB NOT NULL CHECK(length(holder) = 16),
    request BLOB NOT NULL CHECK(length(request) = 16),
    digest BLOB NOT NULL REFERENCES capabilities(digest),
    task BLOB NOT NULL CHECK(length(task) = 16),
    action TEXT NOT NULL,
    destination BLOB NOT NULL,
    provenance BLOB NOT NULL,
    fingerprint BLOB NOT NULL CHECK(length(fingerprint) = 32),
    body TEXT NOT NULL,
    UNIQUE(holder, request)
) STRICT;
CREATE INDEX IF NOT EXISTS capability_effect_review ON capability_effects(action,task,holder);
CREATE TABLE IF NOT EXISTS capability_launches(
    receipt BLOB PRIMARY KEY REFERENCES capability_effects(receipt),
    parent BLOB NOT NULL REFERENCES capabilities(digest),
    secret BLOB NOT NULL CHECK(length(secret) = 32)
) STRICT;
";

type Digest = [u8; 32];

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct Anchor {
    pub(super) page: u128,
    pub(super) page_version: u64,
    pub(super) paragraph: u128,
    pub(super) revision: u64,
}

impl Anchor {
    fn from_note(anchor: NoteAnchor) -> Self {
        Self {
            page: anchor.page.0,
            page_version: anchor.page_version.as_stored(),
            paragraph: anchor.paragraph.0,
            revision: anchor.paragraph_version.0,
        }
    }

    pub(super) fn to_note(self, project: ProjectId) -> NoteAnchor {
        NoteAnchor {
            project,
            page: PageId(self.page),
            page_version: PageVersion::from_stored(self.page_version),
            paragraph: ParagraphId(self.paragraph),
            paragraph_version: ParagraphVersion(self.revision),
        }
    }

    pub(super) fn matches(self, selector: ResourceSelector) -> bool {
        self.page == selector.page.0
            && self.paragraph == selector.paragraph.0
            && self.revision == selector.revision.0
    }
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Source {
    pub(super) anchor: Anchor,
    pub(super) readers: BTreeSet<Digest>,
}

impl Source {
    fn prepare(
        authority: &PublicationAuthority,
        anchor: NoteAnchor,
    ) -> Result<Self, CapabilityError> {
        let readers = authority
            .readers_for(anchor)
            .map_err(|_| CapabilityError::ResourceDenied)?;
        Ok(Self {
            anchor: Anchor::from_note(anchor),
            readers: readers.iter().map(|key| *key.as_bytes()).collect(),
        })
    }
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Scope {
    pub(super) holder: u128,
    pub(super) task: u128,
    pub(super) reviewer: Digest,
    pub(super) sources: Vec<Source>,
    pub(super) actions: BTreeSet<CapabilityAction>,
    pub(super) discussion: Option<Source>,
    pub(super) child: Option<Box<Scope>>,
    pub(super) expires_at: u64,
    #[serde(default)]
    pub(super) git_oid: Option<String>,
}

impl Scope {
    fn prepare(
        auth: &Authorization<'_, '_>,
        scope: GrantScope,
        remaining: usize,
        snapshots: &BTreeMap<Anchor, String>,
    ) -> Result<Self, CapabilityError> {
        let authority = auth.authority;
        let issuer = auth.device.public_key();
        if remaining == 0 || scope.sources.len() > MAX_SOURCES || scope.actions.is_empty() {
            return Err(CapabilityError::InvalidScope);
        }
        if auth.now >= scope.expires_at {
            return Err(CapabilityError::Expired);
        }
        if issuer != scope.reviewer || !authority.is_verified_member(issuer) {
            return Err(CapabilityError::Unauthorized);
        }
        if scope.actions.contains(&CapabilityAction::DiscussionPost) != scope.discussion.is_some()
            || scope.actions.contains(&CapabilityAction::TaskDelegate) != scope.child.is_some()
            || (scope.actions.contains(&CapabilityAction::ChildResultGet) && scope.child.is_none())
        {
            return Err(CapabilityError::InvalidScope);
        }
        let mut sources = Vec::with_capacity(scope.sources.len());
        for anchor in scope.sources {
            let source = Source::prepare(authority, anchor)?;
            if !source.readers.contains(issuer.as_bytes()) {
                return Err(CapabilityError::Unauthorized);
            }
            sources.push(source);
        }
        sources.sort_by_key(|source| source.anchor);
        sources.dedup_by_key(|source| source.anchor);
        let approved: BTreeSet<_> = sources
            .iter()
            .filter_map(|source| snapshots.get(&source.anchor))
            .collect();
        if approved.len() > 1 {
            return Err(CapabilityError::GitNotApproved);
        }
        let git_oid = approved.first().map(|commit| (*commit).clone());
        let discussion = scope
            .discussion
            .map(|anchor| Source::prepare(authority, anchor))
            .transpose()?;
        if discussion
            .as_ref()
            .is_some_and(|target| !target.readers.contains(issuer.as_bytes()))
        {
            return Err(CapabilityError::Unauthorized);
        }
        let child = scope
            .child
            .map(|child| {
                let next = remaining
                    .checked_sub(1)
                    .ok_or(CapabilityError::InvalidScope)?;
                Self::prepare(auth, *child, next, snapshots).map(Box::new)
            })
            .transpose()?;
        let prepared = Self {
            holder: scope.holder.0,
            task: scope.task.0,
            reviewer: *scope.reviewer.as_bytes(),
            sources,
            actions: scope.actions,
            discussion,
            child,
            expires_at: scope.expires_at.0,
            git_oid,
        };
        if prepared
            .child
            .as_ref()
            .is_some_and(|child| !prepared.narrows(child))
        {
            return Err(CapabilityError::InvalidScope);
        }
        Ok(prepared)
    }

    pub(super) fn narrows(&self, child: &Self) -> bool {
        self.holder != child.holder
            && self.task == child.task
            && self.reviewer == child.reviewer
            && child.expires_at <= self.expires_at
            && child.actions.is_subset(&self.actions)
            && child
                .sources
                .iter()
                .all(|source| self.sources.contains(source))
            && (child.discussion.is_none() || child.discussion == self.discussion)
            && (child.git_oid.is_none() || child.git_oid == self.git_oid)
            && (child.expires_at < self.expires_at
                || child.actions != self.actions
                || child.sources != self.sources
                || child.discussion != self.discussion)
    }

    pub(super) fn source(&self, selector: ResourceSelector) -> Result<&Source, CapabilityError> {
        self.sources
            .iter()
            .find(|source| source.anchor.matches(selector))
            .ok_or(CapabilityError::ResourceDenied)
    }
}

#[derive(Deserialize, Serialize)]
pub(super) struct Record {
    project: Digest,
    digest: Digest,
    pub(super) parent: Option<Digest>,
    policy: u64,
    pub(super) scope: Scope,
}

pub(super) struct Authorization<'a, 'db> {
    pub(super) tx: &'a Transaction<'db>,
    pub(super) authority: &'a PublicationAuthority,
    pub(super) device: &'a ProjectDeviceKey,
    pub(super) instance: Digest,
    pub(super) now: PublicationTime,
}

pub(super) struct LiveGrant {
    pub(super) digest: Digest,
    pub(super) scope: Scope,
    pub(super) provenance: Vec<Source>,
}

impl CapabilityToken {
    pub(super) fn mint(project: ProjectId, instance: Digest) -> Result<Self, CapabilityError> {
        let mut secret = Zeroizing::new([0_u8; 32]);
        rand::fill(secret.as_mut()).map_err(|_| CapabilityError::CredentialGeneration)?;
        Ok(Self {
            project,
            instance,
            secret,
        })
    }

    pub fn revocation(&self) -> CapabilityRevocation {
        let digest = blake3::Hasher::new_derive_key("Kasanagi Project agent bearer v1")
            .update(self.project.as_bytes())
            .update(&self.instance)
            .update(self.secret.as_ref())
            .finalize();
        CapabilityRevocation {
            project: self.project,
            digest: *digest.as_bytes(),
        }
    }
}

pub fn issue_capability(
    store: &mut ProjectStore,
    scope: GrantScope,
    now: PublicationTime,
) -> Result<CapabilityToken, CapabilityError> {
    if scope.sources.len() > MAX_SOURCES {
        return Err(CapabilityError::InvalidScope);
    }
    let mut snapshots = BTreeMap::new();
    for source in &scope.sources {
        if let Some(oid) = store
            .approved_repository_commit(*source)
            .map_err(|problem| match problem {
                RepositoryError::Store(
                    error @ (StoreError::AuthorityRequired
                    | StoreError::TrustMismatch
                    | StoreError::TrustUnavailable
                    | StoreError::TrustErased),
                ) => CapabilityError::Store(error),
                RepositoryError::Unavailable
                | RepositoryError::DifferentCheckout
                | RepositoryError::ReviewChanged
                | RepositoryError::Store(_) => CapabilityError::ResourceDenied,
            })?
        {
            snapshots.insert(Anchor::from_note(*source), oid);
        }
    }
    let instance = store.capability_instance();
    let (tx, authority, device) = store.capability_transaction()?;
    let auth = Authorization {
        tx: &tx,
        authority,
        device,
        instance,
        now,
    };
    let scope = Scope::prepare(&auth, scope, MAX_DEPTH, &snapshots)?;
    let token = CapabilityToken::mint(authority.project(), instance)?;
    tx.execute_batch(SCHEMA)?;
    insert(&auth, &token, None, scope)?;
    tx.commit()?;
    Ok(token)
}

pub fn revoke_capability(
    store: &mut ProjectStore,
    revoke: CapabilityRevocation,
) -> Result<(), CapabilityError> {
    if store.project() != revoke.project {
        return Err(CapabilityError::Unauthorized);
    }
    let (tx, _, _) = store.capability_transaction()?;
    if tx.execute(
        "UPDATE capabilities SET revoked=1 WHERE digest=?1",
        [revoke.digest],
    )? == 0
    {
        return Err(CapabilityError::Unauthorized);
    }
    tx.commit()?;
    Ok(())
}

pub(super) fn tools(
    store: &mut ProjectStore,
    token: &CapabilityToken,
    now: PublicationTime,
) -> Result<Vec<CapabilityAction>, CapabilityError> {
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
    Ok(grant.scope.actions.into_iter().collect())
}

pub(super) fn insert(
    auth: &Authorization<'_, '_>,
    token: &CapabilityToken,
    parent: Option<Digest>,
    scope: Scope,
) -> Result<(), CapabilityError> {
    let digest = token.revocation().digest;
    let holder = scope.holder.to_be_bytes();
    let payload = serde_json::to_vec(&Record {
        project: *token.project.as_bytes(),
        digest,
        parent,
        policy: auth.authority.policy_checkpoint(),
        scope,
    })?;
    let signature = auth.device.sign_agent_capability(&payload)?;
    auth.tx.execute(
        "INSERT INTO capabilities(digest,holder,scope,signature,parent) VALUES(?1,?2,?3,?4,?5)",
        params![digest, holder, payload, signature.as_slice(), parent],
    )?;
    Ok(())
}

pub(super) fn authorize(
    auth: &Authorization<'_, '_>,
    token: &CapabilityToken,
) -> Result<LiveGrant, CapabilityError> {
    if token.project != auth.authority.project()
        || token.instance != auth.instance
        || !auth.authority.is_verified_member(auth.device.public_key())
    {
        return Err(CapabilityError::Unauthorized);
    }
    let digest = token.revocation().digest;
    let leaf = read(auth, digest)?;
    let mut child_scope = &leaf.scope;
    let mut lineage = Vec::new();
    let mut link = leaf.parent;
    for _depth in 1..MAX_DEPTH {
        let Some(parent) = link else { break };
        let record = read(auth, parent)?;
        if !record.scope.narrows(child_scope) || record.scope.child.as_deref() != Some(child_scope)
        {
            return Err(CapabilityError::InvalidRecord);
        }
        link = record.parent;
        lineage.push(record.scope);
        child_scope = lineage.last().ok_or(CapabilityError::InvalidRecord)?;
    }
    if link.is_some() {
        return Err(CapabilityError::InvalidRecord);
    }
    let mut provenance = leaf.scope.sources.clone();
    for scope in lineage {
        provenance.extend(scope.sources);
    }
    provenance.sort_by_key(|source| source.anchor);
    provenance.dedup_by_key(|source| source.anchor);
    Ok(LiveGrant {
        digest,
        scope: leaf.scope,
        provenance,
    })
}

pub(super) fn read(
    auth: &Authorization<'_, '_>,
    digest: Digest,
) -> Result<Record, CapabilityError> {
    let authority = auth.authority;
    let row = auth
        .tx
        .query_row(
            "SELECT scope,signature,parent,revoked FROM capabilities WHERE digest=?1",
            [digest],
            |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, Option<Digest>>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            },
        )
        .optional()?
        .ok_or(CapabilityError::Unauthorized)?;
    let (payload, signature, stored_parent, revoked) = row;
    if !auth
        .device
        .public_key()
        .verify_agent_capability(&payload, &signature)
    {
        return Err(CapabilityError::InvalidRecord);
    }
    let record: Record = serde_json::from_slice(&payload)?;
    if record.digest != digest
        || record.parent != stored_parent
        || &record.project != authority.project().as_bytes()
    {
        return Err(CapabilityError::InvalidRecord);
    }
    if revoked {
        return Err(CapabilityError::Revoked);
    }
    if auth.now.0 >= record.scope.expires_at {
        return Err(CapabilityError::Expired);
    }
    if record.policy != authority.policy_checkpoint() {
        return Err(CapabilityError::StalePolicy);
    }
    for source in record
        .scope
        .sources
        .iter()
        .chain(record.scope.discussion.iter())
    {
        let current = Source::prepare(authority, source.anchor.to_note(authority.project()))?;
        if *source != current {
            return Err(CapabilityError::StalePolicy);
        }
    }
    Ok(record)
}
