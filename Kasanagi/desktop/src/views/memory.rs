// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Role, div, px};

use crate::desktop::memory::{MemoryAction, MemoryStage};
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, readable, section_title, title};

impl Desktop {
    pub(super) fn memory_view(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let plan = self.workspace.as_ref().and_then(|workspace| {
            workspace
                .plans
                .iter()
                .find(|plan| Some(plan.id) == workspace.plan)
                .map(|plan| plan.title.as_str())
        });
        let when = match &self.memory.stage {
            MemoryStage::Closed => div(),
            MemoryStage::Editing => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(field_label("Source label"))
                .child(
                    Input::new(&self.memory.source)
                        .id("memory-source-label")
                        .aria_label("Source label"),
                )
                .child(field_label("Paste the passage to import"))
                .child(
                    Textarea::new(&self.memory.passage).aria_label("Paste the passage to import"),
                )
                .child(self.action_button(
                    "preview-memory",
                    "Review private passage",
                    Action::Memory(MemoryAction::Preview),
                    cx,
                )),
            MemoryStage::Reviewing(review) => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(section_title("Exact passage"))
                .child(
                    readable(
                        "memory-exact-passage",
                        Role::Paragraph,
                        review.passage().to_owned(),
                    )
                    .p_4()
                    .rounded_md()
                    .bg(palette.margin),
                )
                .child(field_label("Source label"))
                .child(readable(
                    "memory-reviewed-source",
                    Role::Paragraph,
                    review.source_label().to_owned(),
                ))
                .child(field_label("Initial reader"))
                .child(readable(
                    "memory-initial-reader",
                    Role::Paragraph,
                    "This Project device",
                ))
                .child(
                    readable(
                        "memory-reader-fingerprint",
                        Role::Paragraph,
                        review.importing_device().fingerprint(),
                    )
                    .text_xs()
                    .text_color(palette.quiet),
                )
                .child(self.action_button(
                    "confirm-memory-import",
                    "Import for this device",
                    Action::Memory(MemoryAction::Import),
                    cx,
                ))
                .child(self.action_button(
                    "edit-memory-passage",
                    "Edit passage",
                    Action::Memory(MemoryAction::Back),
                    cx,
                )),
        };
        div()
            .id("memory-import")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .items_start()
            .justify_center()
            .p_6()
            .child(
                div()
                    .id("memory-review")
                    .track_focus(&self.memory.review_focus)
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
                    .child(title("Import a private passage"))
                    .when_some(plan, |panel, plan| {
                        panel.child(field_label("Destination plan")).child(readable(
                            "memory-destination-plan",
                            Role::Paragraph,
                            plan.to_owned(),
                        ))
                    })
                    .child(when)
                    .child(self.action_button(
                        "cancel-memory-import",
                        "Cancel",
                        Action::Memory(MemoryAction::Cancel),
                        cx,
                    )),
            )
    }
}
