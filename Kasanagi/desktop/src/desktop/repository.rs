// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;
use std::sync::Arc;

use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, Focusable as _, PathPromptOptions, Window,
};
use kasanagi::project_store::RepositoryPreview;

use crate::workspace::Result;

use super::Desktop;

#[derive(Clone, Copy)]
pub(crate) enum RepositoryAction {
    Open,
    Browse,
    Preview,
    Confirm,
    Back,
    Cancel,
}

pub(crate) struct RepositoryPanel {
    pub path: Entity<InputState>,
    pub entry_focus: FocusHandle,
    pub review: Option<RepositoryPreview>,
    open: bool,
}

impl RepositoryPanel {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            path: cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/repository")),
            entry_focus: cx.focus_handle(),
            review: None,
            open: false,
        }
    }

    pub(crate) fn visible(&self) -> bool {
        self.open
    }

    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.open = false;
        self.review = None;
        self.path
            .update(cx, |field, cx| field.set_value("", window, cx));
    }

    fn focus_path(&self, window: &mut Window, cx: &mut Context<Desktop>) {
        window.focus(&self.path.read(cx).focus_handle(cx), cx);
    }
}

impl Desktop {
    pub(super) fn run_repository(
        &mut self,
        action: RepositoryAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            RepositoryAction::Open => {
                self.persist_editor(cx)?;
                self.project()?.page.ok_or("Select a Project page first.")?;
                self.repository.open = true;
                self.repository.focus_path(window, cx);
            }
            RepositoryAction::Browse => self.browse_repository(window, cx),
            RepositoryAction::Preview => self.preview_repository(window, cx)?,
            RepositoryAction::Confirm => self.confirm_repository(window, cx)?,
            RepositoryAction::Back => {
                self.repository.review = None;
                self.repository.focus_path(window, cx);
            }
            RepositoryAction::Cancel => {
                self.repository.clear(window, cx);
                window.focus(&self.repository.entry_focus, cx);
            }
        }
        Ok(())
    }

    fn browse_repository(&self, window: &Window, cx: &mut Context<Self>) {
        let request = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose the Git repository folder".into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            let Ok(Ok(Some(paths))) = request.await else {
                return;
            };
            let Some(path) = paths.first().and_then(|path| path.to_str()) else {
                return;
            };
            let _updated = owner.update_in(cx, |view, window, cx| {
                if view.repository.visible() && view.repository.review.is_none() && !view.opening {
                    view.repository.path.update(cx, |field, cx| {
                        field.set_value(path.to_owned(), window, cx);
                    });
                    view.repository.focus_path(window, cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn preview_repository(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let input = self.repository.path.read(cx).value();
        let path = Path::new(input.trim()).to_path_buf();
        if !path.is_absolute() {
            return Err("Choose a Git repository folder or enter its absolute path.".into());
        }
        let workspace = self.project()?;
        let page = workspace.page.ok_or("Select a Project page first.")?;
        let store = Arc::clone(&workspace.store);
        self.opening = true;
        let work = cx.background_spawn(async move {
            let store = store.lock().map_err(|_| "Reopen the Project.")?;
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(
                store.preview_repository(page, &path)?,
            )
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.opening = false;
                match result {
                    Ok(selection) => {
                        view.repository.review = Some(selection);
                        window.focus(&view.audience, cx);
                    }
                    Err(error) => {
                        view.notice(error.to_string(), true);
                        view.repository.focus_path(window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }

    fn confirm_repository(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let store = Arc::clone(&self.project()?.store);
        let review = self
            .repository
            .review
            .take()
            .ok_or("Review the exact repository summary first.")?;
        self.opening = true;
        let work = cx.background_spawn(async move {
            let mut store = store.lock().map_err(|_| "Reopen the Project.")?;
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(store.import_repository(&review)?)
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.opening = false;
                match result {
                    Ok(paragraph) => {
                        let selected = view.project().and_then(|workspace| {
                            let page = workspace.page.ok_or("Select a Project page first.")?;
                            workspace.select_page(page)?;
                            workspace.select_paragraph(paragraph.anchor)
                        });
                        view.repository.clear(window, cx);
                        view.attachment.clear(window, cx);
                        view.load_note(window, cx);
                        if selected.is_ok() {
                            window.focus(&view.selected_paragraph, cx);
                            view.notice(
                                "Repository summary added. Review an Agent task from its margin.",
                                false,
                            );
                        } else {
                            window.focus(&view.repository.entry_focus, cx);
                            view.notice(
                                "Repository summary added. Reopen the page to find its margin.",
                                true,
                            );
                        }
                    }
                    Err(error) => {
                        view.notice(error.to_string(), true);
                        view.repository.focus_path(window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
}
