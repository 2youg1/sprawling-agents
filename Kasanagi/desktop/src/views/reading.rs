// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::Selectable as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Role, ScrollAnchor, ScrollHandle, Window, div, px};

use crate::desktop::archive::ArchiveAction;
use crate::desktop::duress::DuressAction;
use crate::desktop::legacy::LegacyAction;
use crate::desktop::membership::{MembershipAction, RosterAction};
use crate::desktop::memory::MemoryAction;
use crate::desktop::relay::RelayAction;
use crate::desktop::repository::RepositoryAction;
use crate::desktop::{Action, Desktop};
use crate::workspace::Workspace;

use super::{Palette, field_label, readable, section_title, title};

#[derive(Clone, Copy)]
pub(crate) enum ReadingFocus {
    PlanTitle,
    PageTitle,
    NewParagraph,
    Paragraph,
    Draft,
    Audience,
}

pub(crate) struct ReadingScroll {
    pub(crate) handle: ScrollHandle,
    plan_title: ScrollAnchor,
    page_title: ScrollAnchor,
    new_paragraph: ScrollAnchor,
    paragraph: ScrollAnchor,
    draft: ScrollAnchor,
    audience: ScrollAnchor,
}

impl Default for ReadingScroll {
    fn default() -> Self {
        let handle = ScrollHandle::new();
        let anchor = || ScrollAnchor::for_handle(handle.clone());
        Self {
            plan_title: anchor(),
            page_title: anchor(),
            new_paragraph: anchor(),
            paragraph: anchor(),
            draft: anchor(),
            audience: anchor(),
            handle,
        }
    }
}

impl ReadingScroll {
    pub(crate) fn stacked(window: &Window) -> bool {
        window.viewport_size().width < px(960.0)
    }

    pub(crate) fn anchor(&self, target: ReadingFocus) -> ScrollAnchor {
        let anchor = match target {
            ReadingFocus::PlanTitle => &self.plan_title,
            ReadingFocus::PageTitle => &self.page_title,
            ReadingFocus::NewParagraph => &self.new_paragraph,
            ReadingFocus::Paragraph => &self.paragraph,
            ReadingFocus::Draft => &self.draft,
            ReadingFocus::Audience => &self.audience,
        };
        anchor.clone()
    }

    pub(crate) fn reveal(&self, target: ReadingFocus, window: &Window) {
        if !Self::stacked(window) {
            return;
        }
        let anchor = self.anchor(target);
        window.on_next_frame(move |window, cx| {
            anchor.scroll_to(window, cx);
            window.on_next_frame(|window, _| window.refresh());
        });
    }
}

impl Desktop {
    pub(super) fn plan_outline(
        &self,
        workspace: &Workspace,
        palette: Palette,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let plans = workspace
            .plans
            .iter()
            .enumerate()
            .map(|(index, plan)| {
                self.action_button(
                    ("plan", index),
                    plan.title.clone(),
                    Action::SelectPlan(plan.id),
                    cx,
                )
                .ghost()
                .selected(Some(plan.id) == workspace.plan)
                .justify_start()
                .w_full()
            })
            .collect::<Vec<_>>();
        let pages = workspace
            .pages
            .iter()
            .enumerate()
            .map(|(index, page)| {
                self.action_button(
                    ("page", index),
                    page.title.clone(),
                    Action::SelectPage(page.id),
                    cx,
                )
                .ghost()
                .selected(Some(page.id) == workspace.page)
                .justify_start()
                .w_full()
            })
            .collect::<Vec<_>>();

        div()
            .id("outline")
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .bg(palette.raised)
            .when(narrow, |view| view.w_full().flex_none().border_b_1())
            .when(!narrow, |view| {
                view.w(px(236.0))
                    .flex_none()
                    .border_r_1()
                    .overflow_y_scroll()
            })
            .border_color(palette.border)
            .child(section_title("Plans"))
            .children(plans)
            .child(
                div()
                    .id("plan-title-reveal")
                    .anchor_scroll(Some(self.reading_scroll.anchor(ReadingFocus::PlanTitle)))
                    .child(
                        Input::new(&self.fields.plan)
                            .id("plan-title")
                            .aria_label("Plan title")
                            .disabled(self.review.is_some() || self.mcp.editing()),
                    ),
            )
            .child(self.action_button("create-plan", "Create plan", Action::CreatePlan, cx))
            .when(workspace.plan.is_some(), |view| {
                view.child(
                    div()
                        .mt_4()
                        .border_t_1()
                        .border_color(palette.border)
                        .pt_3()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(section_title("Pages"))
                        .children(pages)
                        .child(
                            div()
                                .id("page-title-reveal")
                                .anchor_scroll(Some(
                                    self.reading_scroll.anchor(ReadingFocus::PageTitle),
                                ))
                                .child(
                                    Input::new(&self.fields.page)
                                        .id("page-title")
                                        .aria_label("Page title")
                                        .disabled(self.review.is_some() || self.mcp.editing()),
                                ),
                        )
                        .child(self.action_button(
                            "create-page",
                            "Create page",
                            Action::CreatePage,
                            cx,
                        ))
                        .child(
                            self.action_button(
                                "import-memory",
                                "Import private passage",
                                Action::Memory(MemoryAction::Open),
                                cx,
                            )
                            .track_focus(&self.memory.entry_focus),
                        ),
                )
            })
            .child(
                div()
                    .mt_4()
                    .border_t_1()
                    .border_color(palette.border)
                    .pt_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label("This Project device"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(palette.quiet)
                            .child(workspace.device.fingerprint()),
                    ),
            )
            .when(workspace.manager, |view| {
                view.child(
                    self.action_button(
                        "project-invitations",
                        "Invitations",
                        Action::Membership(MembershipAction::Invite),
                        cx,
                    )
                    .ghost(),
                )
            })
            .when(!workspace.manager && !workspace.cache_only, |view| {
                view.child(
                    self.action_button(
                        "verify-project-teammates",
                        "Verify Project teammates",
                        Action::Membership(MembershipAction::Roster(RosterAction::Request)),
                        cx,
                    )
                    .ghost(),
                )
            })
            .when(!workspace.cache_only, |view| {
                view.child(
                    self.action_button(
                        "backup-project",
                        "Back up Project",
                        Action::Archive(ArchiveAction::Export),
                        cx,
                    )
                    .ghost(),
                )
                .child(
                    self.action_button(
                        "project-duress",
                        "Set duress phrase",
                        Action::Duress(DuressAction::Open),
                        cx,
                    )
                    .ghost(),
                )
                .child(
                    self.action_button(
                        "erase-project",
                        "Erase local Project",
                        Action::RequestErase,
                        cx,
                    )
                    .ghost(),
                )
            })
    }

    pub(super) fn page_view(
        &self,
        workspace: &Workspace,
        palette: Palette,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let heading = workspace.page_title().unwrap_or("Reading page");
        let paragraphs = workspace
            .paragraphs
            .iter()
            .enumerate()
            .map(|(index, paragraph)| {
                let selected = workspace
                    .margin
                    .as_ref()
                    .is_some_and(|margin| margin.anchor == paragraph.anchor);
                div()
                    .id(("prose", index))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .px_4()
                    .py_4()
                    .border_l_2()
                    .border_color(if selected {
                        palette.emphasis
                    } else {
                        palette.border
                    })
                    .when(selected, |prose| {
                        prose
                            .anchor_scroll(Some(
                                self.reading_scroll.anchor(ReadingFocus::Paragraph),
                            ))
                            .track_focus(&self.selected_paragraph)
                            .bg(palette.raised)
                    })
                    .child(
                        readable(
                            ("paragraph-body", index),
                            Role::Paragraph,
                            paragraph.body.clone(),
                        )
                        .text_size(px(17.0))
                        .line_height(px(27.0)),
                    )
                    .child(
                        div().flex().justify_end().child(
                            self.action_button(
                                ("anchor", index),
                                "Margin note",
                                Action::SelectParagraph(paragraph.anchor),
                                cx,
                            )
                            .ghost()
                            .selected(selected)
                            .accessibility_label(format!(
                                "Margin notes for paragraph {}",
                                index + 1
                            )),
                        ),
                    )
            })
            .collect::<Vec<_>>();

        div()
            .id("page-reading")
            .px_6()
            .py_5()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_4()
            .when(narrow, |view| view.w_full().flex_none())
            .when(!narrow, |view| {
                view.flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.reader_scroll)
            })
            .child(title(heading.to_owned()))
            .when(workspace.cache_only && workspace.page.is_some(), |view| {
                view.child(
                    div().child(
                        self.action_button(
                            "cached-page-notes",
                            "Received notes",
                            Action::Relay(RelayAction::Open(None)),
                            cx,
                        )
                        .ghost(),
                    ),
                )
            })
            .when(!workspace.cache_only && workspace.page.is_some(), |view| {
                view.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            self.action_button(
                                "page-readers",
                                "Page readers",
                                Action::Membership(MembershipAction::Readers),
                                cx,
                            )
                            .ghost(),
                        )
                        .child(
                            self.action_button(
                                "page-delivery",
                                "Page delivery",
                                Action::Relay(RelayAction::Open(None)),
                                cx,
                            )
                            .ghost(),
                        )
                        .child(
                            div()
                                .id("repository-entry-focus")
                                .track_focus(&self.repository.entry_focus)
                                .child(
                                    self.action_button(
                                        "page-repository",
                                        "Repository summary",
                                        Action::Repository(RepositoryAction::Open),
                                        cx,
                                    )
                                    .ghost(),
                                ),
                        )
                        .child(
                            div()
                                .id("legacy-entry-focus")
                                .track_focus(&self.legacy.entry_focus)
                                .child(
                                    self.action_button(
                                        "page-legacy",
                                        "Legacy history",
                                        Action::Legacy(LegacyAction::Open),
                                        cx,
                                    )
                                    .ghost(),
                                ),
                        ),
                )
            })
            .children(paragraphs)
            .when(workspace.page.is_none(), |view| {
                let text = if workspace.plans.is_empty() {
                    "Create a plan to start writing."
                } else {
                    "Select or create a page."
                };
                view.child(div().text_color(palette.quiet).child(text))
            })
            .when(workspace.page.is_some(), |view| {
                view.child(
                    div()
                        .mt_2()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(field_label("New paragraph"))
                        .child(
                            div()
                                .id("new-paragraph-reveal")
                                .anchor_scroll(Some(
                                    self.reading_scroll.anchor(ReadingFocus::NewParagraph),
                                ))
                                .child(
                                    Textarea::new(&self.fields.paragraph)
                                        .aria_label("New paragraph")
                                        .disabled(self.review.is_some() || self.mcp.editing()),
                                ),
                        )
                        .child(div().flex().justify_end().child(self.action_button(
                            "add-paragraph",
                            "Add paragraph",
                            Action::AddParagraph,
                            cx,
                        ))),
                )
            })
    }
}
