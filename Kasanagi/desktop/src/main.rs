// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::component::Theme;
use gpui_kit::{AppContext, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use kasanagi::publication::PublicationTime;

use crate::desktop::Desktop;

mod desktop;
mod mcp_session;
mod relay_diagnostic;
mod relay_session;
mod storage_diagnostic;
mod views;
mod workspace;

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(
                None,
                size(px(1220.0), px(810.0)),
                cx,
            )),
            titlebar: Some(TitlebarOptions {
                title: Some("Kasanagi".into()),
                ..TitlebarOptions::default()
            }),
            ..WindowOptions::default()
        };
        match gpui_kit::open_window(options, cx, |window, cx| {
            Theme::sync_system_appearance(Some(window), cx);
            window
                .observe_window_appearance(|window, cx| {
                    Theme::sync_system_appearance(Some(window), cx);
                })
                .detach();
            cx.new(|cx| Desktop::new(window, cx))
        }) {
            Ok(_) => cx.activate(true),
            Err(error) => {
                eprintln!("Cannot open Kasanagi: {error}");
                cx.quit();
            }
        }
    });
}

#[expect(
    clippy::disallowed_methods,
    reason = "the desktop assembly supplies current time for local authority checks"
)]
fn publication_time() -> workspace::Result<PublicationTime> {
    Ok(PublicationTime(
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
    ))
}

fn checkpoint_time() -> PublicationTime {
    publication_time().unwrap_or(PublicationTime(u64::MAX))
}
