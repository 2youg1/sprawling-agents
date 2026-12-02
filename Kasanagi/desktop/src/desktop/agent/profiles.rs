// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::{AgentStage, Desktop, Result};
use gpui_kit::{Context, Window};
use kasanagi::project_store::CoordinatorSlot;

impl Desktop {
    pub(super) fn select_setup(
        &mut self,
        slot: CoordinatorSlot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if !matches!(self.agent.stage, AgentStage::Configure) {
            return Err("Open the local task setup first.".into());
        }
        let paths = self
            .project()?
            .with_store(|store| Ok(store.coordinator_setup(slot)?))?
            .unwrap_or_else(|| std::array::from_fn(|_| String::new()));
        self.agent.slot = slot;
        for (field, value) in [
            &self.agent.coordinator,
            &self.agent.secondary,
            &self.agent.worker,
        ]
        .into_iter()
        .zip(paths)
        {
            field.update(cx, |field, cx| field.set_value(value, window, cx));
        }
        Ok(())
    }

    pub(super) fn save_setup(&mut self, cx: &mut Context<Self>) -> Result<()> {
        if !matches!(self.agent.stage, AgentStage::Configure) {
            return Err("Open the local task setup first.".into());
        }
        let paths = [
            &self.agent.coordinator,
            &self.agent.secondary,
            &self.agent.worker,
        ]
        .map(|field| field.read(cx).value().to_string());
        let slot = self.agent.slot;
        self.project()?
            .with_store(|store| Ok(store.set_coordinator_setup(slot, &paths)?))?;
        self.notice(
            "Saved these programs for this Project on this device.",
            false,
        );
        Ok(())
    }
}
