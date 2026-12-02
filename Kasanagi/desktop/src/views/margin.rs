// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::{Disableable as _, Selectable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, div, px};

use kasanagi::project_store::{DraftOrigin, DraftPreview};

use crate::desktop::agent::AgentAction;
use crate::desktop::mcp::{McpAction, McpStage};
use crate::desktop::relay::RelayAction;
use crate::desktop::{Action, Desktop};
use crate::mcp_session::SESSION_SECONDS;
use crate::workspace::{Margin, REVIEW_SECONDS, Workspace};

use super::attachment::attachment_summary;
use super::{Palette, ReadingFocus, field_label, readable, section_title};

impl Desktop {
    pub(super) fn margin_view(
        &self,
        workspace: &Workspace,
        palette: Palette,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let content = match (&self.review, &workspace.margin) {
            (Some(review), Some(_)) => self
                .review_view(review, workspace, palette, cx)
                .into_any_element(),
            (None, Some(margin))
                if self.agent.overlay() || self.agent.running_for(margin.anchor) =>
            {
                self.agent_view(palette, cx)
            }
            (None, Some(_)) if self.mcp.editing() => self.mcp_view(palette, cx).into_any_element(),
            (None, Some(margin)) => self.editor_view(margin, workspace, palette, cx),
            (_, None) => div()
                .text_color(palette.quiet)
                .child("Select a paragraph to read or write its margin notes.")
                .into_any_element(),
        };

        div()
            .id("margin")
            .p_5()
            .flex()
            .flex_col()
            .gap_3()
            .bg(palette.margin)
            .when(narrow, |view| view.w_full().flex_none().border_t_1())
            .when(!narrow, |view| {
                view.w(px(340.0))
                    .flex_none()
                    .border_l_1()
                    .overflow_y_scroll()
            })
            .border_color(palette.border)
            .child(section_title("Margin notes"))
            .child(content)
    }

    fn editor_view(
        &self,
        margin: &Margin,
        workspace: &Workspace,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let published = margin
            .notes
            .iter()
            .enumerate()
            .map(|(index, note)| {
                let device = if note.author == workspace.device {
                    "This device".to_owned()
                } else {
                    note.author.fingerprint()
                };
                let author = if matches!(note.origin, DraftOrigin::Agent) {
                    format!("{device} · Agent-assisted")
                } else {
                    device
                };
                div()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        readable(("note-author", index), Role::Paragraph, author)
                            .text_xs()
                            .text_color(palette.quiet),
                    )
                    .child(
                        readable(("note-body", index), Role::Paragraph, note.body.clone())
                            .line_height(px(22.0)),
                    )
                    .when(
                        note.author == workspace.device && !workspace.cache_only,
                        |view| {
                            view.child(
                                div().child(
                                    self.action_button(
                                        ("deliver-note", index),
                                        "Deliver this note",
                                        Action::Relay(RelayAction::Open(Some(note.request_key()))),
                                        cx,
                                    )
                                    .ghost()
                                    .accessibility_label(
                                        format!("Deliver published note {}", index + 1),
                                    ),
                                ),
                            )
                        },
                    )
            })
            .collect::<Vec<_>>();
        let available = margin
            .drafts
            .iter()
            .filter(|draft| !draft.published)
            .collect::<Vec<_>>();
        let current = margin.current_draft();
        let stale = current.is_some_and(|draft| draft.anchor != margin.anchor);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(published)
            .when(available.len() > 1, |view| {
                view.child(field_label("Saved drafts")).children(
                    available.into_iter().enumerate().map(|(index, draft)| {
                        self.action_button(
                            ("draft", index),
                            format!("Draft {}", index + 1),
                            Action::SelectDraft(draft.id),
                            cx,
                        )
                        .ghost()
                        .selected(Some(draft.id) == margin.restored_draft)
                    }),
                )
            })
            .child(field_label(
                if current.is_some_and(|draft| matches!(draft.origin, DraftOrigin::Agent)) {
                    "Agent draft"
                } else {
                    "Draft"
                },
            ))
            .child(
                div()
                    .id("draft-reveal")
                    .anchor_scroll(Some(self.reading_scroll.anchor(ReadingFocus::Draft)))
                    .child(Textarea::new(&self.fields.note).aria_label(
                        if current.is_some_and(|draft| matches!(draft.origin, DraftOrigin::Agent)) {
                            "Agent draft"
                        } else {
                            "Margin note draft"
                        },
                    )),
            )
            .when(!workspace.cache_only, |view| {
                view.child(self.attachment_editor(
                    margin.attachment.as_ref(),
                    margin.include_passage,
                    palette,
                    cx,
                ))
            })
            .when(stale, |view| {
                view.child(
                    div()
                        .text_sm()
                        .text_color(palette.warning)
                        .child("The saved draft refers to a previous paragraph version."),
                )
                .child(self.action_button(
                    "reanchor-draft",
                    "Use this paragraph version",
                    Action::ReanchorDraft,
                    cx,
                ))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(self.action_button("save-draft", "Save draft", Action::SaveDraft, cx))
                    .child(
                        self.action_button("review-note", "Review readers", Action::Review, cx)
                            .primary()
                            .disabled(stale),
                    ),
            )
            .when(
                matches!(self.mcp.stage, McpStage::Closed)
                    && !self.agent.busy()
                    && !workspace.cache_only,
                |view| {
                    view.child(
                        self.action_button(
                            "configure-local-mcp",
                            "Start local MCP session",
                            Action::Mcp(McpAction::Configure),
                            cx,
                        )
                        .ghost(),
                    )
                    .child(
                        self.action_button(
                            "configure-agent-task",
                            "Run local Agent task",
                            Action::Agent(AgentAction::Configure),
                            cx,
                        )
                        .ghost(),
                    )
                    .child(
                        self.action_button(
                            "review-agent-results",
                            "Review Agent results",
                            Action::Agent(AgentAction::Results),
                            cx,
                        )
                        .ghost(),
                    )
                },
            )
            .into_any_element()
    }

    fn review_view(
        &self,
        review: &DraftPreview,
        workspace: &Workspace,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("audience-review")
            .anchor_scroll(Some(self.reading_scroll.anchor(ReadingFocus::Audience)))
            .track_focus(&self.audience)
            .flex()
            .flex_col()
            .gap_3()
            .child(section_title("Review readers"))
            .child(
                readable(
                    "reviewed-note",
                    Role::Paragraph,
                    review.draft().body.clone(),
                )
                .p_3()
                .rounded_md()
                .border_1()
                .border_color(palette.border)
                .bg(palette.raised)
                .line_height(px(22.0)),
            )
            .child(
                readable("fixed-audience", Role::Heading, "Fixed audience")
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM),
            )
            .when_some(review.original_passage(), |view, passage| {
                view.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .bg(palette.raised)
                        .rounded_md()
                        .child(field_label("Original paragraph included"))
                        .child(readable(
                            "review-original-paragraph",
                            Role::Paragraph,
                            passage.to_owned(),
                        )),
                )
            })
            .when_some(review.attachment(), |view, attachment| {
                view.child(attachment_summary(attachment, palette))
            })
            .children(review.readers().iter().enumerate().map(|(index, reader)| {
                let device = reader.fingerprint();
                let label = if *reader == workspace.device {
                    format!("This device · {device}")
                } else {
                    device
                };
                readable(("review-reader", index), Role::Paragraph, label).text_sm()
            }))
            .child(
                div()
                    .text_sm()
                    .text_color(palette.quiet)
                    .child(format!("Review valid for {} minutes.", REVIEW_SECONDS / 60)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(self.action_button("cancel-review", "Cancel", Action::Cancel, cx))
                    .child(
                        self.action_button("publish-note", "Publish note", Action::Publish, cx)
                            .primary(),
                    ),
            )
    }

    fn mcp_view(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let view = div()
            .id("local-mcp-review")
            .flex()
            .flex_col()
            .gap_3()
            .child(section_title("Local MCP session"));
        match &self.mcp.stage {
            McpStage::ChooseClient => view
                .child(field_label("Local MCP client executable"))
                .child(Input::new(&self.mcp.target).id("mcp-client-path").aria_label("Local MCP client executable"))
                .child(div().flex().gap_2().flex_wrap()
                    .child(self.action_button("cancel-local-mcp", "Cancel", Action::Mcp(McpAction::Cancel), cx))
                    .child(self.action_button("review-local-mcp", "Review access", Action::Mcp(McpAction::Review), cx).primary())),
            McpStage::Reviewing(preview) => view
                .track_focus(&self.mcp.review_focus)
                .child(field_label("Destination"))
                .child(readable("reviewed-mcp-client", Role::Paragraph, preview.program.to_string_lossy().into_owned())
                    .text_sm().text_color(palette.quiet))
                .child(field_label("Isolated MCP executable"))
                .child(readable("reviewed-mcp-endpoint", Role::Paragraph, preview.endpoint.to_string_lossy().into_owned())
                    .text_sm().text_color(palette.quiet))
                .child(field_label("Selected paragraph"))
                .child(readable("reviewed-mcp-passage", Role::Paragraph, preview.body.clone())
                    .p_3().rounded_md().border_1().border_color(palette.border).bg(palette.raised))
                .child(readable("reviewed-mcp-scope", Role::Paragraph,
                    format!("The client may read this paragraph and save an Agent draft here for up to {} minutes.", SESSION_SECONDS / 60))
                    .text_sm().text_color(palette.quiet))
                .child(div().flex().gap_2().flex_wrap()
                    .child(self.action_button("cancel-local-mcp", "Cancel", Action::Mcp(McpAction::Cancel), cx))
                    .child(self.action_button("launch-local-mcp", "Approve and launch", Action::Mcp(McpAction::Launch), cx).primary())),
            McpStage::Closed | McpStage::Running(_) => view,
        }
    }
}
