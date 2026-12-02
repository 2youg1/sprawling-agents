// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use gpui_kit::{AppContext, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use crate::desktop::Desktop;

mod desktop;
mod mcp_session;
mod relay_session;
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
