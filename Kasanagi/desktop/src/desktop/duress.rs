// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Arc;

use gpui_kit::component::input::InputState;
use gpui_kit::{AppContext as _, Context, Entity, Focusable as _, Window};
use kasanagi::project_store::LocalProjectTrust;
use secrecy::{ExposeSecret, SecretString};

use crate::workspace::Result;

use super::Desktop;

#[derive(Clone, Copy)]
pub(crate) enum DuressAction {
    Open,
    Cancel,
    Enroll,
}

pub(crate) struct DuressPanel {
    pub visible: bool,
    pub normal: Entity<InputState>,
    pub code: Entity<InputState>,
    pub repeat: Entity<InputState>,
}

impl DuressPanel {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            visible: false,
            normal: cx.new(|cx| InputState::new(window, cx).masked(true)),
            code: cx.new(|cx| InputState::new(window, cx).masked(true)),
            repeat: cx.new(|cx| InputState::new(window, cx).masked(true)),
        }
    }

    fn take_phrases(&self, window: &mut Window, cx: &mut Context<Desktop>) -> [SecretString; 3] {
        [&self.normal, &self.code, &self.repeat].map(|field| {
            let phrase = SecretString::from(field.read(cx).unmask_value().to_string());
            field.update(cx, |field, cx| field.set_value("", window, cx));
            phrase
        })
    }

    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut Context<Desktop>) {
        for field in [&self.normal, &self.code, &self.repeat] {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.visible = false;
    }
}

impl Desktop {
    pub(super) fn run_duress(
        &mut self,
        action: DuressAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            DuressAction::Open => {
                self.persist_editor(cx)?;
                if self.project()?.cache_only {
                    return Err(
                        "Use a trusted Project opening before setting a duress phrase.".into(),
                    );
                }
                self.duress.visible = true;
                window.focus(&self.duress.normal.read(cx).focus_handle(cx), cx);
            }
            DuressAction::Cancel => {
                self.duress.clear(window, cx);
                window.focus(&self.fields.plan.read(cx).focus_handle(cx), cx);
            }
            DuressAction::Enroll => return self.enroll_duress(window, cx),
        }
        Ok(())
    }

    fn enroll_duress(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        if !self.duress.visible || self.opening {
            return Ok(());
        }
        let [normal, code, repeated] = self.duress.take_phrases(window, cx);
        if code.expose_secret() != repeated.expose_secret() {
            window.focus(&self.duress.normal.read(cx).focus_handle(cx), cx);
            return Err(
                "The duress phrases did not match. Re-enter both phrases to enroll.".into(),
            );
        }
        let store = Arc::clone(&self.project()?.store);
        self.opening = true;
        let job = cx.background_spawn(async move {
            store
                .lock()
                .map_err(|_| "Reopen the Project before setting a duress phrase.")?
                .enroll_duress(&LocalProjectTrust::open_default()?, &normal, &code)?;
            Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
        });
        cx.spawn_in(window, async move |owner, cx| {
            let result = job.await;
            if owner
                .update_in(cx, |view, window, cx| {
                    view.opening = false;
                    match result {
                        Ok(()) => {
                            view.duress.clear(window, cx);
                            view.notice(
                                "Duress phrase set for this Project on this device.",
                                false,
                            );
                            window.focus(&view.fields.plan.read(cx).focus_handle(cx), cx);
                        }
                        Err(error) => {
                            view.notice(error.to_string(), true);
                            window.focus(&view.duress.normal.read(cx).focus_handle(cx), cx);
                        }
                    }
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        })
        .detach();
        Ok(())
    }
}
