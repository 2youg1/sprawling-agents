// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Role, div, px};

use kasanagi::publication::NoteAnchor;

use crate::desktop::agent::{AgentAction, AgentStage, Approval};
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, readable, section_title};

impl Desktop {
    pub(super) fn agent_view(&self, palette: Palette, cx: &mut Context<Self>) -> AnyElement {
        let panel = div()
            .id("agent-task")
            .track_focus(&self.agent.focus)
            .flex()
            .flex_col()
            .gap_3();
        match &self.agent.stage {
            AgentStage::Configure => panel
                .child(section_title("Local Agent task"))
                .child(field_label("Coordinator executable"))
                .child(Input::new(&self.agent.coordinator).aria_label("Coordinator executable"))
                .child(field_label("Secondary Agent executable"))
                .child(Input::new(&self.agent.secondary).aria_label("Secondary Agent executable"))
                .child(field_label("Worker executable"))
                .child(Input::new(&self.agent.worker).aria_label("Worker executable"))
                .child(field_label("Task"))
                .child(Textarea::new(&self.agent.instruction).aria_label("Agent task instruction"))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            self.agent_button(
                                "agent-review",
                                "Review task",
                                AgentAction::Review,
                                cx,
                            )
                            .primary(),
                        )
                        .child(self.agent_button(
                            "agent-cancel",
                            "Cancel",
                            AgentAction::Cancel,
                            cx,
                        )),
                )
                .into_any_element(),
            AgentStage::Preparing => panel
                .child(
                    readable(
                        "agent-preparing",
                        Role::Status,
                        "Preparing the reviewed local executables.",
                    )
                    .text_color(palette.quiet),
                )
                .into_any_element(),
            AgentStage::Review(approval) => panel
                .child(self.review_agent(approval, palette, cx))
                .into_any_element(),
            AgentStage::Results(results) => panel
                .child(section_title("Agent results"))
                .when(results.entries.is_empty(), |view| {
                    view.child(
                        div()
                            .text_sm()
                            .text_color(palette.quiet)
                            .child("No authorized results for this paragraph version."),
                    )
                })
                .children(results.entries.iter().enumerate().map(|(index, entry)| {
                    let role = self
                        .agent
                        .recent
                        .filter(|task| task.id == entry.task)
                        .and_then(|task| task.role(entry.holder))
                        .map_or("Agent", |slot| slot.label());
                    div()
                        .border_1()
                        .border_color(palette.border)
                        .rounded_md()
                        .p_3()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(field_label(role))
                        .child(
                            div()
                                .text_xs()
                                .text_color(palette.quiet)
                                .child(format!("Holder {:032x}", entry.holder.0)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(palette.quiet)
                                .child(format!("Task {:032x}", entry.task.0)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(palette.quiet)
                                .child(format!("Receipt {}", entry.receipt)),
                        )
                        .child(
                            readable(("agent-result", index), Role::Paragraph, entry.body.clone())
                                .line_height(px(22.0)),
                        )
                        .child(field_label("Source versions"))
                        .children(entry.sources.iter().map(|source| source_detail(*source)))
                        .child(
                            self.action_button(
                                ("agent-adopt", index),
                                "Use as draft",
                                Action::Agent(AgentAction::Adopt(entry.receipt_id)),
                                cx,
                            )
                            .primary(),
                        )
                }))
                .child(self.agent_button(
                    "agent-results-close",
                    "Back to draft",
                    AgentAction::Cancel,
                    cx,
                ))
                .into_any_element(),
            AgentStage::Closed | AgentStage::Running(_) => panel.into_any_element(),
        }
    }

    fn review_agent(
        &self,
        approval: &Approval,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().flex().flex_col().gap_3()
            .child(section_title("Review local Agent task"))
            .child(field_label("Task"))
            .child(readable("agent-reviewed-task", Role::Paragraph, approval.instruction.clone()))
            .child(field_label("Selected source"))
            .child(source_detail(approval.anchor))
            .child(
                readable("agent-reviewed-input", Role::Paragraph, approval.body.clone())
                    .p_3().border_1().border_color(palette.border).bg(palette.raised).line_height(px(22.0)),
            )
            .child(field_label("Isolated local executables"))
            .children(approval.actors.iter().map(|actor| {
                div().flex().flex_col().gap_1()
                    .child(field_label(actor.slot.label()))
                    .child(div().text_sm().child(actor.original.display().to_string()))
                    .child(div().text_xs().text_color(palette.quiet).child(format!("Holder {:032x}", actor.holder.0)))
                    .child(div().text_xs().text_color(palette.quiet).child(format!("Expires {} minutes after starting the task", actor.slot.lifetime_seconds() / 60)))
            }))
            .child(div().text_sm().child("Coordinator and Secondary Agent can each start their approved child. Each role can read this source and return a result for review."))
            .child(field_label("Return to this device"))
            .child(div().text_xs().child(approval.reviewer.fingerprint()))
            .child(div().text_xs().text_color(palette.quiet).child(format!("Task {:032x}", approval.task.0)))
            .child(
                div().flex().flex_wrap().gap_2()
                    .child(self.agent_button("agent-begin", "Start local task", AgentAction::Begin, cx).primary())
                    .child(self.agent_button("agent-review-cancel", "Cancel", AgentAction::Cancel, cx)),
            )
    }

    fn agent_button(
        &self,
        id: &'static str,
        label: &'static str,
        action: AgentAction,
        cx: &mut Context<Self>,
    ) -> gpui_kit::component::button::Button {
        self.action_button(id, label, Action::Agent(action), cx)
    }
}

fn source_detail(source: NoteAnchor) -> impl IntoElement {
    div()
        .text_xs()
        .flex()
        .flex_col()
        .gap_1()
        .child(format!(
            "Page {:032x} · version {}",
            source.page.0,
            source.page_version.number()
        ))
        .child(format!(
            "Paragraph {:032x} · version {}",
            source.paragraph.0, source.paragraph_version.0
        ))
}
