// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::identity::{IdentityError, ProjectId, ProjectPublicKey};
use crate::project_store::{ProjectStore, StoreError};
use crate::publication::{
    NoteAnchor, PageId, ParagraphId, ParagraphVersion, PublicationTime, RequestKey,
};

mod effects;
mod grant;
mod reports;
mod review;

#[cfg(test)]
mod tests;

pub(crate) use effects::check_linked_draft;
pub use grant::{issue_capability, revoke_capability};
pub use review::{
    AgentOutput, adopt_agent_result, list_agent_discussion, list_agent_results,
    list_agent_task_results, list_latest_agent_task_results,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityAction {
    PlanList,
    ParagraphGet,
    DraftCreate,
    DiscussionPost,
    TaskDelegate,
    ResultReturn,
    ChildResultGet,
}

impl CapabilityAction {
    pub fn name(self) -> &'static str {
        match self {
            Self::PlanList => "plan_list",
            Self::ParagraphGet => "paragraph_get",
            Self::DraftCreate => "draft_create",
            Self::DiscussionPost => "discussion_post",
            Self::TaskDelegate => "task_delegate",
            Self::ResultReturn => "result_return",
            Self::ChildResultGet => "child_result_get",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AgentId(pub u128);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskId(pub u128);

pub struct GrantScope {
    pub holder: AgentId,
    pub task: TaskId,
    pub reviewer: ProjectPublicKey,
    pub sources: Vec<NoteAnchor>,
    pub actions: BTreeSet<CapabilityAction>,
    pub discussion: Option<NoteAnchor>,
    pub child: Option<Box<GrantScope>>,
    pub expires_at: PublicationTime,
}

pub struct CapabilityToken {
    project: ProjectId,
    instance: [u8; 32],
    secret: zeroize::Zeroizing<[u8; 32]>,
}

#[derive(Clone, Copy)]
pub struct CapabilityRevocation {
    project: ProjectId,
    digest: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceSelector {
    pub page: PageId,
    pub paragraph: ParagraphId,
    pub revision: ParagraphVersion,
}

pub enum CapabilityCall {
    PlanList,
    ParagraphGet {
        source: ResourceSelector,
    },
    DraftCreate {
        source: ResourceSelector,
        body: String,
        request: RequestKey,
    },
    DiscussionPost {
        body: String,
        request: RequestKey,
    },
    TaskDelegate {
        request: RequestKey,
    },
    ResultReturn {
        body: String,
        request: RequestKey,
    },
    ReportReturn {
        report: ResultReport,
        request: RequestKey,
    },
    ChildResultGet,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStage {
    Progress,
    #[default]
    Completed,
}

pub struct ResultReport {
    pub body: String,
    pub stage: ReportStage,
    pub git_oid: Option<String>,
    pub child_receipt: Option<u128>,
}

impl CapabilityCall {
    fn action(&self) -> CapabilityAction {
        match self {
            Self::PlanList => CapabilityAction::PlanList,
            Self::ParagraphGet { .. } => CapabilityAction::ParagraphGet,
            Self::DraftCreate { .. } => CapabilityAction::DraftCreate,
            Self::DiscussionPost { .. } => CapabilityAction::DiscussionPost,
            Self::TaskDelegate { .. } => CapabilityAction::TaskDelegate,
            Self::ResultReturn { .. } | Self::ReportReturn { .. } => CapabilityAction::ResultReturn,
            Self::ChildResultGet => CapabilityAction::ChildResultGet,
        }
    }
}

#[derive(Serialize)]
pub struct PlanSummary {
    pub id: String,
    pub title: String,
    pub sources: Vec<GrantedParagraph>,
}

#[derive(Serialize)]
pub struct GrantedParagraph {
    pub page_id: String,
    pub paragraph_id: String,
    pub revision: String,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum CapabilityReply {
    Plans {
        items: Vec<PlanSummary>,
        next_cursor: Option<String>,
    },
    Paragraph {
        page_id: String,
        paragraph_id: String,
        revision: String,
        body: String,
    },
    Receipt {
        receipt: String,
        replayed: bool,
    },
    ChildResult {
        report: Option<ChildReport>,
    },
}

#[derive(Serialize)]
pub struct ChildReport {
    pub receipt: String,
    pub holder: String,
    pub task: String,
    pub body: String,
    pub stage: ReportStage,
    pub git_oid: Option<String>,
    pub child_receipt: Option<String>,
    pub sources: Vec<ReportedSource>,
}

#[derive(Serialize)]
pub struct ReportedSource {
    pub page_id: String,
    pub page_version: String,
    pub paragraph_id: String,
    pub revision: String,
}

#[derive(Debug, Error)]
pub enum CapabilityError {
    #[error("the granted scope is incomplete or not contained by its parent")]
    InvalidScope,
    #[error("the capability does not authorize this Project session")]
    Unauthorized,
    #[error("the capability or a parent capability expired")]
    Expired,
    #[error("the Project policy changed after authorization")]
    StalePolicy,
    #[error("the capability or a parent capability was revoked")]
    Revoked,
    #[error("the capability does not allow this action")]
    ActionDenied,
    #[error("the requested resource version is outside the granted sources")]
    ResourceDenied,
    #[error("the fixed destination cannot read every source in the trusted context")]
    DisclosureDenied,
    #[error("the reported Git commit is outside the reviewed task snapshot")]
    GitNotApproved,
    #[error("the request key already recorded a different effect")]
    RequestConflict,
    #[error("the request body exceeds the Project capability limit")]
    BodyTooLarge,
    #[error("the trusted Project service is unavailable")]
    ServiceUnavailable,
    #[error("the trusted capability record is invalid")]
    InvalidRecord,
    #[error("the Project could not create an opaque capability credential")]
    CredentialGeneration,
    #[error("the Project capability transaction failed")]
    Database(#[from] rusqlite::Error),
    #[error("the Project could not open a trusted capability transaction")]
    Store(#[from] StoreError),
    #[error("the Project could not authenticate the capability")]
    Identity(#[from] IdentityError),
    #[error("the trusted capability record could not be decoded")]
    Encoding(#[from] serde_json::Error),
}

impl CapabilityError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidScope => "E_CAPABILITY_SCOPE",
            Self::Unauthorized => "E_CAPABILITY_REQUIRED",
            Self::Expired => "E_CAPABILITY_EXPIRED",
            Self::StalePolicy => "E_CAPABILITY_STALE",
            Self::Revoked => "E_CAPABILITY_REVOKED",
            Self::ActionDenied => "E_CAPABILITY_ACTION",
            Self::ResourceDenied => "E_CAPABILITY_RESOURCE",
            Self::DisclosureDenied => "E_CAPABILITY_DISCLOSURE",
            Self::GitNotApproved => "E_GIT_SCOPE",
            Self::RequestConflict => "E_REQUEST_CONFLICT",
            Self::BodyTooLarge => "E_BODY_LIMIT",
            Self::Store(
                StoreError::AuthorityRequired
                | StoreError::TrustMismatch
                | StoreError::TrustUnavailable,
            ) => "E_PROJECT_FRESHNESS",
            Self::Store(StoreError::TrustErased) => "E_PROJECT_ERASED",
            Self::ServiceUnavailable
            | Self::InvalidRecord
            | Self::CredentialGeneration
            | Self::Database(_)
            | Self::Store(_)
            | Self::Identity(_)
            | Self::Encoding(_) => "E_PROJECT_UNAVAILABLE",
        }
    }

    pub fn hint(&self) -> &'static str {
        match self {
            Self::InvalidScope
            | Self::Unauthorized
            | Self::Expired
            | Self::StalePolicy
            | Self::Revoked
            | Self::ActionDenied
            | Self::ResourceDenied => "Ask the Project owner to review the requested scope.",
            Self::DisclosureDenied => {
                "Start a new authorized context with sources the destination can read."
            }
            Self::GitNotApproved => {
                "Use the full reviewed commit for the task or return a report without Git evidence."
            }
            Self::RequestConflict => {
                "Use the original request unchanged or assign a new request key."
            }
            Self::BodyTooLarge => "Shorten the submitted body before retrying.",
            Self::Store(
                StoreError::AuthorityRequired
                | StoreError::TrustMismatch
                | StoreError::TrustUnavailable,
            ) => {
                "Open the current Project against its independent checkpoint before granting access."
            }
            Self::Store(StoreError::TrustErased) => {
                "Use a newly authorized local Project identity for future access."
            }
            Self::ServiceUnavailable
            | Self::InvalidRecord
            | Self::CredentialGeneration
            | Self::Database(_)
            | Self::Store(_)
            | Self::Identity(_)
            | Self::Encoding(_) => "Ask the Project owner to check the unlocked service.",
        }
    }
}

pub struct CapabilitySession {
    store: Arc<Mutex<ProjectStore>>,
    token: CapabilityToken,
}

pub struct ChildLaunch {
    pub receipt: String,
    pub holder: AgentId,
    pub task: TaskId,
    pub session: CapabilitySession,
}

impl CapabilitySession {
    pub fn open(store: Arc<Mutex<ProjectStore>>, token: CapabilityToken) -> Self {
        Self { store, token }
    }

    pub fn tools(&self, now: PublicationTime) -> Result<Vec<CapabilityAction>, CapabilityError> {
        self.tools_with_clock(|| Some(now))
    }

    pub(crate) fn tools_with_clock(
        &self,
        clock: impl FnOnce() -> Option<PublicationTime>,
    ) -> Result<Vec<CapabilityAction>, CapabilityError> {
        let mut store = self
            .store
            .lock()
            .map_err(|_| CapabilityError::ServiceUnavailable)?;
        let now = clock().ok_or(CapabilityError::ServiceUnavailable)?;
        grant::tools(&mut store, &self.token, now)
    }

    pub fn call(
        &mut self,
        call: CapabilityCall,
        now: PublicationTime,
    ) -> Result<CapabilityReply, CapabilityError> {
        self.call_with_clock(call, || Some(now))
    }

    pub(crate) fn call_with_clock(
        &mut self,
        call: CapabilityCall,
        clock: impl FnOnce() -> Option<PublicationTime>,
    ) -> Result<CapabilityReply, CapabilityError> {
        let mut store = self
            .store
            .lock()
            .map_err(|_| CapabilityError::ServiceUnavailable)?;
        let now = clock().ok_or(CapabilityError::ServiceUnavailable)?;
        effects::call(&mut store, &self.token, call, now)
    }

    pub fn take_child(
        &mut self,
        receipt: &str,
        now: PublicationTime,
    ) -> Result<Option<Self>, CapabilityError> {
        let receipt =
            u128::from_str_radix(receipt, 16).map_err(|_| CapabilityError::InvalidRecord)?;
        self.claim_child(Some(receipt), || Some(now))
            .map(|launch| launch.map(|ready| ready.session))
    }

    pub fn take_next_child(
        &mut self,
        now: PublicationTime,
    ) -> Result<Option<ChildLaunch>, CapabilityError> {
        self.take_next_child_with_clock(|| Some(now))
    }

    pub(crate) fn take_next_child_with_clock(
        &mut self,
        clock: impl FnOnce() -> Option<PublicationTime>,
    ) -> Result<Option<ChildLaunch>, CapabilityError> {
        self.claim_child(None, clock)
    }

    fn claim_child(
        &mut self,
        receipt: Option<u128>,
        clock: impl FnOnce() -> Option<PublicationTime>,
    ) -> Result<Option<ChildLaunch>, CapabilityError> {
        let mut store = self
            .store
            .lock()
            .map_err(|_| CapabilityError::ServiceUnavailable)?;
        let now = clock().ok_or(CapabilityError::ServiceUnavailable)?;
        let child = effects::take_child(&mut store, &self.token, receipt, now)?;
        Ok(child.map(|ready| ChildLaunch {
            receipt: format!("{:032x}", ready.receipt),
            holder: ready.holder,
            task: ready.task,
            session: Self::open(Arc::clone(&self.store), ready.token),
        }))
    }
}
