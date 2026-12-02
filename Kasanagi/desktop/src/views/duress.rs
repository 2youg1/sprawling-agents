// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{Context, div, px};

use crate::desktop::duress::DuressAction;
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, title};

impl Desktop {
    pub(super) fn duress_view(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let fields = [
            ("Current Project passphrase", &self.duress.normal),
            ("Separate duress phrase", &self.duress.code),
            ("Repeat duress phrase", &self.duress.repeat),
        ];
        div()
            .id("duress-settings")
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .items_start()
            .justify_center()
            .p_6()
            .child(
                div()
                    .w_full()
                    .max_w(px(660.0))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_6()
                    .rounded_lg()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .child(title("Set Project duress phrase"))
                    .child(div().text_sm().text_color(palette.quiet).child(
                        "Entering this phrase on the Project unlock screen revokes this device and erases the verified local Project file. Encrypted journals, external backups, and other devices may retain their copies.",
                    ))
                    .children(fields.into_iter().map(|(label, field)| {
                        div().flex().flex_col().gap_2().child(field_label(label)).child(
                            Input::new(field).aria_label(label).disabled(self.opening),
                        )
                    }))
                    .child(
                        div().flex().gap_3().flex_wrap()
                            .child(self.action_button("duress-enroll", "Set duress phrase", Action::Duress(DuressAction::Enroll), cx))
                            .child(self.action_button("duress-cancel", "Cancel", Action::Duress(DuressAction::Cancel), cx).ghost()),
                    ),
            )
    }
}
