// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::{ClipboardItem, Context};
use kasanagi::group::GroupCard;

use crate::relay_session::verified_peer;
use crate::workspace::Result;

use super::Desktop;

#[derive(Clone, Copy)]
pub(crate) enum AdmissionCard {
    Welcome,
    Commit,
}

impl Desktop {
    pub(super) fn recover_admission(&mut self, cx: &mut Context<Self>) -> Result<()> {
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let fingerprint = self.relay.fingerprint.read(cx).value();
        let state = self.relay.state()?;
        state.admission_recipient = None;
        let member = workspace.with_store(|store| {
            let member = verified_peer(store, &fingerprint)?;
            if store
                .recover_group_admission(state.selected_group()?, member)?
                .is_none()
            {
                return Err(
                    "No current membership cards are available for that verified device.".into(),
                );
            }
            Ok(member)
        })?;
        state.admission_recipient = Some(member);
        state.cards.clear();
        self.notice(
            "Current membership cards recovered. Review the receiving device before copying.",
            false,
        );
        Ok(())
    }

    pub(super) fn copy_admission(
        &mut self,
        card: AdmissionCard,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let workspace = self.workspace.as_ref().ok_or("Open a Project first.")?;
        let state = self.relay.state()?;
        let member = state
            .admission_recipient
            .ok_or("Recover the verified membership cards first.")?;
        let route = state.selected_group()?;
        let change =
            workspace.with_store(|store| Ok(store.recover_group_admission(route, member)?))?;
        let Some(change) = change else {
            state.admission_recipient = None;
            return Err("These membership cards are no longer current for this device.".into());
        };
        let card = match card {
            AdmissionCard::Welcome => GroupCard::welcome(&change.welcome)?,
            AdmissionCard::Commit => GroupCard::commit(&change.commit)?,
        };
        cx.write_to_clipboard(ClipboardItem::new_string(card));
        self.notice(
            "Current membership card copied for the reviewed recipients.",
            false,
        );
        Ok(())
    }
}
