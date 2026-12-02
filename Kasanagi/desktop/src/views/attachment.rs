// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{Context, div};
use kasanagi::group::AttachmentInfo;

use crate::desktop::attachment::AttachmentAction;
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label};

impl Desktop {
    pub(super) fn attachment_editor(
        &self,
        attached: Option<&AttachmentInfo>,
        include_passage: bool,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Checkbox::new("include-original-passage")
                    .label("Include the original paragraph")
                    .checked(include_passage)
                    .on_click(cx.listener(|view, include, window, cx| {
                        view.dispatch(
                            Action::Attachment(AttachmentAction::IncludePassage(*include)),
                            window,
                            cx,
                        )
                    })),
            )
            .when_some(attached, |view, file| {
                view.child(attachment_summary(file, palette)).child(
                    self.action_button(
                        "remove-attachment",
                        "Remove file from draft",
                        Action::Attachment(AttachmentAction::Remove),
                        cx,
                    )
                    .ghost(),
                )
            })
            .when(!self.attachment.expanded, |view| {
                view.child(
                    div().child(
                        self.action_button(
                            "attach-file",
                            if attached.is_some() {
                                "Replace attachment…"
                            } else {
                                "Attach file…"
                            },
                            Action::Attachment(AttachmentAction::Configure),
                            cx,
                        )
                        .ghost(),
                    ),
                )
            })
            .when(self.attachment.expanded, |view| {
                view.child(field_label("Local attachment file"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Input::new(&self.attachment.path)
                                    .aria_label("Local attachment file path")
                                    .disabled(self.opening)
                                    .flex_1()
                                    .min_w_0(),
                            )
                            .child(self.action_button(
                                "choose-attachment",
                                "Browse…",
                                Action::Attachment(AttachmentAction::Browse),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(self.action_button(
                                "confirm-attachment",
                                "Add attachment to draft",
                                Action::Attachment(AttachmentAction::Attach),
                                cx,
                            ))
                            .child(self.action_button(
                                "cancel-attachment",
                                "Cancel",
                                Action::Attachment(AttachmentAction::Cancel),
                                cx,
                            )),
                    )
            })
    }
}

pub(super) fn attachment_summary(
    attachment: &AttachmentInfo,
    palette: Palette,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .rounded_md()
        .p_2()
        .bg(palette.raised)
        .child(field_label("Attachment"))
        .child(
            div()
                .text_sm()
                .text_color(palette.quiet)
                .child(format!("{} · {} bytes", attachment.name, attachment.size)),
        )
}
