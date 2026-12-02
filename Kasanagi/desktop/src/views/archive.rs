// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, div, px};

use crate::desktop::archive::{ArchiveAction, ArchiveMode};
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, title};

impl Desktop {
    pub(super) fn archive_view(
        &self,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let restoring = matches!(self.archive.mode, ArchiveMode::Restore);
        let save = if restoring {
            "Restore cached Project"
        } else {
            "Export backup"
        };
        div().id("encrypted-backup").flex_1().min_h_0().overflow_y_scroll()
            .flex().justify_center().items_start().p_6()
            .child(div().mt_4().mb_6().w_full().max_w(px(590.0)).rounded_lg().p_6()
                .border_1().border_color(palette.border).bg(palette.raised)
                .flex().flex_col().gap_4()
                .child(title(if restoring { "Restore Project backup" } else { "Back up this Project" }))
                .child(div().text_sm().text_color(palette.quiet).child(if restoring {
                    "Restore into a new encrypted file. The restored copy opens for cached access."
                } else {
                    "Create a separately encrypted copy of this Project and keep its passphrase separately."
                }))
                .when(restoring, |view| view.child(self.archive_path(
                    &self.archive.source, "Encrypted backup file", "browse-archive-source", ArchiveAction::ChooseSource, cx)))
                .child(self.archive_path(&self.archive.destination,
                    if restoring { "New Project file" } else { "New encrypted backup file" },
                    "browse-archive-target", ArchiveAction::ChooseDestination, cx))
                .child(field_label("Backup passphrase"))
                .child(Input::new(&self.archive.backup_passphrase).aria_label("Backup passphrase").disabled(self.opening))
                .when(restoring, |view| view
                    .child(field_label("New Project passphrase"))
                    .child(Input::new(&self.archive.project_passphrase).aria_label("New Project passphrase").disabled(self.opening)))
                .when(!restoring, |view| view.child(Checkbox::new("backup-local-notes").label("Include personal identity notes")
                    .checked(matches!(self.archive.mode, ArchiveMode::Export { notes: true }))
                    .on_click(cx.listener(|view, _, window, cx| view.dispatch(Action::Archive(ArchiveAction::ToggleNotes), window, cx)))))
                .child(div().flex().gap_2().flex_wrap()
                    .child(self.archive_button("apply-backup", save, ArchiveAction::Save, cx).primary())
                    .child(self.archive_button("cancel-backup", "Cancel", ArchiveAction::Cancel, cx))))
    }

    fn archive_path(
        &self,
        input: &Entity<InputState>,
        label: &'static str,
        id: &'static str,
        action: ArchiveAction,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(field_label(label))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Input::new(input)
                            .aria_label(label)
                            .disabled(self.opening)
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(self.archive_button(id, "Browse…", action, cx)),
            )
    }

    fn archive_button(
        &self,
        id: &'static str,
        label: &'static str,
        action: ArchiveAction,
        cx: &mut Context<Self>,
    ) -> Button {
        self.action_button(id, label, Action::Archive(action), cx)
    }
}
