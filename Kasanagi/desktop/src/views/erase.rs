// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Role, div, px};

use crate::desktop::{Action, Desktop};
use crate::workspace::Workspace;

use super::{Palette, readable, title};

impl Desktop {
    pub(super) fn erase_view(
        &self,
        workspace: &Workspace,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().id("erase-project-review").track_focus(&self.audience).flex_1().min_h_0().overflow_y_scroll()
            .flex().items_start().justify_center().p_6()
            .child(div().w_full().max_w(px(600.0)).mt_4().mb_6().p_6().rounded_lg()
                .border_1().border_color(palette.border).bg(palette.raised).flex().flex_col().gap_4()
                .child(title(format!("Erase {} on this device?", workspace.name())))
                .child(readable("erase-local-scope", Role::Paragraph,
                    "This erases the local Project content, drafts, queued items, device keys, and its active local Agent sessions.")
                    .text_color(palette.warning))
                .child(readable("erase-retained-copies", Role::Paragraph,
                    "Other devices, previously received copies, and separate backups retain their own copies."))
                .child(div().flex().flex_wrap().gap_2()
                    .child(self.action_button("cancel-project-erase", "Cancel", Action::CancelErase, cx))
                    .child(self.action_button("confirm-project-erase", "Erase now", Action::ConfirmErase, cx).danger())))
    }
}
