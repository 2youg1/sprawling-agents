// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{AppContext as _, Context, Entity, FocusHandle, Focusable as _, Window};
use kasanagi::project_store::MemoryPreview;

use crate::workspace::Result;

use super::Desktop;

#[derive(Clone, Copy)]
pub(crate) enum MemoryAction {
    Open,
    Preview,
    Back,
    Import,
    Cancel,
}

pub(crate) enum MemoryStage {
    Closed,
    Editing,
    Reviewing(MemoryPreview),
}

pub(crate) struct MemoryPanel {
    pub source: Entity<InputState>,
    pub passage: Entity<TextareaState>,
    pub stage: MemoryStage,
    pub entry_focus: FocusHandle,
    pub review_focus: FocusHandle,
}

impl MemoryPanel {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            source: cx.new(|cx| InputState::new(window, cx).placeholder("Personal notes")),
            passage: cx.new(|cx| TextareaState::new(window, cx).auto_grow(4, 14)),
            stage: MemoryStage::Closed,
            entry_focus: cx.focus_handle(),
            review_focus: cx.focus_handle(),
        }
    }

    pub(crate) fn visible(&self) -> bool {
        !matches!(self.stage, MemoryStage::Closed)
    }

    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.stage = MemoryStage::Closed;
        self.source
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.passage
            .update(cx, |field, cx| field.set_value("", window, cx));
    }
}

impl Desktop {
    pub(super) fn run_memory(
        &mut self,
        action: MemoryAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            MemoryAction::Open => {
                self.persist_editor(cx)?;
                self.project()?
                    .plan
                    .ok_or("Select a plan to import a passage.")?;
                self.memory.stage = MemoryStage::Editing;
                window.focus(&self.memory.source.read(cx).focus_handle(cx), cx);
            }
            MemoryAction::Preview => {
                let label = self.memory.source.read(cx).value();
                let passage = self.memory.passage.read(cx).value();
                let workspace = self.project()?;
                let plan = workspace.plan.ok_or("Select a plan to import a passage.")?;
                let review = workspace
                    .with_store(|store| Ok(store.preview_memory(plan, &label, &passage)?))?;
                self.memory.stage = MemoryStage::Reviewing(review);
                window.focus(&self.memory.review_focus, cx);
            }
            MemoryAction::Back => {
                self.memory.stage = MemoryStage::Editing;
                window.focus(&self.memory.passage.read(cx).focus_handle(cx), cx);
            }
            MemoryAction::Cancel => {
                self.memory.clear(window, cx);
                window.focus(&self.memory.entry_focus, cx);
            }
            MemoryAction::Import => self.import_memory(window, cx)?,
        }
        Ok(())
    }

    fn import_memory(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let MemoryStage::Reviewing(review) =
            std::mem::replace(&mut self.memory.stage, MemoryStage::Editing)
        else {
            return Err("Review the exact passage before importing it.".into());
        };
        window.focus(&self.memory.passage.read(cx).focus_handle(cx), cx);
        let workspace = self.project()?;
        let imported = workspace.with_store(|store| Ok(store.import_memory(review)?))?;
        workspace.pages.push(imported.page);
        workspace.page = workspace.pages.last().map(|page| page.id);
        let anchor = imported.passage.anchor;
        workspace.paragraphs = vec![imported.passage];
        workspace.margin = None;
        self.memory.clear(window, cx);
        self.clear_selection(window, cx);
        if self.project()?.select_paragraph(anchor).is_err() {
            self.notice(
                "Private passage imported. Select it again to open its margin.",
                true,
            );
            return Ok(());
        }
        self.notice("Private passage imported for this Project device. Review it before granting Agent access.", false);
        window.focus(&self.selected_paragraph, cx);
        Ok(())
    }
}
