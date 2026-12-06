// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Disableable as _, Selectable as _};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Role, div, px};
use kasanagi::legacy::LEGACY_VERSION;

use crate::desktop::legacy::{LegacyAction, Review};
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, readable, section_title, title};

impl Desktop {
    pub(super) fn legacy_view(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self
            .workspace
            .as_ref()
            .and_then(|workspace| workspace.page_title())
            .unwrap_or("Selected page");
        let copies = self.legacy.copies.iter().enumerate().map(|(index, entry)| {
            let source = format!(
                "{} · Verified legacy stream {LEGACY_VERSION} · Entry {}",
                entry.source_label, entry.height,
            );
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_3()
                .bg(palette.margin)
                .rounded_md()
                .child(
                    readable(("legacy-copy-source", index), Role::Paragraph, source)
                        .text_sm()
                        .text_color(palette.quiet),
                )
                .child(readable(
                    ("legacy-copy-body", index),
                    Role::Paragraph,
                    sample(&entry.bytes),
                ))
        });
        div()
            .id("legacy-history")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .items_start()
            .justify_center()
            .p_6()
            .child(
                div()
                    .id("legacy-content")
                    .track_focus(&self.audience)
                    .w_full()
                    .max_w(px(760.0))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .rounded_lg()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(title("Legacy history"))
                            .child(self.action_button(
                                "legacy-close",
                                "Done",
                                Action::Legacy(LegacyAction::Close),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(palette.quiet)
                            .child(format!("Local copies for {page}")),
                    )
                    .when(self.legacy.review.is_none(), |panel| {
                        panel.child(self.legacy_fields(cx))
                    })
                    .when_some(self.legacy.review.as_ref(), |panel, review| {
                        panel.child(self.legacy_review(review, palette, cx))
                    })
                    .when(!self.legacy.copies.is_empty(), |panel| {
                        panel
                            .child(section_title("Staged local copies"))
                            .children(copies)
                    }),
            )
    }

    fn legacy_fields(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let path = |name, field: &Entity<InputState>| {
            Input::new(field).aria_label(name).disabled(self.opening)
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(field_label("Sealed old export"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(path("Old export file", &self.legacy.backup))
                    .child(self.action_button(
                        "legacy-backup-picker",
                        "Choose file",
                        Action::Legacy(LegacyAction::BrowseBackup),
                        cx,
                    )),
            )
            .child(field_label("Local relay copy"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(path("Relay copy directory", &self.legacy.relay))
                    .child(self.action_button(
                        "legacy-relay-picker",
                        "Choose folder",
                        Action::Legacy(LegacyAction::BrowseRelay),
                        cx,
                    )),
            )
            .child(field_label("Old channel name"))
            .child(path("Old channel name", &self.legacy.channel))
            .child(field_label("Recovery key from the old export"))
            .child(path("Old export recovery key", &self.legacy.recovery))
            .child(self.action_button(
                "legacy-verify",
                "Verify and preview",
                Action::Legacy(LegacyAction::Verify),
                cx,
            ))
    }

    fn legacy_review(
        &self,
        review: &Review,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let self_selected = self
            .workspace
            .as_ref()
            .is_some_and(|workspace| review.audience.contains(&workspace.device));
        let entries = review
            .proof
            .entries()
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .bg(palette.margin)
                    .rounded_md()
                    .child(
                        self.action_button(
                            ("legacy-entry", index),
                            format!("Entry {}", entry.height()),
                            Action::Legacy(LegacyAction::Entry(index)),
                            cx,
                        )
                        .outline()
                        .selected(review.selected.contains(&index)),
                    )
                    .child(readable(
                        ("legacy-preview-body", index),
                        Role::Paragraph,
                        sample(entry.bytes()),
                    ))
            })
            .collect::<Vec<_>>();
        let readers = review
            .readers
            .iter()
            .enumerate()
            .map(|(index, reader)| {
                let label = if self
                    .workspace
                    .as_ref()
                    .is_some_and(|workspace| workspace.device == *reader)
                {
                    "This Project device".to_owned()
                } else {
                    reader.fingerprint()
                };
                self.action_button(
                    ("legacy-reader", index),
                    label,
                    Action::Legacy(LegacyAction::Reader(index)),
                    cx,
                )
                .outline()
                .selected(review.audience.contains(reader))
            })
            .collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_title("Select entries"))
            .children(entries)
            .child(section_title("Select local readers"))
            .child(div().flex().gap_2().flex_wrap().children(readers))
            .child(
                div()
                    .text_sm()
                    .text_color(palette.quiet)
                    .child("Include this Project device to retain local access."),
            )
            .child(
                self.action_button(
                    "stage-legacy",
                    "Save selected local copies",
                    Action::Legacy(LegacyAction::Stage),
                    cx,
                )
                .disabled(self.opening || review.selected.is_empty() || !self_selected),
            )
    }
}

fn sample(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => {
            let mut characters = text.chars();
            let mut excerpt = characters.by_ref().take(1_200).collect::<String>();
            if characters.next().is_some() {
                excerpt.push('…');
            }
            excerpt
        }
        Err(_) => format!("Binary attachment · {} bytes", bytes.len()),
    }
}
