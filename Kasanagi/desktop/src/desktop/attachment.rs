// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use gpui_kit::component::input::InputState;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, PathPromptOptions, Window};
use kasanagi::group::MAX_ATTACHMENT_BYTES;

use crate::workspace::{Result, project_path};

use super::Desktop;

pub(crate) struct AttachmentForm {
    pub path: Entity<InputState>,
    pub expanded: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum AttachmentAction {
    Configure,
    Browse,
    Attach,
    Remove,
    IncludePassage(bool),
    Cancel,
}

impl AttachmentForm {
    pub fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            path: cx.new(|cx| InputState::new(window, cx)),
            expanded: false,
        }
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.path
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.expanded = false;
    }
}

impl Desktop {
    pub(super) fn run_attachment(
        &mut self,
        action: AttachmentAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            AttachmentAction::Configure => {
                if self
                    .workspace
                    .as_ref()
                    .and_then(|w| w.margin.as_ref())
                    .is_none()
                {
                    return Err("Select a paragraph first.".into());
                }
                self.attachment.expanded = true;
                window.focus(&self.attachment.path.read(cx).focus_handle(cx), cx);
            }
            AttachmentAction::Browse => self.choose_attachment(window, cx),
            AttachmentAction::Attach => return self.attach_file(window, cx),
            AttachmentAction::IncludePassage(include) => {
                let body = self.fields.note.read(cx).value();
                let workspace = self.project()?;
                let draft = workspace.save_draft(&body)?;
                workspace.with_store(|store| Ok(store.set_draft_passage(draft, include)?))?;
                workspace.select_draft(draft)?;
            }
            AttachmentAction::Remove => {
                self.persist_editor(cx)?;
                let workspace = self.project()?;
                let draft = workspace
                    .margin
                    .as_ref()
                    .and_then(|margin| margin.restored_draft)
                    .ok_or("Open a saved draft first.")?;
                workspace.with_store(|store| Ok(store.remove_draft_file(draft)?))?;
                workspace.select_draft(draft)?;
                self.notice("Attachment removed from this draft.", false);
            }
            AttachmentAction::Cancel => {
                self.attachment.clear(window, cx);
                window.focus(&self.fields.note.read(cx).focus_handle(cx), cx);
            }
        }
        Ok(())
    }

    fn choose_attachment(&self, window: &Window, cx: &mut Context<Self>) {
        let pick = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose one local attachment".into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            let selection = pick.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    if !view.attachment.expanded {
                        return;
                    }
                    match selection {
                        Ok(Ok(Some(files))) => {
                            if let Some(path) = files.first().and_then(|file| file.to_str()) {
                                view.attachment.path.update(cx, |input, cx| {
                                    input.set_value(path.to_owned(), window, cx)
                                });
                            } else {
                                view.notice(
                                    "Choose a file path that can be displayed as text.",
                                    true,
                                );
                            }
                        }
                        Ok(Ok(None)) => (),
                        _ => view.notice(
                            "File picker unavailable. Enter the attachment file path.",
                            true,
                        ),
                    }
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        })
        .detach();
    }

    fn attach_file(&mut self, window: &Window, cx: &mut Context<Self>) -> Result<()> {
        let path = project_path(&self.attachment.path.read(cx).value())?;
        let body = self.fields.note.read(cx).value();
        let workspace = self.project()?;
        let draft = workspace.save_draft(&body)?;
        let store = Arc::clone(&workspace.store);
        self.opening = true;
        self.notice("Copying the attachment into this encrypted draft…", false);
        let work = cx.background_spawn(async move {
            let (name, content) = read_attachment(&path)?;
            store
                .lock()
                .map_err(|_| "Reopen the Project to attach the file.")?
                .attach_draft_file(draft, &name, &content)?;
            Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match result.and_then(|()| view.project()?.select_draft(draft)) {
                        Ok(()) => {
                            view.attachment.clear(window, cx);
                            view.notice("Attachment copied into the encrypted draft.", false);
                            window.focus(&view.fields.note.read(cx).focus_handle(cx), cx);
                        }
                        Err(error) => view.notice(error.to_string(), true),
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
}

fn read_attachment(path: &Path) -> Result<(String, Vec<u8>)> {
    let name = path
        .file_name()
        .and_then(|part| part.to_str())
        .ok_or("Choose a file with a text filename.")?;
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Err("Choose a regular local file.".into());
    }
    let limit = u64::try_from(MAX_ATTACHMENT_BYTES)?
        .checked_add(1)
        .ok_or("Attachment length is unavailable.")?;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(limit)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_ATTACHMENT_BYTES {
        return Err(
            format!("Choose an attachment of at most {MAX_ATTACHMENT_BYTES} bytes.").into(),
        );
    }
    Ok((name.to_owned(), bytes))
}
