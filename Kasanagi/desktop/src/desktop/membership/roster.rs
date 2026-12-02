// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::{ClipboardItem, Context, Window};
use kasanagi::project_store::{PendingRoster, RosterReview};

use crate::publication_time;
use crate::workspace::Result;

use super::{Desktop, MembershipAction, MembershipStep};

#[derive(Clone, Copy)]
pub(crate) enum RosterAction {
    Request,
    Respond,
    Answer,
    Review,
    Apply,
    Copy,
}

pub(crate) enum RosterStep {
    Request(Box<PendingRoster>, String),
    Respond(Option<String>),
    Review(Box<RosterReview>),
}

impl Desktop {
    pub(super) fn run_roster(
        &mut self,
        action: RosterAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            RosterAction::Request => {
                self.persist_editor(cx)?;
                let now = publication_time()?;
                let (pending, card) = self
                    .project()?
                    .with_store(|store| Ok(store.prepare_membership_roster(now)?))?;
                self.membership.reset(window, cx);
                self.membership.step =
                    MembershipStep::Roster(RosterStep::Request(Box::new(pending), card));
                window.focus(&self.audience, cx);
            }
            RosterAction::Respond => {
                self.persist_editor(cx)?;
                if !self.project()?.manager {
                    return Err("Ask the verified Project owner to respond.".into());
                }
                self.membership.reset(window, cx);
                self.membership.step = MembershipStep::Roster(RosterStep::Respond(None));
                self.focus_enrollment(window, cx);
            }
            RosterAction::Answer => {
                let card = self.membership.card.read(cx).value();
                let now = publication_time()?;
                let response = self
                    .project()?
                    .with_store(|store| Ok(store.answer_membership_roster(card.trim(), now)?))?;
                self.membership.reset(window, cx);
                self.membership.step = MembershipStep::Roster(RosterStep::Respond(Some(response)));
                self.notice(
                    "Signed teammate list prepared for the verified requester.",
                    false,
                );
                window.focus(&self.audience, cx);
            }
            RosterAction::Review => {
                let MembershipStep::Roster(RosterStep::Request(pending, _)) =
                    &mut self.membership.step
                else {
                    return Err("Prepare a teammate request first.".into());
                };
                let card = self.membership.card.read(cx).value();
                let review = pending.review(card.trim(), publication_time()?)?;
                self.membership.reset(window, cx);
                self.membership.step = MembershipStep::Roster(RosterStep::Review(Box::new(review)));
                window.focus(&self.audience, cx);
            }
            RosterAction::Apply => {
                let now = publication_time()?;
                let step = std::mem::replace(&mut self.membership.step, MembershipStep::Closed);
                let MembershipStep::Roster(RosterStep::Review(review)) = step else {
                    self.membership.step = step;
                    return Err("Review the signed teammate list first.".into());
                };
                self.run_membership(MembershipAction::Cancel, window, cx)?;
                self.project()?
                    .with_store(|store| Ok(store.apply_membership_roster(*review, now)?))?;
                self.notice("Verified Project teammates updated on this device.", false);
            }
            RosterAction::Copy => {
                let card = match &self.membership.step {
                    MembershipStep::Roster(
                        RosterStep::Request(_, card) | RosterStep::Respond(Some(card)),
                    ) => card,
                    _ => return Err("There is no teammate card to copy.".into()),
                };
                cx.write_to_clipboard(ClipboardItem::new_string(card.clone()));
                self.notice("Teammate card copied for the verified contact.", false);
            }
        }
        Ok(())
    }
}
