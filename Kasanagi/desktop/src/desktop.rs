// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, FocusHandle, Focusable as _, PathPromptOptions, ScrollHandle, SharedString,
    Window,
};

use kasanagi::identity::ProjectPublicKey;
use kasanagi::project_store::{DraftId, DraftPreview, PageRef, PlanId};
use kasanagi::publication::NoteAnchor;

use crate::workspace::{ProjectOperation, Result, Workspace, project_path};

pub(crate) mod agent;
pub(crate) mod archive;
pub(crate) mod attachment;
mod controls;
pub(crate) mod duress;
mod erase;
pub(crate) mod legacy;
pub(crate) mod mcp;
pub(crate) mod membership;
pub(crate) mod memory;
pub(crate) mod relay;

use agent::{AgentAction, AgentPanel};
use archive::{ArchiveAction, ArchivePanel};
use attachment::{AttachmentAction, AttachmentForm};
use duress::{DuressAction, DuressPanel};
use legacy::{LegacyAction, LegacyPanel};
use mcp::{McpAction, McpPanel};
use membership::{MembershipAction, MembershipPanel};
use memory::{MemoryAction, MemoryPanel};
use relay::{RelayAction, RelayPanel};

pub(crate) struct Desktop {
    pub workspace: Option<Workspace>,
    pub review: Option<DraftPreview>,
    pub fields: Fields,
    pub status: Option<Status>,
    pub opening: bool,
    pub reader_scroll: ScrollHandle,
    pub selected_paragraph: FocusHandle,
    pub audience: FocusHandle,
    pub mcp: McpPanel,
    pub agent: AgentPanel,
    pub membership: MembershipPanel,
    pub memory: MemoryPanel,
    pub relay: RelayPanel,
    pub archive: ArchivePanel,
    pub duress: DuressPanel,
    pub attachment: AttachmentForm,
    pub erase_review: Option<ProjectPublicKey>,
    pub legacy: LegacyPanel,
}

pub(crate) struct Fields {
    pub path: Entity<InputState>,
    pub passphrase: Entity<InputState>,
    pub plan: Entity<InputState>,
    pub page: Entity<InputState>,
    pub paragraph: Entity<TextareaState>,
    pub note: Entity<TextareaState>,
}

pub(crate) struct Status {
    pub text: SharedString,
    pub attention: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Browse,
    Project(ProjectOperation),
    Close,
    CreatePlan,
    CreatePage,
    AddParagraph,
    SelectPlan(PlanId),
    SelectPage(PageRef),
    SelectParagraph(NoteAnchor),
    SelectDraft(DraftId),
    SaveDraft,
    ReanchorDraft,
    Review,
    Cancel,
    Publish,
    Mcp(McpAction),
    Agent(AgentAction),
    Membership(MembershipAction),
    Memory(MemoryAction),
    RequestErase,
    CancelErase,
    ConfirmErase,
    Duress(DuressAction),
    Relay(RelayAction),
    Archive(ArchiveAction),
    Attachment(AttachmentAction),
    Legacy(LegacyAction),
}

impl Desktop {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let fields = Fields {
            path: cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/project.kasanagi")),
            passphrase: cx.new(|cx| InputState::new(window, cx).masked(true)),
            plan: cx.new(|cx| InputState::new(window, cx).placeholder("Plan title")),
            page: cx.new(|cx| InputState::new(window, cx).placeholder("Page title")),
            paragraph: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 8)
                    .placeholder("Write a paragraph")
            }),
            note: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(4, 14)
                    .placeholder("Write a margin note")
            }),
        };
        window.focus(&fields.path.read(cx).focus_handle(cx), cx);
        let owner = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            if let Ok(allowed) = owner.update(cx, |view, cx| view.can_close(cx)) {
                allowed
            } else {
                true
            }
        });
        Self {
            workspace: None,
            review: None,
            fields,
            status: None,
            opening: false,
            reader_scroll: ScrollHandle::new(),
            selected_paragraph: cx.focus_handle(),
            audience: cx.focus_handle(),
            mcp: McpPanel::new(window, cx),
            agent: AgentPanel::new(window, cx),
            membership: MembershipPanel::new(window, cx),
            memory: MemoryPanel::new(window, cx),
            relay: RelayPanel::new(window, cx),
            archive: ArchivePanel::new(window, cx),
            duress: DuressPanel::new(window, cx),
            attachment: AttachmentForm::new(window, cx),
            erase_review: None,
            legacy: LegacyPanel::new(window, cx),
        }
    }

    pub fn dispatch(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        self.status = None;
        if let Err(error) = self.perform(action, window, cx) {
            self.notice(error.to_string(), true);
        }
        cx.notify();
    }

    fn perform(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            Action::Browse => self.browse(window, cx),
            Action::Project(action) => return self.open_project(action, window, cx),
            Action::Close => return self.close_project(window, cx),
            Action::CreatePlan => {
                self.persist_editor(cx)?;
                let title = self.fields.plan.read(cx).value();
                self.project()?.create_plan(&title)?;
                self.fields
                    .plan
                    .update(cx, |field, cx| field.set_value("", window, cx));
                self.plan_selected(window, cx);
            }
            Action::CreatePage => {
                self.persist_editor(cx)?;
                let title = self.fields.page.read(cx).value();
                self.project()?.create_page(&title)?;
                self.fields
                    .page
                    .update(cx, |field, cx| field.set_value("", window, cx));
                self.page_selected(window, cx);
            }
            Action::AddParagraph => {
                self.persist_editor(cx)?;
                let body = self.fields.paragraph.read(cx).value();
                self.project()?.add_paragraph(&body)?;
                self.fields
                    .paragraph
                    .update(cx, |field, cx| field.set_value("", window, cx));
                self.focus_note(window, cx);
            }
            Action::SelectPlan(id) => {
                self.persist_editor(cx)?;
                self.project()?.select_plan(id)?;
                self.plan_selected(window, cx);
            }
            Action::SelectPage(id) => {
                self.persist_editor(cx)?;
                self.project()?.select_page(id)?;
                self.page_selected(window, cx);
            }
            Action::SelectParagraph(anchor) => {
                self.persist_editor(cx)?;
                self.project()?.select_paragraph(anchor)?;
                self.focus_note(window, cx);
            }
            Action::SelectDraft(id) => {
                self.persist_editor(cx)?;
                self.project()?.select_draft(id)?;
                self.focus_note(window, cx);
            }
            Action::SaveDraft => {
                let body = self.fields.note.read(cx).value();
                self.project()?.save_draft(&body)?;
                self.notice("Draft saved on this device.", false);
                window.focus(&self.fields.note.read(cx).focus_handle(cx), cx);
            }
            Action::ReanchorDraft => {
                self.persist_editor(cx)?;
                self.project()?.reanchor_draft()?;
                self.notice("Draft now refers to the selected paragraph version.", false);
                self.focus_note(window, cx);
            }
            Action::Review => {
                let body = self.fields.note.read(cx).value();
                if body.trim().is_empty() {
                    return Err("Write a note before reviewing its audience.".into());
                }
                let project = self.project()?;
                let draft = project.save_draft(&body)?;
                self.review = Some(project.preview(draft)?);
                window.focus(&self.audience, cx);
            }
            Action::Cancel => {
                self.review = None;
                self.notice(
                    "Review cancelled. The draft is saved on this device.",
                    false,
                );
                self.focus_note(window, cx);
            }
            Action::Publish => {
                let review = self
                    .review
                    .take()
                    .ok_or("Review the readers before publishing.")?;
                if let Err(error) = self.project()?.publish(&review) {
                    self.focus_note(window, cx);
                    return Err(error);
                }
                if self
                    .project()?
                    .select_paragraph(review.draft().anchor)
                    .is_err()
                {
                    self.notice(
                        "Note published. Select the paragraph again to refresh its notes.",
                        true,
                    );
                    self.load_note(window, cx);
                    return Ok(());
                }
                self.load_note(window, cx);
                self.notice("Margin note published to the local Project.", false);
                window.focus(&self.selected_paragraph, cx);
            }
            Action::Mcp(action) => return self.run_mcp(action, window, cx),
            Action::Agent(action) => return self.run_agent(action, window, cx),
            Action::Membership(action) => return self.run_membership(action, window, cx),
            Action::Memory(action) => return self.run_memory(action, window, cx),
            Action::RequestErase => return self.review_erase(window, cx),
            Action::CancelErase => self.cancel_erase(window, cx),
            Action::ConfirmErase => return self.confirm_erase(window, cx),
            Action::Duress(action) => return self.run_duress(action, window, cx),
            Action::Relay(action) => return self.run_relay(action, window, cx),
            Action::Archive(action) => return self.run_archive(action, window, cx),
            Action::Attachment(action) => return self.run_attachment(action, window, cx),
            Action::Legacy(action) => return self.run_legacy(action, window, cx),
        }
        Ok(())
    }

    fn project(&mut self) -> Result<&mut Workspace> {
        self.workspace
            .as_mut()
            .ok_or_else(|| "Open a Project first.".into())
    }

    fn open_project(
        &mut self,
        action: ProjectOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if self.opening {
            return Ok(());
        }
        let selected = project_path(&self.fields.path.read(cx).value())?;
        let passphrase = self.fields.passphrase.read(cx).unmask_value().to_string();
        self.fields
            .passphrase
            .update(cx, |field, cx| field.set_value("", window, cx));
        if passphrase.is_empty() {
            window.focus(&self.fields.passphrase.read(cx).focus_handle(cx), cx);
            return Err("Enter the Project passphrase.".into());
        }
        let passphrase = secrecy::SecretString::from(passphrase);
        self.opening = true;
        self.notice("Unlocking Project…", false);
        let work =
            cx.background_spawn(async move { Workspace::open(selected, passphrase, action) });
        cx.spawn_in(window, async move |this, cx| {
            let result = work.await;
            if this
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match result {
                        Ok(workspace) => {
                            let cache = workspace.cache_only;
                            view.agent.clear();
                            view.workspace = Some(workspace);
                            if cache {
                                view.notice("Cached access only. Reopen with trusted Project state to publish.", true);
                            } else {
                                view.notice("Project unlocked on this device.", false);
                            }
                            window.focus(&view.fields.plan.read(cx).focus_handle(cx), cx);
                        }
                        Err(error) => {
                            view.notice(error.to_string(), true);
                            window.focus(&view.fields.passphrase.read(cx).focus_handle(cx), cx);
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

    fn browse(&self, window: &Window, cx: &mut Context<Self>) {
        let request = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open Project file".into()),
        });
        cx.spawn_in(window, async move |owner, cx| {
            let selected = match request.await {
                Ok(Ok(Some(files))) => files.into_iter().next(),
                Ok(Ok(None)) => return,
                Ok(Err(_)) | Err(_) => {
                    if owner
                        .update_in(cx, |view, _, cx| {
                            view.notice(
                                "File picker unavailable. Enter the Project file path.",
                                true,
                            );
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                    return;
                }
            };
            if let Some(selected) = selected {
                if owner
                    .update_in(cx, |view, window, cx| {
                        if let Some(path) = selected.to_str() {
                            view.fields.path.update(cx, |field, cx| {
                                field.set_value(path.to_owned(), window, cx)
                            });
                            window.focus(&view.fields.passphrase.read(cx).focus_handle(cx), cx);
                        } else {
                            view.notice(
                                "Use a Project file whose path can be displayed as text.",
                                true,
                            );
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
    }

    fn persist_editor(&mut self, cx: &Context<Self>) -> Result<()> {
        let Some(workspace) = self.workspace.as_mut() else {
            return Ok(());
        };
        let Some(margin) = workspace.margin.as_ref() else {
            return Ok(());
        };
        let field = self.fields.note.read(cx).value();
        if !field.trim().is_empty() || margin.restored_draft.is_some() {
            workspace.save_draft(&field)?;
        }
        Ok(())
    }

    fn can_close(&mut self, cx: &mut Context<Self>) -> bool {
        if self.opening {
            return false;
        }
        match self.persist_editor(cx).and_then(|()| self.revoke_mcp()) {
            Ok(()) => {
                self.agent.clear();
                true
            }
            Err(error) => {
                self.notice(error.to_string(), true);
                cx.notify();
                false
            }
        }
    }

    fn plan_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_selection(window, cx);
        window.focus(&self.fields.page.read(cx).focus_handle(cx), cx);
    }

    fn page_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_selection(window, cx);
        window.focus(&self.fields.paragraph.read(cx).focus_handle(cx), cx);
    }

    fn clear_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.attachment.clear(window, cx);
        self.reader_scroll = ScrollHandle::new();
        self.fields
            .paragraph
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.fields
            .note
            .update(cx, |field, cx| field.set_value("", window, cx));
    }

    fn focus_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.attachment.clear(window, cx);
        self.load_note(window, cx);
        window.focus(&self.fields.note.read(cx).focus_handle(cx), cx);
    }

    fn load_note(&self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self
            .workspace
            .as_ref()
            .and_then(|workspace| workspace.margin.as_ref())
            .and_then(|margin| margin.current_draft());
        let body = draft.map_or_else(String::new, |draft| draft.body.clone());
        self.fields
            .note
            .update(cx, |field, cx| field.set_value(body, window, cx));
    }

    fn notice(&mut self, text: impl Into<SharedString>, attention: bool) {
        self.status = Some(Status {
            text: text.into(),
            attention,
        });
    }
}
