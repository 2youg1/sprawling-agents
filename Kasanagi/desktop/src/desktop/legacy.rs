// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, Focusable as _, PathPromptOptions, Window,
};
use kasanagi::identity::ProjectPublicKey;
use kasanagi::legacy::LegacyPreview;
use kasanagi::project_store::{LegacyCopy, PageRef};
use secrecy::SecretString;

use crate::workspace::Result;

use super::Desktop;

#[derive(Clone, Copy)]
pub(crate) enum LegacyAction {
    Open,
    Close,
    BrowseBackup,
    BrowseRelay,
    Verify,
    Entry(usize),
    Reader(usize),
    Stage,
}

pub(crate) struct LegacyPanel {
    pub page: Option<PageRef>,
    pub copies: Vec<LegacyCopy>,
    pub review: Option<Review>,
    pub backup: Entity<InputState>,
    pub relay: Entity<InputState>,
    pub recovery: Entity<InputState>,
    pub channel: Entity<InputState>,
    pub entry_focus: FocusHandle,
}

pub(crate) struct Review {
    pub proof: LegacyPreview,
    pub readers: Vec<ProjectPublicKey>,
    pub selected: BTreeSet<usize>,
    pub audience: BTreeSet<ProjectPublicKey>,
}

impl LegacyPanel {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            page: None,
            copies: Vec::new(),
            review: None,
            backup: cx.new(|cx| InputState::new(window, cx)),
            relay: cx.new(|cx| InputState::new(window, cx)),
            recovery: cx.new(|cx| InputState::new(window, cx).masked(true)),
            channel: cx.new(|cx| InputState::new(window, cx)),
            entry_focus: cx.focus_handle(),
        }
    }

    pub(crate) fn visible(&self) -> bool {
        self.page.is_some()
    }

    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.page = None;
        self.copies.clear();
        self.review = None;
        for field in [&self.backup, &self.relay, &self.recovery, &self.channel] {
            field.update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    fn review(&mut self) -> Result<&mut Review> {
        self.review
            .as_mut()
            .ok_or_else(|| "Verify the legacy sources before selecting entries.".into())
    }
}

impl Desktop {
    pub(super) fn run_legacy(
        &mut self,
        action: LegacyAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            LegacyAction::Open => {
                self.persist_editor(cx)?;
                let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
                let page = workspace.page.ok_or("Select a page first.")?;
                let copies = workspace.with_store(|store| Ok(store.list_legacy(page)?))?;
                self.legacy.clear(window, cx);
                self.legacy.page = Some(page);
                self.legacy.copies = copies;
                window.focus(&self.legacy.backup.read(cx).focus_handle(cx), cx);
            }
            LegacyAction::Close => {
                self.legacy.clear(window, cx);
                window.focus(&self.legacy.entry_focus, cx);
            }
            LegacyAction::BrowseBackup => self.pick_legacy(window, cx, false),
            LegacyAction::BrowseRelay => self.pick_legacy(window, cx, true),
            LegacyAction::Verify => return self.verify_legacy(window, cx),
            LegacyAction::Stage => return self.stage_legacy(window, cx),
            LegacyAction::Entry(index) => {
                let review = self.legacy.review()?;
                review
                    .proof
                    .entries()
                    .get(index)
                    .ok_or("This entry is unavailable.")?;
                toggle(&mut review.selected, index);
            }
            LegacyAction::Reader(index) => {
                let review = self.legacy.review()?;
                let reader = *review
                    .readers
                    .get(index)
                    .ok_or("This reader is unavailable.")?;
                toggle(&mut review.audience, reader);
            }
        }
        Ok(())
    }

    fn pick_legacy(&self, window: &Window, cx: &mut Context<Self>, directory: bool) {
        let prompt = if directory {
            "Choose a copy of the old relay directory"
        } else {
            "Choose the sealed old export"
        };
        let request = cx.prompt_for_paths(PathPromptOptions {
            files: !directory,
            directories: directory,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            let selected = match request.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Ok(None)) => return,
                Ok(Err(_)) | Err(_) => None,
            };
            if owner
                .update_in(cx, |view, window, cx| {
                    if !view.legacy.visible() || view.opening {
                        return;
                    }
                    let Some(path) = selected.as_deref().and_then(std::path::Path::to_str) else {
                        view.notice("Enter a readable source path.", true);
                        cx.notify();
                        return;
                    };
                    let field = if directory {
                        &view.legacy.relay
                    } else {
                        &view.legacy.backup
                    };
                    field.update(cx, |input, cx| input.set_value(path.to_owned(), window, cx));
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        })
        .detach();
    }

    fn verify_legacy(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let page = self.legacy.page.ok_or("Select a Project page first.")?;
        let backup = required_path(&self.legacy.backup.read(cx).value())?;
        let relay = required_path(&self.legacy.relay.read(cx).value())?;
        let channel = self.legacy.channel.read(cx).value().trim().to_owned();
        if channel.is_empty() {
            return Err("Enter the channel name from the old endpoint.".into());
        }
        let recovery = SecretString::from(self.legacy.recovery.read(cx).unmask_value().to_string());
        self.legacy
            .recovery
            .update(cx, |input, cx| input.set_value("", window, cx));
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let store = Arc::clone(&workspace.store);
        self.opening = true;
        self.legacy.review = None;
        self.notice("Verifying the legacy archive and relay copy…", false);
        let job = cx.background_spawn(async move {
            let proof = LegacyPreview::read_backup(&backup, &recovery, &channel, &relay)?;
            let store = store
                .lock()
                .map_err(|_| "Reopen the Project before importing.")?;
            let readers = store.page_readers(page)?.into_iter().collect();
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(Review {
                proof,
                readers,
                selected: BTreeSet::new(),
                audience: BTreeSet::new(),
            })
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = job.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match result {
                        Ok(review) => {
                            view.legacy.review = Some(review);
                            view.notice(
                                "Verified legacy stream. Select entries and local readers.",
                                false,
                            );
                            window.focus(&view.audience, cx);
                        }
                        Err(refused) => {
                            view.notice(refused.to_string(), true);
                            window.focus(&view.legacy.recovery.read(cx).focus_handle(cx), cx);
                        }
                    }
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        })
        .detach();
        Ok(())
    }

    fn stage_legacy(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let page = self.legacy.page.ok_or("Select a Project page first.")?;
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let review = self.legacy.review()?;
        if review.selected.is_empty() || !review.audience.contains(&workspace.device) {
            return Err(
                "Select at least one entry and include this Project device in the audience.".into(),
            );
        }
        let store = Arc::clone(&workspace.store);
        let review = self
            .legacy
            .review
            .take()
            .ok_or("Verify the sources first.")?;
        self.opening = true;
        let work = cx.background_spawn(async move {
            let result = (|| {
                let mut store = store
                    .lock()
                    .map_err(|_| "Reopen the Project before importing.")?;
                let selected = review.selected.iter().copied().collect::<Vec<_>>();
                let receipt =
                    store.import_legacy(page, &review.proof, &selected, &review.audience)?;
                let copies = store.list_legacy(page)?;
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>((receipt, copies))
            })();
            (review, result)
        });
        cx.spawn_in(window, async move |owner, cx| {
            let (review, result) = work.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match result {
                        Ok((receipt, copies)) => {
                            view.legacy.copies = copies;
                            view.notice(
                                format!(
                                    "{} local copies saved. {} already present.",
                                    receipt.inserted, receipt.already_present
                                ),
                                false,
                            );
                        }
                        Err(error) => {
                            view.legacy.review = Some(review);
                            view.notice(error.to_string(), true);
                        }
                    }
                    window.focus(&view.audience, cx);
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        })
        .detach();
        Ok(())
    }
}

fn required_path(text: &str) -> Result<PathBuf> {
    let path = text.trim();
    if path.is_empty() {
        return Err("Choose the old export and a local relay copy.".into());
    }
    Ok(PathBuf::from(path))
}

fn toggle<T: Copy + Ord>(set: &mut BTreeSet<T>, item: T) {
    if !set.remove(&item) {
        set.insert(item);
    }
}
