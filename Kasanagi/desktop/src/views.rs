// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::Theme;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Div, ElementId, FontWeight, Hsla, Role, SharedString, Stateful, Window, div, px,
};

use crate::desktop::agent::{AgentAction, AgentStage};
use crate::desktop::archive::ArchiveAction;
use crate::desktop::mcp::{McpAction, McpStage};
use crate::desktop::membership::MembershipAction;
use crate::desktop::{Action, Desktop};
use crate::workspace::{ProjectOperation, Workspace};

mod agent;
mod archive;
mod attachment;
mod duress;
mod erase;
mod legacy;
mod margin;
mod membership;
mod memory;
mod reading;
mod relay;
mod repository;

pub(crate) use reading::{ReadingFocus, ReadingScroll};

#[derive(Clone, Copy)]
struct Palette {
    paper: Hsla,
    raised: Hsla,
    margin: Hsla,
    ink: Hsla,
    quiet: Hsla,
    border: Hsla,
    emphasis: Hsla,
    warning: Hsla,
}

impl Palette {
    fn from_theme(theme: &Theme) -> Self {
        Self {
            paper: theme.background,
            raised: theme.popover,
            margin: theme.muted,
            ink: theme.foreground,
            quiet: theme.muted_foreground,
            border: theme.border,
            emphasis: theme.primary,
            warning: theme.danger,
        }
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::from_theme(Theme::global(cx));
        let narrow = ReadingScroll::stacked(window);
        let content = match &self.workspace {
            Some(workspace) if self.erase_review.is_some() => {
                self.erase_view(workspace, palette, cx).into_any_element()
            }
            _ if self.duress.visible => self.duress_view(palette, cx).into_any_element(),
            _ if self.memory.visible() => self.memory_view(palette, cx).into_any_element(),
            _ if self.repository.visible() => self.repository_view(palette, cx).into_any_element(),
            _ if self.archive.visible() => self.archive_view(palette, cx).into_any_element(),
            _ if self.legacy.visible() => self.legacy_view(palette, cx).into_any_element(),
            _ if self.relay.visible => self.relay_view(palette, narrow, cx).into_any_element(),
            _ if self.membership.visible() => self.membership_view(palette, cx).into_any_element(),
            Some(workspace) => self
                .project_view(workspace, palette, narrow, cx)
                .into_any_element(),
            None => self.start_view(palette, cx).into_any_element(),
        };

        div()
            .id("kasanagi")
            .size_full()
            .flex()
            .flex_col()
            .bg(palette.paper)
            .text_color(palette.ink)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_6()
                    .py_3()
                    .border_b_1()
                    .border_color(palette.border)
                    .child(
                        div()
                            .text_size(px(23.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Kasanagi"),
                    )
                    .when_some(self.workspace.as_ref(), |bar, workspace| {
                        bar.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .when(matches!(self.mcp.stage, McpStage::Running(_)), |bar| {
                                    bar.child(self.action_button(
                                        "end-local-mcp",
                                        "End MCP session",
                                        Action::Mcp(McpAction::End),
                                        cx,
                                    ))
                                })
                                .when(
                                    matches!(self.agent.stage, AgentStage::Running(_))
                                        && !self.agent.stopping(),
                                    |bar| {
                                        bar.child(self.action_button(
                                            "stop-agent-task",
                                            "Stop Agent task",
                                            Action::Agent(AgentAction::Stop),
                                            cx,
                                        ))
                                    },
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(palette.quiet)
                                        .child("Local Project"),
                                )
                                .child(
                                    self.action_button(
                                        "close-project",
                                        "Close Project",
                                        Action::Close,
                                        cx,
                                    )
                                    .ghost()
                                    .compact(),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_right()
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .child(workspace.name()),
                        )
                    }),
            )
            .when_some(self.status.as_ref(), |root, status| {
                let diagnostic = status.text.starts_with("```toml\n");
                root.child(
                    readable(
                        "operation-status",
                        if status.attention {
                            Role::Alert
                        } else {
                            Role::Status
                        },
                        status.text.clone(),
                    )
                    .px_6()
                    .py_2()
                    .border_b_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .text_sm()
                    .when(diagnostic, |block| {
                        block
                            .max_h(px(280.0))
                            .overflow_y_scroll()
                            .bg(palette.margin)
                            .font_family(Theme::global(cx).mono_font_family.clone())
                    })
                    .text_color(if diagnostic {
                        palette.ink
                    } else if status.attention {
                        palette.warning
                    } else {
                        palette.emphasis
                    }),
                )
            })
            .child(content)
    }
}

impl Desktop {
    fn start_view(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("start-view")
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .flex()
            .justify_center()
            .items_start()
            .p_6()
            .child(
                div()
                    .w_full()
                    .max_w(px(530.0))
                    .h_auto()
                    .mt_8()
                    .mb_8()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .rounded_lg()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(title("Projects"))
                            .child(div().text_sm().text_color(palette.quiet).child(
                            "Open an encrypted Project file, or enter a new path to create one.",
                        )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(field_label("Project file"))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        Input::new(&self.fields.path)
                                            .id("project-path")
                                            .aria_label("Project file path")
                                            .disabled(self.opening)
                                            .flex_1()
                                            .min_w_0(),
                                    )
                                    .child(self.action_button(
                                        "browse",
                                        "Browse…",
                                        Action::Browse,
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(field_label("Passphrase"))
                            .child(
                                Input::new(&self.fields.passphrase)
                                    .id("project-passphrase")
                                    .aria_label("Project passphrase")
                                    .disabled(self.opening),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                self.action_button(
                                    "open-project",
                                    "Open Project",
                                    Action::Project(ProjectOperation::Open),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.action_button(
                                "new-project",
                                "Create Project",
                                Action::Project(ProjectOperation::Create),
                                cx,
                            ))
                            .child(
                                self.action_button(
                                    "open-cached-project",
                                    "Open cached copy",
                                    Action::Project(ProjectOperation::Cache),
                                    cx,
                                )
                                .ghost(),
                            )
                            .child(
                                self.action_button(
                                    "join-project",
                                    "Join by invitation",
                                    Action::Membership(MembershipAction::Join),
                                    cx,
                                )
                                .ghost(),
                            )
                            .child(
                                self.action_button(
                                    "restore-project-backup",
                                    "Restore encrypted backup",
                                    Action::Archive(ArchiveAction::Restore),
                                    cx,
                                )
                                .ghost(),
                            ),
                    ),
            )
    }

    fn project_view(
        &self,
        workspace: &Workspace,
        palette: Palette,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("workspace")
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .when(narrow, |view| {
                view.flex_col()
                    .overflow_y_scroll()
                    .track_scroll(&self.reading_scroll.handle)
            })
            .child(self.plan_outline(workspace, palette, narrow, cx))
            .child(self.page_view(workspace, palette, narrow, cx))
            .child(self.margin_view(workspace, palette, narrow, cx))
    }
}

fn title(label: impl Into<SharedString>) -> Stateful<Div> {
    readable("view-heading", Role::Heading, label)
        .text_size(px(31.0))
        .line_height(px(36.0))
        .font_weight(FontWeight::SEMIBOLD)
}

fn section_title(label: impl Into<SharedString>) -> Stateful<Div> {
    let label = label.into();
    readable(label.clone(), Role::Heading, label)
        .text_size(px(18.0))
        .font_weight(FontWeight::SEMIBOLD)
}

fn field_label(label: impl Into<SharedString>) -> Div {
    div()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
}

fn readable(id: impl Into<ElementId>, role: Role, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div().id(id).role(role).aria_label(text.clone()).child(text)
}
