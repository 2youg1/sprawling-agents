// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Role, div, px};

use crate::desktop::repository::RepositoryAction;
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, readable, section_title, title};

impl Desktop {
    pub(super) fn repository_view(
        &self,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let page = self
            .workspace
            .as_ref()
            .and_then(|workspace| workspace.page_title());
        let form = match self.repository.review.as_ref() {
            Some(review) => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(section_title("Exact summary"))
                .child(readable("repository-reviewed-summary", Role::Paragraph, review.summary().to_owned())
                    .p_4()
                    .rounded_md()
                    .bg(palette.margin))
                .child(section_title("Current page readers"))
                .children(review.readers().iter().enumerate().map(|(index, reader)| {
                    readable(("repository-reader", index), Role::Paragraph, reader.fingerprint())
                        .text_sm()
                }))
                .child(div().text_sm().text_color(palette.quiet).child(
                    "This adds the summary to the local Project. Review any Agent task or delivery separately.",
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.action_button(
                            "add-reviewed-repository-summary",
                            "Add reviewed summary",
                            Action::Repository(RepositoryAction::Confirm),
                            cx,
                        ).primary())
                        .child(self.action_button(
                            "change-repository",
                            "Change folder",
                            Action::Repository(RepositoryAction::Back),
                            cx,
                        ).ghost()),
                ),
            None => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(field_label("Repository folder"))
                .child(
                    div().flex().items_center().gap_2().child(
                        Input::new(&self.repository.path)
                            .id("repository-folder")
                            .aria_label("Repository folder")
                            .disabled(self.opening)
                            .flex_1()
                            .min_w_0(),
                    ).child(self.action_button(
                        "browse-repository-folder",
                        "Browse…",
                        Action::Repository(RepositoryAction::Browse),
                        cx,
                    )),
                )
                .child(self.action_button(
                    "preview-repository-summary",
                    "Review repository summary",
                    Action::Repository(RepositoryAction::Preview),
                    cx,
                ).primary()),
        };
        div()
            .id("repository-summary-panel")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .items_start()
            .justify_center()
            .p_6()
            .child(
                div()
                    .id("repository-review")
                    .track_focus(&self.audience)
                    .w_full()
                    .max_w(px(680.0))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .rounded_lg()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .child(title("Repository summary"))
                    .when_some(page, |panel, page| {
                        panel.child(field_label("Destination page")).child(readable(
                            "repository-page-title",
                            Role::Paragraph,
                            page.to_owned(),
                        ))
                    })
                    .child(form)
                    .child(
                        self.action_button(
                            "cancel-repository-summary",
                            "Cancel",
                            Action::Repository(RepositoryAction::Cancel),
                            cx,
                        )
                        .ghost(),
                    ),
            )
    }
}
