// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::base::Selectable as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, ElementId, Role, div, px};

use kasanagi::capability::{AgentOutput, ReportStage};
use kasanagi::publication::NoteAnchor;

use crate::desktop::agent::{AgentAction, AgentStage, Approval};
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, readable, section_title};
use kasanagi::project_store::CoordinatorSlot;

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
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            self.agent_button(
                                "setup-first",
                                "Coordinator 1",
                                AgentAction::SelectSetup(CoordinatorSlot::First),
                                cx,
                            )
                            .selected(self.agent.slot == CoordinatorSlot::First),
                        )
                        .child(
                            self.agent_button(
                                "setup-second",
                                "Coordinator 2",
                                AgentAction::SelectSetup(CoordinatorSlot::Second),
                                cx,
                            )
                            .selected(self.agent.slot == CoordinatorSlot::Second),
                        ),
                )
                .child(field_label("Coordinator executable"))
                .child(Input::new(&self.agent.coordinator).aria_label("Coordinator executable"))
                .child(field_label("Secondary Agent executable"))
                .child(Input::new(&self.agent.secondary).aria_label("Secondary Agent executable"))
                .child(field_label("Worker executable"))
                .child(Input::new(&self.agent.worker).aria_label("Worker executable"))
                .child(self.agent_button(
                    "save-programs",
                    "Remember programs on this device",
                    AgentAction::SaveSetup,
                    cx,
                ))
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
                    let stage = report_stage(entry.stage);
                    div()
                        .id(("agent-result-card", index))
                        .border_1()
                        .border_color(palette.border)
                        .rounded_md()
                        .p_3()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(readable(
                            ("agent-result-role", index),
                            Role::Paragraph,
                            format!("{role} · {stage}"),
                        ))
                        .child(
                            readable(
                                ("agent-result-holder", index),
                                Role::Paragraph,
                                format!("Holder {:032x}", entry.holder.0),
                            )
                            .text_xs()
                            .text_color(palette.quiet),
                        )
                        .children(report_evidence(index, entry))
                        .child(
                            readable(
                                ("agent-result-task", index),
                                Role::Paragraph,
                                format!("Task {:032x}", entry.task.0),
                            )
                            .text_xs()
                            .text_color(palette.quiet),
                        )
                        .child(
                            readable(
                                ("agent-result-receipt", index),
                                Role::Paragraph,
                                format!("Receipt {}", entry.receipt),
                            )
                            .text_xs()
                            .text_color(palette.quiet),
                        )
                        .child(
                            readable(("agent-result", index), Role::Paragraph, entry.body.clone())
                                .line_height(px(22.0)),
                        )
                        .child(readable(
                            ("agent-source-versions", index),
                            Role::Paragraph,
                            "Source versions",
                        ))
                        .children(entry.sources.iter().enumerate().map(|(slot, source)| {
                            source_detail(("agent-source-detail", slot), *source)
                        }))
                        .when(entry.stage == ReportStage::Completed, |card| {
                            card.child(
                                self.action_button(
                                    ("agent-adopt", index),
                                    "Use as draft",
                                    Action::Agent(AgentAction::Adopt(entry.receipt_id)),
                                    cx,
                                )
                                .accessibility_label(format!("Use {role} result as draft"))
                                .primary(),
                            )
                        })
                }))
                .child(self.agent_button(
                    "agent-results-close",
                    "Back to draft",
                    AgentAction::Cancel,
                    cx,
                ))
                .into_any_element(),
            AgentStage::Running(run) => panel
                .child(section_title("Agent progress"))
                .when(run.progress.is_empty(), |view| {
                    view.child(readable(
                        "agent-waiting-progress",
                        Role::Status,
                        "Waiting for the first approved report.",
                    ))
                })
                .children(run.progress.iter().enumerate().map(|(index, entry)| {
                    let role = run
                        .task
                        .role(entry.holder)
                        .map_or("Agent", |slot| slot.label());
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_3()
                        .rounded_md()
                        .bg(palette.raised)
                        .child(readable(
                            ("agent-live-role", index),
                            Role::Status,
                            format!("{role} · {}", report_stage(entry.stage)),
                        ))
                        .child(readable(
                            ("agent-live-body", index),
                            Role::Paragraph,
                            entry.body.clone(),
                        ))
                        .children(report_evidence(index, entry))
                }))
                .into_any_element(),
            AgentStage::Closed => panel.into_any_element(),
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
            .child(source_detail("agent-reviewed-anchor", approval.anchor))
            .when_some(approval.git_oid.as_ref(), |view, commit| view.child(
                readable("agent-reviewed-commit", Role::Paragraph, format!("Approved Git commit {commit}"))
                    .text_xs()
            ))
            .child(
                readable("agent-reviewed-input", Role::Paragraph, approval.body.clone())
                    .p_3().border_1().border_color(palette.border).bg(palette.raised).line_height(px(22.0)),
            )
            .child(field_label("Isolated local executables"))
            .children(approval.actors.iter().enumerate().map(|(index, actor)| {
                div().flex().flex_col().gap_1()
                    .child(readable(("agent-reviewed-role", index), Role::Paragraph, format!("{} {}", actor.slot.label(), actor.original.display())).text_sm())
                    .child(readable(("agent-reviewed-holder", index), Role::Paragraph, format!("Holder {:032x}", actor.holder.0)).text_xs().text_color(palette.quiet))
                    .child(readable(("agent-reviewed-deadline", index), Role::Paragraph, format!("Expires {} minutes after starting the task", actor.slot.lifetime_seconds() / 60)).text_xs().text_color(palette.quiet))
            }))
            .child(readable("agent-reviewed-rights", Role::Paragraph, "Coordinator and Secondary Agent may start their approved child and forward its reports. Each role may read this source and report to this device.").text_sm())
            .child(field_label("Return to this device"))
            .child(readable("agent-reviewed-device", Role::Paragraph, format!("Reviewing device {}", approval.reviewer.fingerprint())).text_xs())
            .child(readable("agent-reviewed-task-id", Role::Paragraph, format!("Task {:032x}", approval.task.0)).text_xs().text_color(palette.quiet))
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

fn report_stage(stage: ReportStage) -> &'static str {
    match stage {
        ReportStage::Progress => "Progress",
        ReportStage::Completed => "Completed",
    }
}

fn report_evidence(index: usize, entry: &AgentOutput) -> impl Iterator<Item = AnyElement> + use<> {
    [
        entry.git_oid.as_ref().map(|oid| {
            readable(
                ("agent-result-git", index),
                Role::Paragraph,
                format!("Git commit {oid}"),
            )
            .text_xs()
            .into_any_element()
        }),
        entry.child_receipt.as_ref().map(|receipt| {
            readable(
                ("agent-result-child", index),
                Role::Paragraph,
                format!("Forwarded child receipt {receipt}"),
            )
            .text_xs()
            .into_any_element()
        }),
    ]
    .into_iter()
    .flatten()
}

fn source_detail(id: impl Into<ElementId>, source: NoteAnchor) -> impl IntoElement {
    readable(
        id,
        Role::Paragraph,
        format!(
            "Page {:032x} · version {}\nParagraph {:032x} · version {}",
            source.page.0,
            source.page_version.number(),
            source.paragraph.0,
            source.paragraph_version.0,
        ),
    )
    .text_xs()
}
