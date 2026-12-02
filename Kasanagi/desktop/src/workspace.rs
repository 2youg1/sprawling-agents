// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kasanagi::group::AttachmentInfo;
use kasanagi::identity::ProjectPublicKey;
use kasanagi::project_store::{
    Draft, DraftId, DraftPreview, DuressOutcome, LocalProjectTrust, Note, Page, PageRef, Paragraph,
    Plan, PlanId, ProjectStore, StoreError,
};
use kasanagi::publication::{NoteAnchor, PublicationTime};
use secrecy::SecretString;

use crate::storage_diagnostic::{StorageAction, StorageDiagnostic};

pub(crate) type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub(crate) const REVIEW_SECONDS: u64 = 300;

#[derive(Clone, Copy)]
pub(crate) enum ProjectOperation {
    Open,
    Create,
    Cache,
}

impl ProjectOperation {
    pub(crate) fn failure(self, path: &Path, cause: StoreError) -> StorageDiagnostic {
        let action = match self {
            Self::Open => StorageAction::Open,
            Self::Create => StorageAction::Create,
            Self::Cache => StorageAction::OpenCached,
        };
        StorageDiagnostic::new(action, path, cause)
    }
}

pub(crate) struct Workspace {
    pub path: PathBuf,
    pub store: Arc<Mutex<ProjectStore>>,
    pub device: ProjectPublicKey,
    pub manager: bool,
    pub cache_only: bool,
    pub plans: Vec<Plan>,
    pub plan: Option<PlanId>,
    pub pages: Vec<Page>,
    pub page: Option<PageRef>,
    pub paragraphs: Vec<Paragraph>,
    pub margin: Option<Margin>,
}

pub(crate) struct Margin {
    pub anchor: NoteAnchor,
    pub drafts: Vec<Draft>,
    pub restored_draft: Option<DraftId>,
    pub notes: Vec<Note>,
    pub attachment: Option<AttachmentInfo>,
    pub include_passage: bool,
}

impl Workspace {
    pub fn open(
        path: PathBuf,
        passphrase: SecretString,
        action: ProjectOperation,
    ) -> std::result::Result<Self, StorageDiagnostic> {
        let failure = |cause| action.failure(&path, cause);
        let trust = LocalProjectTrust::open_default().map_err(failure)?;
        if !matches!(action, ProjectOperation::Create) {
            match trust.apply_duress(&path, &passphrase).map_err(failure)? {
                DuressOutcome::NotMatched => (),
                DuressOutcome::Erased => {
                    return Err(failure(StoreError::BadPassphraseOrFormat));
                }
                DuressOutcome::CutoffOnly => return Err(failure(StoreError::EraseUnverified)),
            }
        }
        let store = match action {
            ProjectOperation::Open => ProjectStore::open_with_trust(&path, &passphrase, &trust),
            ProjectOperation::Create => ProjectStore::create_with_trust(&path, &passphrase, &trust),
            ProjectOperation::Cache => {
                ProjectStore::open_cached_with_trust(&path, &passphrase, &trust)
            }
        }
        .map_err(failure)?;
        Self::from_store(path.clone(), store).map_err(failure)
    }

    pub fn from_store(path: PathBuf, store: ProjectStore) -> std::result::Result<Self, StoreError> {
        let plans = store.list_plans()?;
        Ok(Self {
            path,
            device: store.device(),
            manager: store.can_manage_membership(),
            cache_only: store.is_cache_only(),
            store: Arc::new(Mutex::new(store)),
            plans,
            plan: None,
            pages: Vec::new(),
            page: None,
            paragraphs: Vec::new(),
            margin: None,
        })
    }

    pub fn name(&self) -> String {
        self.path
            .file_stem()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy()
            .into_owned()
    }

    pub fn create_plan(&mut self, title: &str) -> Result<()> {
        let title = required(title, "Enter a plan title.")?;
        let (plan, plans) =
            self.with_store(|store| Ok((store.create_plan(title)?, store.list_plans()?)))?;
        self.plans = plans;
        self.select_plan(plan.id)
    }

    pub fn select_plan(&mut self, plan: PlanId) -> Result<()> {
        let pages = self.with_store(|store| Ok(store.list_pages(plan)?))?;
        self.plan = Some(plan);
        self.pages = pages;
        self.page = None;
        self.paragraphs.clear();
        self.margin = None;
        Ok(())
    }

    pub fn create_page(&mut self, title: &str) -> Result<()> {
        let plan = self.plan.ok_or("Select a plan first.")?;
        let title = required(title, "Enter a page title.")?;
        let readers = BTreeSet::from([self.device]);
        let (page, pages) = self.with_store(|store| {
            Ok((
                store.create_page(plan, title, readers)?,
                store.list_pages(plan)?,
            ))
        })?;
        self.pages = pages;
        self.select_page(page.id)
    }

    pub fn select_page(&mut self, page: PageRef) -> Result<()> {
        let paragraphs = self.with_store(|store| Ok(store.list_paragraphs(page)?))?;
        self.page = Some(page);
        self.paragraphs = paragraphs;
        self.margin = None;
        Ok(())
    }

    pub fn page_title(&self) -> Option<&str> {
        self.pages
            .iter()
            .find(|p| Some(p.id) == self.page)
            .map(|p| p.title.as_str())
    }

    pub fn add_paragraph(&mut self, body: &str) -> Result<()> {
        let page = self.page.ok_or("Select a page first.")?;
        let body = required(body, "Enter a paragraph.")?;
        let (anchor, paragraphs) = self.with_store(|store| {
            Ok((
                store.add_paragraph(page, body)?,
                store.list_paragraphs(page)?,
            ))
        })?;
        self.paragraphs = paragraphs;
        self.select_paragraph(anchor.anchor)
    }

    pub fn select_paragraph(&mut self, anchor: NoteAnchor) -> Result<()> {
        let (drafts, notes) =
            self.with_store(|store| Ok((store.list_drafts(anchor)?, store.list_notes(anchor)?)))?;
        let restored_draft = drafts
            .iter()
            .find(|draft| !draft.published)
            .map(|draft| draft.id);
        let (attachment, include_passage) = self.draft_options(restored_draft)?;
        self.margin = Some(Margin {
            anchor,
            drafts,
            restored_draft,
            notes,
            attachment,
            include_passage,
        });
        Ok(())
    }

    pub fn select_draft(&mut self, draft: DraftId) -> Result<()> {
        let (attachment, include_passage) = self.draft_options(Some(draft))?;
        let margin = self.margin.as_mut().ok_or("Select a paragraph first.")?;
        if !margin.drafts.iter().any(|d| d.id == draft && !d.published) {
            return Err("This draft is unavailable for this paragraph.".into());
        }
        margin.restored_draft = Some(draft);
        margin.attachment = attachment;
        margin.include_passage = include_passage;
        Ok(())
    }

    pub fn save_draft(&mut self, body: &str) -> Result<DraftId> {
        let margin = self.margin.as_ref().ok_or("Select a paragraph first.")?;
        let (draft, drafts) = self.with_store(|store| {
            let draft = match margin.current_draft() {
                Some(draft) if draft.body == body => draft.id,
                Some(draft) => store.update_draft(draft.id, body)?.id,
                None => {
                    store
                        .create_draft(margin.anchor, required(body, "Write a note first.")?)?
                        .id
                }
            };
            Ok((draft, store.list_drafts(margin.anchor)?))
        })?;
        let margin = self.margin.as_mut().ok_or("Select a paragraph first.")?;
        margin.drafts = drafts;
        margin.restored_draft = Some(draft);
        Ok(draft)
    }

    pub fn preview(&self, draft: DraftId, now: PublicationTime) -> Result<DraftPreview> {
        let expires = now
            .0
            .checked_add(REVIEW_SECONDS)
            .ok_or("Review time exceeds its range.")?;
        self.with_store(|store| Ok(store.preview_draft(draft, now, PublicationTime(expires))?))
    }

    pub fn publish(
        &mut self,
        preview: &DraftPreview,
        clock: impl Fn() -> Result<PublicationTime>,
    ) -> Result<()> {
        self.with_store(|store| {
            let pending = store.confirm_publish(preview, clock()?)?;
            store.publish(&pending, clock()?)?;
            Ok(())
        })?;
        self.margin = None;
        Ok(())
    }

    pub fn reanchor_draft(&mut self) -> Result<()> {
        let margin = self.margin.as_ref().ok_or("Select a paragraph first.")?;
        let draft = margin
            .current_draft()
            .ok_or("Select a saved draft first.")?;
        let anchor = margin.anchor;
        let draft = self.with_store(|store| Ok(store.reanchor_draft(draft.id, anchor)?))?;
        self.select_paragraph(anchor)?;
        self.select_draft(draft.id)
    }

    fn draft_options(&self, draft: Option<DraftId>) -> Result<(Option<AttachmentInfo>, bool)> {
        match draft {
            Some(draft) => {
                self.with_store(|store| Ok((store.draft_file(draft)?, store.draft_passage(draft)?)))
            }
            None => Ok((None, false)),
        }
    }

    pub fn with_store<T>(
        &self,
        operation: impl FnOnce(&mut ProjectStore) -> Result<T>,
    ) -> Result<T> {
        let mut store = self
            .store
            .lock()
            .map_err(|_| "Reopen the Project to resume local access.")?;
        operation(&mut store)
    }

    pub fn replace_readers(
        &mut self,
        page: PageRef,
        readers: BTreeSet<ProjectPublicKey>,
    ) -> Result<()> {
        self.with_store(|store| Ok(store.replace_readers(page, readers)?))?;
        let prior = self.margin.as_ref().map(|margin| margin.anchor.paragraph);
        self.select_page(page)?;
        if let Some(anchor) = self
            .paragraphs
            .iter()
            .find(|p| Some(p.anchor.paragraph) == prior)
            .map(|p| p.anchor)
        {
            self.select_paragraph(anchor)?;
        }
        Ok(())
    }
}

impl Margin {
    pub fn current_draft(&self) -> Option<&Draft> {
        self.drafts
            .iter()
            .find(|draft| Some(draft.id) == self.restored_draft)
    }
}

pub(crate) fn project_path(value: &str) -> Result<PathBuf> {
    let path = Path::new(value);
    if !path.is_absolute() || path.file_name().is_none() {
        return Err("Choose an absolute path to a Project file.".into());
    }
    Ok(path.to_path_buf())
}

fn required<'a>(value: &'a str, message: &'static str) -> Result<&'a str> {
    if value.trim().is_empty() {
        return Err(message.into());
    }
    Ok(value)
}
