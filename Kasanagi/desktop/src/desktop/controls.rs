// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::Disableable as _;
use gpui_kit::component::button::Button;
use gpui_kit::{Context, ElementId, Focusable as _, SharedString, Window};

use crate::workspace::Result;

use super::agent::AgentStage;
use super::relay::RelayAction;
use super::{Action, Desktop};

#[derive(Clone, Copy)]
pub(super) enum CloseTarget {
    Project,
    Window,
}

impl Desktop {
    pub(super) fn close_project(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        self.request_close(CloseTarget::Project, window, cx)
            .map(drop)
    }

    pub(super) fn can_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.request_close(CloseTarget::Window, window, cx) {
            Ok(ready) => ready,
            Err(error) => {
                self.notice(error.to_string(), true);
                cx.notify();
                false
            }
        }
    }

    fn request_close(
        &mut self,
        target: CloseTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool> {
        if self.opening {
            return Ok(false);
        }
        if self.agent.defer_close(target) {
            self.notice(
                "Stopping the local Agent task before closing the Project…",
                false,
            );
            cx.notify();
            return Ok(false);
        }
        self.finish_close(target, window, cx)?;
        Ok(true)
    }

    pub(super) fn finish_requested_close(
        &mut self,
        target: CloseTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.finish_close(target, window, cx) {
            Ok(()) if matches!(target, CloseTarget::Window) => window.remove_window(),
            Ok(()) => {}
            Err(error) => self.notice(error.to_string(), true),
        }
    }

    fn finish_close(
        &mut self,
        target: CloseTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        self.persist_editor(cx)?;
        match target {
            CloseTarget::Project => self.close_mcp(window, cx)?,
            CloseTarget::Window => self.revoke_mcp()?,
        }
        self.agent.stage = AgentStage::Closed;
        self.agent.recent = None;
        self.workspace = None;
        if matches!(target, CloseTarget::Window) {
            return Ok(());
        }
        self.membership.clear(window, cx);
        self.memory.clear(window, cx);
        self.relay.clear(window, cx);
        self.archive.clear(window, cx);
        self.duress.clear(window, cx);
        self.legacy.clear(window, cx);
        self.repository.clear(window, cx);
        self.reading_scroll = Default::default();
        self.review = None;
        self.erase_review = None;
        self.clear_selection(window, cx);
        self.fields
            .plan
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.fields
            .page
            .update(cx, |field, cx| field.set_value("", window, cx));
        window.focus(&self.fields.path.read(cx).focus_handle(cx), cx);
        self.notice("Project closed.", false);
        Ok(())
    }

    fn control(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Button {
        Button::new(id)
            .outline()
            .label(label)
            .on_click(cx.listener(move |view, _, window, cx| {
                view.dispatch(action, window, cx);
            }))
    }

    pub fn action_button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Button {
        let review_blocks = self.review.is_some()
            && !matches!(action, Action::Publish | Action::Cancel | Action::Close);
        let mcp_blocks = self.mcp.editing() && !matches!(action, Action::Mcp(_) | Action::Close);
        let agent_blocks =
            self.agent.overlay() && !matches!(action, Action::Agent(_) | Action::Close);
        let membership_blocks =
            self.membership.visible() && !matches!(action, Action::Membership(_) | Action::Close);
        let cache_blocks = self
            .workspace
            .as_ref()
            .is_some_and(|workspace| workspace.cache_only)
            && (matches!(
                action,
                Action::CreatePlan
                    | Action::CreatePage
                    | Action::AddParagraph
                    | Action::Review
                    | Action::Publish
                    | Action::Mcp(_)
                    | Action::Agent(_)
                    | Action::Membership(_)
                    | Action::Memory(_)
                    | Action::Legacy(_)
                    | Action::Repository(_)
                    | Action::Duress(_)
                    | Action::RequestErase
            ) || matches!(action, Action::Relay(operation) if !matches!(operation, RelayAction::Open(None) | RelayAction::Close)));
        let relay_blocks =
            self.relay.visible && !matches!(action, Action::Relay(_) | Action::Close);
        let legacy_blocks =
            self.legacy.visible() && !matches!(action, Action::Legacy(_) | Action::Close);
        let memory_blocks =
            self.memory.visible() && !matches!(action, Action::Memory(_) | Action::Close);
        let repository_blocks =
            self.repository.visible() && !matches!(action, Action::Repository(_) | Action::Close);
        let archive_blocks =
            self.archive.visible() && !matches!(action, Action::Archive(_) | Action::Close);
        let duress_blocks =
            self.duress.visible && !matches!(action, Action::Duress(_) | Action::Close);
        let erase_blocks = self.erase_review.is_some()
            && !matches!(
                action,
                Action::CancelErase | Action::ConfirmErase | Action::Close
            );
        Self::control(id, label, action, cx).disabled(
            self.opening
                || self.agent.closing()
                || review_blocks
                || mcp_blocks
                || agent_blocks
                || membership_blocks
                || cache_blocks
                || relay_blocks
                || memory_blocks
                || repository_blocks
                || legacy_blocks
                || archive_blocks
                || duress_blocks
                || erase_blocks,
        )
    }
}
