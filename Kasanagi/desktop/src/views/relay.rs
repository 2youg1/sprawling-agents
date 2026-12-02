// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::component::Disableable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Role, div, px};

use crate::desktop::relay::{AdmissionCard, RelayAction};
use crate::desktop::{Action, Desktop};
use crate::relay_session::{PageDelivery, TransferKind};

use super::attachment::attachment_summary;
use super::{Palette, field_label, readable, section_title, title};

impl Desktop {
    pub(super) fn relay_view(
        &self,
        palette: Palette,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cached = self
            .workspace
            .as_ref()
            .is_some_and(|workspace| workspace.cache_only);
        div()
            .id("page-delivery")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .items_start()
            .justify_center()
            .p_6()
            .when_some(self.relay.state.as_ref(), |view, state| {
                view.child(
                    div()
                        .id("delivery-content")
                        .track_focus(&self.audience)
                        .w_full()
                        .max_w(px(1040.0))
                        .rounded_lg()
                        .border_1()
                        .border_color(palette.border)
                        .bg(palette.raised)
                        .p_6()
                        .mt_4()
                        .mb_6()
                        .flex()
                        .flex_col()
                        .gap_5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(title(if cached {
                                    "Received notes"
                                } else {
                                    "Page delivery"
                                }))
                                .child(self.relay_button(
                                    "close-delivery",
                                    "Done",
                                    RelayAction::Close,
                                    cx,
                                )),
                        )
                        .when_some(state.selected_note.as_ref(), |view, (_, note)| {
                            view.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(field_label("Published note to send"))
                                    .child(
                                        readable(
                                            "relay-selected-note",
                                            Role::Paragraph,
                                            note.clone(),
                                        )
                                        .p_3()
                                        .bg(palette.margin)
                                        .rounded_md(),
                                    ),
                            )
                        })
                        .when(!cached, |view| {
                            view.child(
                                div()
                                    .flex()
                                    .items_start()
                                    .gap_6()
                                    .when(narrow, |view| view.flex_col())
                                    .child(
                                        div()
                                            .min_w_0()
                                            .w_full()
                                            .flex_1()
                                            .child(self.relay_exchange(state, palette, cx)),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .w_full()
                                            .flex_1()
                                            .child(self.relay_destination(state, palette, cx)),
                                    ),
                            )
                            .child(self.download_view(state, palette, cx))
                        })
                        .when(cached && state.received.is_empty(), |view| {
                            view.child(div().child("No received notes are cached for this page."))
                        })
                        .when(!state.received.is_empty(), |view| {
                            view.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(section_title("Verified group messages"))
                                    .children(state.received.iter().enumerate().map(
                                        |(index, note)| {
                                            let same_anchor =
                                                self.workspace.as_ref().is_some_and(|workspace| {
                                                    workspace.paragraphs.iter().any(|paragraph| {
                                                        paragraph.anchor == note.anchor
                                                    })
                                                });
                                            let source = if same_anchor {
                                                "Verified paragraph in this page"
                                            } else {
                                                "Original paragraph on remote device"
                                            };
                                            let assisted = if note.agent_assisted {
                                                " · Agent-assisted"
                                            } else {
                                                ""
                                            };
                                            div()
                                                .p_3()
                                                .rounded_md()
                                                .bg(palette.margin)
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(palette.quiet)
                                                        .child(format!(
                                                            "{} · {source}{}",
                                                            note.author.fingerprint(),
                                                            assisted
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(palette.quiet)
                                                        .child(format!(
                                                            "Source version {}",
                                                            note.anchor.paragraph_version.0
                                                        )),
                                                )
                                                .child(readable(
                                                    ("remote-note", index),
                                                    Role::Paragraph,
                                                    note.body.clone(),
                                                ))
                                                .when_some(
                                                    note.original_passage.as_ref(),
                                                    |view, passage| {
                                                        view.child(field_label(
                                                            "Authenticated original paragraph",
                                                        ))
                                                        .child(readable(
                                                            ("remote-paragraph", index),
                                                            Role::Paragraph,
                                                            passage.clone(),
                                                        ))
                                                    },
                                                )
                                                .when_some(
                                                    note.attachment.as_ref(),
                                                    |view, file| {
                                                        view.child(attachment_summary(
                                                            file, palette,
                                                        ))
                                                        .when(!cached, |view| {
                                                            view.child(
                                                            div().child(
                                                                self.action_button(
                                                                    (
                                                                        "save-remote-attachment",
                                                                        index,
                                                                    ),
                                                                    "Save attachment…",
                                                                    Action::Relay(
                                                                        RelayAction::SaveAttachment(
                                                                            note.author,
                                                                            note.request,
                                                                        ),
                                                                    ),
                                                                    cx,
                                                                )
                                                                .disabled(state.pending.is_some()),
                                                            ),
                                                        )
                                                        })
                                                    },
                                                )
                                        },
                                    )),
                            )
                        }),
                )
            })
    }

    fn download_view(
        &self,
        state: &PageDelivery,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().when_some(self.relay.download.as_ref(), |root, file| {
            root.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .bg(palette.margin)
                    .rounded_md()
                    .child(section_title("Save verified attachment"))
                    .child(div().text_sm().child(file.name.clone()))
                    .child(field_label("Save as"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Input::new(&self.relay.download_path)
                                    .aria_label("Save attachment path")
                                    .disabled(state.pending.is_some() || self.opening)
                                    .flex_1()
                                    .min_w_0(),
                            )
                            .child(
                                self.relay_button(
                                    "browse-download-path",
                                    "Browse…",
                                    RelayAction::ChooseDownloadPath,
                                    cx,
                                )
                                .disabled(state.pending.is_some()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                self.relay_button(
                                    "prepare-attachment-save",
                                    "Prepare to save attachment",
                                    RelayAction::Prepare(TransferKind::SaveAttachment),
                                    cx,
                                )
                                .primary()
                                .disabled(state.pending.is_some()),
                            )
                            .child(
                                self.relay_button(
                                    "cancel-attachment-save",
                                    "Cancel",
                                    RelayAction::CancelDownload,
                                    cx,
                                )
                                .disabled(state.pending.is_some()),
                            ),
                    ),
            )
        })
    }

    fn relay_exchange(
        &self,
        state: &PageDelivery,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let awaiting = state.pending.is_some();
        let available = state.group.is_some();
        div().flex().flex_col().gap_3()
            .child(section_title(if awaiting { "Current peer checkpoint" } else { "Reader group" }))
            .when(!awaiting, |view| view
                .child(div().flex().gap_2().flex_wrap()
                    .when(!available, |view| view.child(self.relay_button("new-group", "Create reader group", RelayAction::CreateGroup, cx)))
                    .when(available, |view| view.child(self.relay_button("attach-group", "Attach group to this page", RelayAction::AttachGroup, cx)))
                    .child(self.relay_button("device-package", "Create device key package", RelayAction::KeyPackage, cx))
                    .when(available && state.owner.is_none(), |view| view.child(self.relay_button("resume-group", "Resume group ownership", RelayAction::ResumeGroup, cx))))
                .child(field_label("Verified peer fingerprint"))
                .child(Input::new(&self.relay.fingerprint).id("group-peer").aria_label("Verified peer fingerprint"))
                .when(available && state.local_owner, |view| view.child(self.relay_button(
                    "recover-group-admission", "Recover pending invitation", RelayAction::RecoverAdmission, cx)))
                .when(available && !state.attached, |view| view.child(div().text_sm().text_color(palette.quiet)
                    .child("This page remembers the prepared group. Applying another verified Welcome replaces this preparation.")))
                .when(available, |view| view.child(div().text_sm().text_color(palette.quiet)
                    .child("For a checkpoint, readers ask the group owner. The owner asks another active reader."))))
            .when_some(state.admission_recipient, |view, recipient| {
                view.child(
                    div().flex().flex_col().gap_2().p_3().rounded_md().bg(palette.margin)
                        .child(field_label("Welcome recipient"))
                        .child(readable("group-admission-recipient", Role::Paragraph, recipient.fingerprint()))
                        .child(div().text_sm().text_color(palette.quiet)
                            .child("Send the Welcome to this device. Send the membership update to existing readers."))
                        .child(div().flex().gap_2().flex_wrap()
                            .child(self.relay_button("copy-admission-welcome", "Copy welcome card",
                                RelayAction::CopyAdmission(AdmissionCard::Welcome), cx))
                            .child(self.relay_button("copy-admission-commit", "Copy membership update",
                                RelayAction::CopyAdmission(AdmissionCard::Commit), cx))),
                )
            })
            .child(field_label(if awaiting { "Checkpoint response from that verified peer" } else { "Group card or checkpoint request" }))
            .child(Textarea::new(&self.relay.card).aria_label(if awaiting { "Checkpoint response" } else { "Group card or checkpoint request" }).disabled(self.opening))
            .when(!awaiting, |view| view.child(div().flex().gap_2().flex_wrap()
                .child(self.relay_button("apply-group-card", "Apply group card", RelayAction::ApplyCard, cx))
                .child(self.relay_button("answer-checkpoint", "Answer checkpoint request", RelayAction::AnswerChallenge, cx))
                .when(state.owner.is_some(), |view| view.child(self.relay_button("remove-group-reader", "Remove the named reader", RelayAction::RemoveReader, cx)))))
            .when(awaiting, |view| view.child(div().text_sm().text_color(palette.quiet)
                .child("Copy the request to the verified device. Its response authorizes the next operation.")))
            .when(!state.cards.is_empty(), |view| view.child(div().flex().gap_2().flex_wrap()
                .children(state.cards.iter().enumerate().map(|(index, card)| {
                    self.action_button(("copy-group-card", index), card.label, Action::Relay(RelayAction::Copy(index)), cx)
                }))))
    }

    fn relay_destination(
        &self,
        state: &PageDelivery,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let awaiting = state.pending.is_some();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .pt_4()
            .border_t_1()
            .border_color(palette.border)
            .child(section_title("Relay for this page"))
            .child(
                div()
                    .text_sm()
                    .text_color(palette.quiet)
                    .child("Use a separate mailbox for this reader group."),
            )
            .child(field_label("HTTPS relay origin"))
            .child(
                Input::new(&self.relay.origin)
                    .id("relay-origin")
                    .aria_label("HTTPS relay origin")
                    .disabled(awaiting || self.opening),
            )
            .child(field_label("Mailbox capability"))
            .child(
                Input::new(&self.relay.capability)
                    .id("relay-capability")
                    .aria_label("Mailbox capability")
                    .disabled(awaiting || self.opening),
            )
            .child(field_label("TLS certificate fingerprint (optional)"))
            .child(
                Input::new(&self.relay.pin)
                    .id("relay-pin")
                    .aria_label("TLS certificate fingerprint")
                    .disabled(awaiting || self.opening),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_wrap()
                    .when(awaiting, |view| {
                        view.child(
                            self.relay_button(
                                "perform-delivery",
                                "Verify and continue",
                                RelayAction::Transfer,
                                cx,
                            )
                            .primary(),
                        )
                    })
                    .when(!awaiting, |view| {
                        view.when(state.selected_note.is_some(), |view| {
                            view.child(
                                self.relay_button(
                                    "prepare-send",
                                    "Prepare note delivery",
                                    RelayAction::Prepare(TransferKind::Send),
                                    cx,
                                )
                                .primary()
                                .disabled(!state.attached),
                            )
                        })
                        .child(
                            self.relay_button(
                                "prepare-fetch",
                                "Prepare to fetch next note",
                                RelayAction::Prepare(TransferKind::Fetch),
                                cx,
                            )
                            .disabled(!state.attached),
                        )
                    }),
            )
    }

    fn relay_button(
        &self,
        id: &'static str,
        label: &'static str,
        action: RelayAction,
        cx: &mut Context<Self>,
    ) -> Button {
        self.action_button(id, label, Action::Relay(action), cx)
    }
}
