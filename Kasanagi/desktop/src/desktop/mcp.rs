// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Arc;

use gpui_kit::component::input::InputState;
use gpui_kit::{AppContext as _, Context, Entity, FocusHandle, Focusable as _, Window};

use crate::mcp_session::{LocalSession, SessionReview};
use crate::workspace::Result;

use super::Desktop;

pub(crate) struct McpPanel {
    pub target: Entity<InputState>,
    pub review_focus: FocusHandle,
    pub stage: McpStage,
}

pub(crate) enum McpStage {
    Closed,
    ChooseClient,
    Reviewing(SessionReview),
    Running(LocalSession),
}

#[derive(Clone, Copy)]
pub(crate) enum McpAction {
    Configure,
    Review,
    Launch,
    Cancel,
    End,
}

impl McpPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            target: cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/mcp-client")),
            review_focus: cx.focus_handle(),
            stage: McpStage::Closed,
        }
    }

    pub fn editing(&self) -> bool {
        matches!(self.stage, McpStage::ChooseClient | McpStage::Reviewing(_))
    }
}

impl Desktop {
    pub(super) fn run_mcp(
        &mut self,
        action: McpAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            McpAction::Configure => {
                if self.agent.busy() {
                    return Err("End the current local Agent task first.".into());
                }
                self.persist_editor(cx)?;
                self.mcp.stage = McpStage::ChooseClient;
                window.focus(&self.mcp.target.read(cx).focus_handle(cx), cx);
            }
            McpAction::Review => {
                let target = self.mcp.target.read(cx).value();
                let preview = SessionReview::prepare(self.project()?, &target)?;
                self.mcp.stage = McpStage::Reviewing(preview);
                window.focus(&self.mcp.review_focus, cx);
            }
            McpAction::Launch => return self.launch_mcp(window, cx),
            McpAction::Cancel => {
                self.close_mcp(window, cx)?;
                self.focus_note(window, cx);
            }
            McpAction::End => {
                self.close_mcp(window, cx)?;
                self.focus_note(window, cx);
                self.notice("Local MCP session ended.", false);
            }
        }
        Ok(())
    }

    fn launch_mcp(&mut self, window: &Window, cx: &mut Context<Self>) -> Result<()> {
        let store = Arc::clone(
            &self
                .workspace
                .as_ref()
                .ok_or("Open a Project first.")?
                .store,
        );
        let McpStage::Reviewing(preview) = std::mem::replace(&mut self.mcp.stage, McpStage::Closed)
        else {
            return Err("Review the local MCP client and selected paragraph first.".into());
        };
        self.opening = true;
        self.notice("Checking local MCP isolation…", false);
        let work = cx.background_spawn(async move {
            let result = preview.start(&store);
            (preview, result)
        });
        cx.spawn_in(window, async move |owner, cx| {
            let (preview, outcome) = work.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match outcome {
                        Ok(session) => {
                            view.mcp.stage = McpStage::Running(session);
                            view.notice(
                                "Isolated local MCP session started for the reviewed paragraph.",
                                false,
                            );
                            window.focus(&view.selected_paragraph, cx);
                        }
                        Err(error) => {
                            view.mcp.stage = McpStage::Reviewing(preview);
                            view.notice(error.to_string(), true);
                            window.focus(&view.mcp.review_focus, cx);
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

    pub(super) fn close_mcp(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        self.revoke_mcp()?;
        self.mcp
            .target
            .update(cx, |target, cx| target.set_value("", window, cx));
        Ok(())
    }

    pub(super) fn revoke_mcp(&mut self) -> Result<()> {
        if let McpStage::Running(session) = &mut self.mcp.stage {
            let project = self.workspace.as_ref().ok_or("Open a Project first.")?;
            session.stop(project)?;
        }
        self.mcp.stage = McpStage::Closed;
        Ok(())
    }
}
