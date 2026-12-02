// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::component::input::InputState;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, PathPromptOptions, Window};
use kasanagi::project_store::{BackupNotes, LocalProjectTrust, StoreError};
use secrecy::SecretString;

use crate::storage_diagnostic::{StorageAction, StorageDiagnostic};
use crate::workspace::{Result, Workspace, project_path};

use super::Desktop;

pub(crate) struct ArchivePanel {
    pub mode: ArchiveMode,
    pub source: Entity<InputState>,
    pub destination: Entity<InputState>,
    pub backup_passphrase: Entity<InputState>,
    pub project_passphrase: Entity<InputState>,
}

#[derive(Clone, Copy)]
pub(crate) enum ArchiveMode {
    Closed,
    Export { notes: bool },
    Restore,
}

#[derive(Clone, Copy)]
pub(crate) enum ArchiveAction {
    Export,
    Restore,
    ChooseSource,
    ChooseDestination,
    ToggleNotes,
    Save,
    Cancel,
}

impl ArchivePanel {
    pub fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            mode: ArchiveMode::Closed,
            source: cx.new(|cx| InputState::new(window, cx)),
            destination: cx.new(|cx| InputState::new(window, cx)),
            backup_passphrase: cx.new(|cx| InputState::new(window, cx).masked(true)),
            project_passphrase: cx.new(|cx| InputState::new(window, cx).masked(true)),
        }
    }

    pub fn visible(&self) -> bool {
        !matches!(self.mode, ArchiveMode::Closed)
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.mode = ArchiveMode::Closed;
        for field in [
            &self.source,
            &self.destination,
            &self.backup_passphrase,
            &self.project_passphrase,
        ] {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
    }
}

impl Desktop {
    pub(super) fn run_archive(
        &mut self,
        action: ArchiveAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            ArchiveAction::Export => {
                self.persist_editor(cx)?;
                self.archive.mode = ArchiveMode::Export { notes: false };
                window.focus(&self.archive.destination.read(cx).focus_handle(cx), cx);
            }
            ArchiveAction::Restore => {
                self.archive.mode = ArchiveMode::Restore;
                window.focus(&self.archive.source.read(cx).focus_handle(cx), cx);
            }
            ArchiveAction::ToggleNotes => {
                if let ArchiveMode::Export { notes } = self.archive.mode {
                    self.archive.mode = ArchiveMode::Export { notes: !notes };
                }
            }
            ArchiveAction::ChooseSource => self.choose_archive_source(window, cx),
            ArchiveAction::ChooseDestination => return self.choose_archive_destination(window, cx),
            ArchiveAction::Save => return self.save_archive(window, cx),
            ArchiveAction::Cancel => {
                self.archive.clear(window, cx);
                let next = if self.workspace.is_some() {
                    self.fields.plan.read(cx).focus_handle(cx)
                } else {
                    self.fields.path.read(cx).focus_handle(cx)
                };
                window.focus(&next, cx);
            }
        }
        Ok(())
    }

    fn choose_archive_source(&self, window: &Window, cx: &mut Context<Self>) {
        let pick = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose encrypted Project backup".into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            let selection = match pick.await {
                Ok(Ok(files)) => Ok(files.and_then(|mut files| files.pop())),
                _ => Err("File picker unavailable. Enter the backup file path."),
            };
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.set_archive_path(selection, true, window, cx);
            });
        })
        .detach();
    }

    fn choose_archive_destination(&self, window: &Window, cx: &mut Context<Self>) -> Result<()> {
        let directory = self
            .workspace
            .as_ref()
            .and_then(|project| project.path.parent())
            .map_or_else(std::env::current_dir, |path| Ok(path.to_path_buf()))?;
        let name = if matches!(self.archive.mode, ArchiveMode::Restore) {
            "restored.kasanagi"
        } else {
            "project-backup.kasanagi"
        };
        let pick = cx.prompt_for_new_path(&directory, Some(name));
        cx.spawn_in(window, async move |owner, cx| {
            let selection = match pick.await {
                Ok(Ok(path)) => Ok(path),
                _ => Err("File picker unavailable. Enter the destination file path."),
            };
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.set_archive_path(selection, false, window, cx);
            });
        })
        .detach();
        Ok(())
    }

    fn set_archive_path(
        &mut self,
        selection: std::result::Result<Option<PathBuf>, &'static str>,
        source: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.archive.visible() {
            return;
        }
        match selection {
            Ok(Some(path)) => {
                let selected = if source {
                    &self.archive.source
                } else {
                    &self.archive.destination
                };
                match path.to_str() {
                    Some(path) => selected
                        .update(cx, |field, cx| field.set_value(path.to_owned(), window, cx)),
                    None => self.notice("Choose a path that can be displayed as text.", true),
                }
            }
            Ok(None) => (),
            Err(error) => self.notice(error, true),
        }
        cx.notify();
    }

    fn save_archive(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let target = project_path(&self.archive.destination.read(cx).value())?;
        let backup_passphrase = SecretString::from(
            self.archive
                .backup_passphrase
                .read(cx)
                .unmask_value()
                .to_string(),
        );
        self.archive
            .backup_passphrase
            .update(cx, |input, cx| input.set_value("", window, cx));
        let work = match self.archive.mode {
            ArchiveMode::Export { notes } => {
                let store = Arc::clone(
                    &self
                        .workspace
                        .as_ref()
                        .ok_or("Open a Project first.")?
                        .store,
                );
                let notes = if notes {
                    BackupNotes::Include
                } else {
                    BackupNotes::Exclude
                };
                cx.background_spawn(async move {
                    let failure =
                        |cause| StorageDiagnostic::new(StorageAction::Export, &target, cause);
                    store
                        .lock()
                        .map_err(|_| failure(StoreError::ReopenRequired))?
                        .export_backup(&target, &backup_passphrase, notes)
                        .map_err(failure)?;
                    Ok::<Option<Workspace>, StorageDiagnostic>(None)
                })
            }
            ArchiveMode::Restore => {
                let source = project_path(&self.archive.source.read(cx).value())?;
                let project_passphrase = SecretString::from(
                    self.archive
                        .project_passphrase
                        .read(cx)
                        .unmask_value()
                        .to_string(),
                );
                self.archive
                    .project_passphrase
                    .update(cx, |input, cx| input.set_value("", window, cx));
                cx.background_spawn(async move {
                    let result = (|| {
                        let store = LocalProjectTrust::open_default()?.restore_backup(
                            &source,
                            &target,
                            &backup_passphrase,
                            &project_passphrase,
                        )?;
                        Workspace::from_store(target.clone(), store)
                    })();
                    result.map(Some).map_err(|cause| {
                        StorageDiagnostic::new(
                            StorageAction::Restore { backup: source },
                            &target,
                            cause,
                        )
                    })
                })
            }
            ArchiveMode::Closed => return Err("Choose a backup operation first.".into()),
        };
        self.opening = true;
        self.notice("Applying the encrypted Project backup operation…", false);
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.opening = false;
                match result {
                    Ok(restored) => {
                        view.archive.clear(window, cx);
                        if let Some(workspace) = restored {
                            view.workspace = Some(workspace);
                            view.notice("Backup restored for cached access. A trusted current checkpoint is required to publish.", true);
                        } else {
                            view.notice("Encrypted single-Project backup exported.", false);
                        }
                    }
                    Err(error) => view.notice(error.to_string(), true),
                }
                cx.notify();
            });
        }).detach();
        Ok(())
    }
}
