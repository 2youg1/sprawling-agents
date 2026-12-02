// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{AppContext as _, ClipboardItem, Context, Entity, Focusable as _, Window};
use kasanagi::identity::ProjectPublicKey;
use kasanagi::project_store::{LocalProjectTrust, PageRef, PendingEnrollment};
use kasanagi::publication::PublicationTime;
use secrecy::SecretString;

use crate::publication_time;
use crate::workspace::{Result, Workspace, project_path};

use super::Desktop;

mod roster;
pub(crate) use roster::{RosterAction, RosterStep};

const INVITATION_SECONDS: u64 = 900;

pub(crate) struct MembershipPanel {
    pub card: Entity<TextareaState>,
    pub fingerprint: Entity<InputState>,
    pub step: MembershipStep,
    pub note_target: Option<ProjectPublicKey>,
}

pub(crate) enum MembershipStep {
    Closed,
    Offer,
    Admission(JoinRequest),
    Invite(Option<ClipboardCard>),
    Readers(ReaderSelection),
    Roster(RosterStep),
}

pub(crate) struct JoinRequest {
    pending: Arc<Mutex<PendingEnrollment>>,
    pub request: String,
    pub fingerprint: String,
}

pub(crate) struct ClipboardCard {
    pub label: &'static str,
    text: String,
}

pub(crate) struct ReaderSelection {
    page: PageRef,
    pub members: BTreeSet<ProjectPublicKey>,
    pub selected: BTreeSet<ProjectPublicKey>,
}

#[derive(Clone, Copy)]
pub(crate) enum MembershipAction {
    Join,
    Prepare,
    Complete,
    Invite,
    Issue,
    Accept,
    Copy,
    CopyIdentity,
    Readers,
    Toggle(ProjectPublicKey),
    EditNote(ProjectPublicKey),
    SaveNote,
    CloseNote,
    Apply,
    Roster(RosterAction),
    Cancel,
}

impl MembershipPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            card: cx.new(|cx| TextareaState::new(window, cx).auto_grow(4, 8)),
            fingerprint: cx.new(|cx| InputState::new(window, cx)),
            step: MembershipStep::Closed,
            note_target: None,
        }
    }

    pub fn visible(&self) -> bool {
        !matches!(self.step, MembershipStep::Closed)
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.step = MembershipStep::Closed;
        self.reset(window, cx);
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        self.note_target = None;
        self.card
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.fingerprint
            .update(cx, |field, cx| field.set_value("", window, cx));
    }
}

impl Desktop {
    pub(super) fn run_membership(
        &mut self,
        action: MembershipAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            MembershipAction::Join => {
                self.membership.reset(window, cx);
                self.fields
                    .passphrase
                    .update(cx, |field, cx| field.set_value("", window, cx));
                self.membership.step = MembershipStep::Offer;
                self.focus_enrollment(window, cx);
            }
            MembershipAction::Prepare => {
                let card = self.membership.card.read(cx).value();
                let fingerprint = self.membership.fingerprint.read(cx).value();
                let pending = PendingEnrollment::prepare(
                    card.trim(),
                    fingerprint.trim(),
                    publication_time()?,
                )?;
                self.membership.step = MembershipStep::Admission(JoinRequest {
                    request: pending.request_card().to_owned(),
                    fingerprint: pending.fingerprint(),
                    pending: Arc::new(Mutex::new(pending)),
                });
                self.membership.reset(window, cx);
                self.focus_enrollment(window, cx);
            }
            MembershipAction::Complete => return self.complete_join(window, cx),
            MembershipAction::Invite => {
                self.persist_editor(cx)?;
                self.membership.reset(window, cx);
                self.membership.step = MembershipStep::Invite(None);
                self.focus_enrollment(window, cx);
            }
            MembershipAction::Issue => {
                let now = publication_time()?;
                let expires = now
                    .0
                    .checked_add(INVITATION_SECONDS)
                    .ok_or("Invitation time exceeds its range.")?;
                let text = self.project()?.with_store(|store| {
                    Ok(store.issue_invitation(now, PublicationTime(expires))?)
                })?;
                self.membership.step = MembershipStep::Invite(Some(ClipboardCard {
                    label: "Copy offer card",
                    text,
                }));
            }
            MembershipAction::Accept => {
                let card = self.membership.card.read(cx).value();
                let fingerprint = self.membership.fingerprint.read(cx).value();
                let now = publication_time()?;
                let text = self.project()?.with_store(|store| {
                    Ok(store.accept_enrollment(card.trim(), fingerprint.trim(), now)?)
                })?;
                self.membership.reset(window, cx);
                self.membership.step = MembershipStep::Invite(Some(ClipboardCard {
                    label: "Copy admission card",
                    text,
                }));
                self.notice(
                    "Device verified. Deliver its admission card to the same contact.",
                    false,
                );
            }
            MembershipAction::Copy => {
                let text = match &self.membership.step {
                    MembershipStep::Admission(request) => &request.request,
                    MembershipStep::Invite(Some(card)) => &card.text,
                    _ => return Err("There is no invitation card to copy.".into()),
                };
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                self.notice("Card copied for the verified contact.", false);
            }
            MembershipAction::CopyIdentity => {
                let fingerprint = match &self.membership.step {
                    MembershipStep::Admission(request) => request.fingerprint.clone(),
                    _ => self.project()?.device.fingerprint(),
                };
                cx.write_to_clipboard(ClipboardItem::new_string(fingerprint));
                self.notice("Device fingerprint copied.", false);
            }
            MembershipAction::Readers => {
                self.persist_editor(cx)?;
                let workspace = self.project()?;
                let page = workspace.page.ok_or("Select a page first.")?;
                let (members, selected) = workspace.with_store(|store| {
                    Ok((store.verified_members()?, store.page_readers(page)?))
                })?;
                self.membership.reset(window, cx);
                self.membership.step = MembershipStep::Readers(ReaderSelection {
                    page,
                    members,
                    selected,
                });
                window.focus(&self.audience, cx);
            }
            MembershipAction::Toggle(reader) => {
                let device = self.project()?.device;
                let MembershipStep::Readers(selection) = &mut self.membership.step else {
                    return Err("Open page reader settings first.".into());
                };
                if reader != device
                    && selection.members.contains(&reader)
                    && !selection.selected.remove(&reader)
                {
                    selection.selected.insert(reader);
                }
            }
            MembershipAction::EditNote(member) => {
                let MembershipStep::Readers(selection) = &self.membership.step else {
                    return Err("Open page reader settings first.".into());
                };
                if !selection.members.contains(&member) {
                    return Err("Choose a verified device in this Project.".into());
                }
                let note = self
                    .project()?
                    .with_store(|store| Ok(store.identity_note(member)?))?;
                self.membership.note_target = Some(member);
                self.membership.card.update(cx, |field, cx| {
                    field.set_value(note.unwrap_or_default(), window, cx);
                });
                window.focus(&self.membership.card.read(cx).focus_handle(cx), cx);
            }
            MembershipAction::SaveNote => {
                let member = self
                    .membership
                    .note_target
                    .ok_or("Choose a verified device first.")?;
                let note = self.membership.card.read(cx).value();
                self.project()?.with_store(|store| {
                    Ok(store
                        .set_identity_note(member, (!note.is_empty()).then_some(note.as_ref()))?)
                })?;
                self.close_identity_note(window, cx);
                self.notice("Private identity note saved on this device.", false);
            }
            MembershipAction::CloseNote => self.close_identity_note(window, cx),
            MembershipAction::Apply => {
                let MembershipStep::Readers(selection) = &self.membership.step else {
                    return Err("Open page reader settings first.".into());
                };
                let page = selection.page;
                let readers = selection.selected.clone();
                self.project()?.replace_readers(page, readers)?;
                self.membership.clear(window, cx);
                self.focus_note(window, cx);
                self.notice("Page reader scope updated.", false);
            }
            MembershipAction::Roster(action) => return self.run_roster(action, window, cx),
            MembershipAction::Cancel => {
                self.membership.clear(window, cx);
                self.fields
                    .passphrase
                    .update(cx, |field, cx| field.set_value("", window, cx));
                let focus = if self.workspace.is_some() {
                    if self.workspace.as_ref().is_some_and(|w| w.margin.is_some()) {
                        self.selected_paragraph.clone()
                    } else {
                        self.fields.plan.read(cx).focus_handle(cx)
                    }
                } else {
                    self.fields.path.read(cx).focus_handle(cx)
                };
                window.focus(&focus, cx);
            }
        }
        Ok(())
    }

    fn close_identity_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.membership.reset(window, cx);
        window.focus(&self.audience, cx);
    }

    fn complete_join(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let MembershipStep::Admission(request) = &self.membership.step else {
            return Err("Prepare the enrollment request first.".into());
        };
        let pending = Arc::clone(&request.pending);
        let admission = self.membership.card.read(cx).value().trim().to_owned();
        let path = project_path(&self.fields.path.read(cx).value())?;
        let passphrase =
            SecretString::from(self.fields.passphrase.read(cx).unmask_value().to_string());
        self.fields
            .passphrase
            .update(cx, |field, cx| field.set_value("", window, cx));
        let now = publication_time()?;
        self.opening = true;
        self.notice("Verifying and unlocking Project…", false);
        let work = cx.background_spawn(async move {
            let trust = LocalProjectTrust::open_default()?;
            let mut request = pending
                .lock()
                .map_err(|_| "Prepare the enrollment request again.")?;
            let mut store = request.complete(&path, &passphrase, &admission, now)?;
            store.establish_trust(&trust)?;
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(Workspace::from_store(path, store)?)
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = work.await;
            let _updated = owner.update_in(cx, |view, window, cx| {
                view.opening = false;
                match result {
                    Ok(workspace) => {
                        view.membership.clear(window, cx);
                        view.workspace = Some(workspace);
                        view.notice("Joined Project with a verified device.", false);
                        window.focus(&view.fields.plan.read(cx).focus_handle(cx), cx);
                    }
                    Err(error) => view.notice(error.to_string(), true),
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }

    fn focus_enrollment(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.membership.card.read(cx).focus_handle(cx), cx);
    }
}
