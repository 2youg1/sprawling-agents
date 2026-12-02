// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Arc;

use gpui_kit::{AppContext as _, Context, Focusable as _, Window};

use crate::workspace::Result;

use super::Desktop;
use super::mcp::McpStage;

impl Desktop {
    pub(super) fn review_erase(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        self.erase_review = Some(self.project()?.device);
        window.focus(&self.audience, cx);
        Ok(())
    }

    pub(super) fn cancel_erase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.erase_review = None;
        let focus = if self.workspace.as_ref().is_some_and(|w| w.margin.is_some()) {
            self.selected_paragraph.clone()
        } else {
            self.fields.plan.read(cx).focus_handle(cx)
        };
        window.focus(&focus, cx);
    }

    pub(super) fn confirm_erase(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let selected = self
            .erase_review
            .take()
            .ok_or("Review this Project’s local erase first.")?;
        if !self
            .workspace
            .as_ref()
            .is_some_and(|w| w.device == selected)
        {
            return Err(
                "The selected Project changed. Review the current Project before erasing.".into(),
            );
        }
        self.erase_project(window, cx);
        Ok(())
    }

    fn erase_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(workspace) = self.workspace.take() else {
            return;
        };
        let agent = self.agent.stop_for_erase();
        let session = match std::mem::replace(&mut self.mcp.stage, McpStage::Closed) {
            McpStage::Running(session) => Some(session),
            _ => None,
        };
        self.opening = true;
        self.review = None;
        self.clear_selection(window, cx);
        self.membership.clear(window, cx);
        self.relay.clear(window, cx);
        self.archive.clear(window, cx);
        self.duress.clear(window, cx);
        self.legacy.clear(window, cx);
        self.memory.clear(window, cx);
        self.fields
            .plan
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.fields
            .page
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.mcp
            .target
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.notice("Erasing this Project’s local content…", false);
        cx.notify();
        let work = cx.background_spawn(async move {
            if let Some(agent) = agent {
                agent.wait()?;
            }
            if let Some(session) = session {
                session.shut_down(&workspace)?;
            }
            let store = Arc::try_unwrap(workspace.store)
                .map_err(
                    |_| "Another local session still holds the Project. Reopen before retrying.",
                )?
                .into_inner()
                .map_err(|_| "The local store is unavailable. Reopen before retrying.")?;
            store.erase_local()?;
            Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match result {
                        Ok(()) => view.notice("This Project’s local content was erased.", false),
                        Err(error) => {
                            view.notice(format!("Local erase could not be verified. {error}"), true)
                        }
                    }
                    window.focus(&view.fields.path.read(cx).focus_handle(cx), cx);
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        })
        .detach();
    }
}
