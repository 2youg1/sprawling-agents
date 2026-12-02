// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::Role;

use crate::desktop::membership::{RosterAction, RosterStep};

use super::super::{readable, section_title};
use super::{
    AnyElement, Context, Desktop, MembershipAction, Palette, Textarea, div, field_label, title,
};
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::prelude::*;

impl Desktop {
    pub(super) fn roster_view(
        &self,
        step: &RosterStep,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let panel = div()
            .id("verified-project-teammates")
            .track_focus(&self.audience)
            .flex()
            .flex_col()
            .gap_4();
        let body = match step {
            RosterStep::Request(_, _) => panel
                .child(title("Verify Project teammates"))
                .child(div().text_sm().text_color(palette.quiet).child(
                    "Send the request to the verified Project owner. Paste the signed reply here.",
                ))
                .child(self.membership_button(
                    "copy-teammate-request",
                    "Copy teammate request",
                    MembershipAction::Roster(RosterAction::Copy),
                    cx,
                ))
                .child(field_label("Signed teammate list"))
                .child(Textarea::new(&self.membership.card).aria_label("Signed teammate list"))
                .child(
                    self.membership_button(
                        "review-teammate-list",
                        "Review signed list",
                        MembershipAction::Roster(RosterAction::Review),
                        cx,
                    )
                    .primary(),
                ),
            RosterStep::Respond(response) => panel
                .child(title("Respond to roster request"))
                .child(field_label("Teammate request"))
                .child(Textarea::new(&self.membership.card).aria_label("Teammate request"))
                .child(
                    self.membership_button(
                        "answer-teammate-list",
                        "Verify request and sign list",
                        MembershipAction::Roster(RosterAction::Answer),
                        cx,
                    )
                    .primary(),
                )
                .when(response.is_some(), |view| {
                    view.child(self.membership_button(
                        "copy-signed-roster",
                        "Copy signed roster",
                        MembershipAction::Roster(RosterAction::Copy),
                        cx,
                    ))
                }),
            RosterStep::Review(review) => {
                let local = self.workspace.as_ref().map(|workspace| workspace.device);
                panel
                    .child(title("Review verified Project teammates"))
                    .child(section_title("Devices in the signed list"))
                    .children(review.members().iter().enumerate().map(|(index, member)| {
                        let role = if Some(*member) == local {
                            "This device"
                        } else if *member == review.owner() {
                            "Project owner"
                        } else {
                            "Teammate"
                        };
                        readable(
                            ("verified-teammate", index),
                            Role::Paragraph,
                            format!("{role} · {}", member.fingerprint()),
                        )
                        .text_sm()
                    }))
                    .child(
                        self.membership_button(
                            "apply-teammate-list",
                            "Confirm verified teammates",
                            MembershipAction::Roster(RosterAction::Apply),
                            cx,
                        )
                        .primary(),
                    )
            }
        };
        body.child(
            self.membership_button("close-roster", "Done", MembershipAction::Cancel, cx)
                .ghost(),
        )
        .into_any_element()
    }
}
