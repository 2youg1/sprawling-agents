// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::{Disableable as _, Selectable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use crate::desktop::membership::{MembershipAction, MembershipStep, ReaderSelection};
use crate::desktop::{Action, Desktop};

use super::{Palette, field_label, title};

mod roster;

impl Desktop {
    pub(super) fn membership_view(
        &self,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let content = match &self.membership.step {
            MembershipStep::Offer => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(title("Verify a Project invitation"))
                .child(field_label("Inviter fingerprint from your trusted contact"))
                .child(Input::new(&self.membership.fingerprint).aria_label("Inviter fingerprint"))
                .child(field_label("Offer card"))
                .child(Textarea::new(&self.membership.card).aria_label("Offer card"))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            self.membership_button(
                                "prepare-join",
                                "Verify and prepare request",
                                MembershipAction::Prepare,
                                cx,
                            )
                            .primary(),
                        )
                        .child(self.membership_button(
                            "cancel-join",
                            "Cancel",
                            MembershipAction::Cancel,
                            cx,
                        )),
                )
                .into_any_element(),
            MembershipStep::Admission(request) => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(title("Join the verified Project"))
                .child(field_label(
                    "Confirm this new fingerprint through the same trusted channel",
                ))
                .child(
                    div()
                        .text_sm()
                        .text_color(palette.quiet)
                        .child(request.fingerprint.clone()),
                )
                .child(div().child(self.membership_button(
                    "copy-request",
                    "Copy request card",
                    MembershipAction::Copy,
                    cx,
                )))
                .child(
                    self.membership_button(
                        "copy-invitee-fingerprint",
                        "Copy device fingerprint",
                        MembershipAction::CopyIdentity,
                        cx,
                    )
                    .ghost(),
                )
                .child(field_label("Admission card from the Project owner"))
                .child(
                    Textarea::new(&self.membership.card)
                        .aria_label("Admission card")
                        .disabled(self.opening),
                )
                .child(field_label("New Project file"))
                .child(
                    Input::new(&self.fields.path)
                        .aria_label("New Project file path")
                        .disabled(self.opening),
                )
                .child(field_label("New Project passphrase"))
                .child(
                    Input::new(&self.fields.passphrase)
                        .aria_label("New Project passphrase")
                        .disabled(self.opening),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            self.membership_button(
                                "complete-join",
                                "Join Project",
                                MembershipAction::Complete,
                                cx,
                            )
                            .primary(),
                        )
                        .child(self.membership_button(
                            "cancel-join",
                            "Cancel",
                            MembershipAction::Cancel,
                            cx,
                        )),
                )
                .into_any_element(),
            MembershipStep::Invite(card) => {
                self.invite_view(card.as_ref().map(|card| card.label), palette, cx)
            }
            MembershipStep::Readers(selection) => self.readers_view(selection, palette, cx),
            MembershipStep::Roster(step) => self.roster_view(step, palette, cx),
            MembershipStep::Closed => div().into_any_element(),
        };
        div()
            .id("membership")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .justify_center()
            .items_start()
            .p_6()
            .child(
                div()
                    .mt_4()
                    .mb_6()
                    .w_full()
                    .max_w(px(620.0))
                    .rounded_lg()
                    .p_6()
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.raised)
                    .child(content),
            )
    }

    fn invite_view(
        &self,
        card: Option<&'static str>,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(title("Project invitations"))
            .when_some(self.workspace.as_ref(), |view, workspace| {
                view.child(field_label("Owner fingerprint to confirm with the invitee"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(palette.quiet)
                            .child(workspace.device.fingerprint()),
                    )
                    .child(
                        self.membership_button(
                            "copy-owner-fingerprint",
                            "Copy owner fingerprint",
                            MembershipAction::CopyIdentity,
                            cx,
                        )
                        .ghost(),
                    )
            })
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_wrap()
                    .child(self.membership_button(
                        "issue-offer",
                        "Create offer card",
                        MembershipAction::Issue,
                        cx,
                    ))
                    .when_some(card, |view, label| {
                        view.child(self.membership_button(
                            "copy-offer",
                            label,
                            MembershipAction::Copy,
                            cx,
                        ))
                    }),
            )
            .child(field_label("Invitee fingerprint from your trusted contact"))
            .child(Input::new(&self.membership.fingerprint).aria_label("Invitee fingerprint"))
            .child(field_label("Request card from the invitee"))
            .child(Textarea::new(&self.membership.card).aria_label("Enrollment request card"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        self.membership_button(
                            "verify-request",
                            "Verify and create admission",
                            MembershipAction::Accept,
                            cx,
                        )
                        .primary(),
                    )
                    .child(self.membership_button(
                        "done-invites",
                        "Done",
                        MembershipAction::Cancel,
                        cx,
                    ))
                    .child(
                        self.membership_button(
                            "answer-teammate-request",
                            "Respond to roster request",
                            MembershipAction::Roster(
                                crate::desktop::membership::RosterAction::Respond,
                            ),
                            cx,
                        )
                        .ghost(),
                    ),
            )
            .into_any_element()
    }

    fn readers_view(
        &self,
        selection: &ReaderSelection,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let local = self.workspace.as_ref().map(|workspace| workspace.device);
        div()
            .id("page-readers-review")
            .track_focus(&self.audience)
            .flex()
            .flex_col()
            .gap_4()
            .child(title("Page readers"))
            .child(
                div().text_sm().text_color(palette.quiet).child(
                    "Choose which verified devices may read this page and its future notes.",
                ),
            )
            .children(selection.members.iter().enumerate().map(|(index, reader)| {
                let device = reader.fingerprint();
                let active = selection.selected.contains(reader);
                let label = if Some(*reader) == local {
                    format!("This device · {device}")
                } else if active {
                    format!("Included · {device}")
                } else {
                    format!("Excluded · {device}")
                };
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        self.action_button(
                            ("page-reader", index),
                            label,
                            Action::Membership(MembershipAction::Toggle(*reader)),
                            cx,
                        )
                        .selected(active)
                        .disabled(Some(*reader) == local),
                    )
                    .child(
                        self.action_button(
                            ("private-identity-note", index),
                            "Private note",
                            Action::Membership(MembershipAction::EditNote(*reader)),
                            cx,
                        )
                        .disabled(self.membership.note_target.is_some()),
                    )
            }))
            .when_some(self.membership.note_target, |view, member| {
                view.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(field_label("Private identity note"))
                        .child(
                            div()
                                .text_sm()
                                .text_color(palette.quiet)
                                .child(member.fingerprint()),
                        )
                        .child(
                            Textarea::new(&self.membership.card)
                                .aria_label("Private identity note"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(self.membership_button(
                                    "save-private-note",
                                    "Save private note",
                                    MembershipAction::SaveNote,
                                    cx,
                                ))
                                .child(self.membership_button(
                                    "cancel-private-note",
                                    "Cancel note edit",
                                    MembershipAction::CloseNote,
                                    cx,
                                )),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        self.membership_button(
                            "apply-readers",
                            "Save page readers",
                            MembershipAction::Apply,
                            cx,
                        )
                        .primary()
                        .disabled(self.membership.note_target.is_some()),
                    )
                    .child(self.membership_button(
                        "cancel-readers",
                        "Cancel",
                        MembershipAction::Cancel,
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn membership_button(
        &self,
        id: &'static str,
        label: &'static str,
        action: MembershipAction,
        cx: &mut Context<Self>,
    ) -> gpui_kit::component::button::Button {
        self.action_button(id, label, Action::Membership(action), cx)
    }
}
