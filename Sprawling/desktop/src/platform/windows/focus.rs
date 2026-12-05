// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::time::Duration;

use winsafe::co;

use super::geometry::Point;
use crate::refusal::{Refusal, RefusalCode};

const READS_AFTER_ASKING: u8 = 10;

const BETWEEN_READS: Duration = Duration::from_millis(20);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Aim(pub(super) usize);

impl Aim {
    const NOWHERE: Aim = Aim(0);

    pub(super) fn of(window: &winsafe::HWND) -> Aim {
        Aim(window.ptr().addr())
    }
}

pub(super) fn hold(window: &winsafe::HWND, at: Option<Point>) -> Result<(), Refusal> {
    let intended = Aim::of(window);
    if foreground() != intended {
        ask_for(window);
        wait_for(intended);
    }
    settled(intended, foreground(), at.map(under))
}

fn settled(intended: Aim, holder: Aim, under_pointer: Option<Aim>) -> Result<(), Refusal> {
    if holder != intended {
        return Err(Refusal::new(
            RefusalCode::ToolUnavailable,
            "act on a window",
            "another window holds the keyboard, and this desktop would deliver these events to \
             it rather than to the window this call named"
                .to_owned(),
            "nothing was sent. Bring the window to the front — a lock screen, a UAC prompt or a \
             window opened by somebody at this machine keeps it back — and ask again",
        ));
    }
    match under_pointer {
        None => Ok(()),
        Some(under) if under == intended => Ok(()),
        Some(_covered) => Err(Refusal::new(
            RefusalCode::ToolUnavailable,
            "act on a window",
            "another window covers the place this action would land on".to_owned(),
            "nothing was sent. Take a fresh `desktop.snapshot` and act on a ref from it; the \
             window that moved in front is not one this action may click",
        )),
    }
}

fn foreground() -> Aim {
    winsafe::HWND::GetForegroundWindow().map_or(Aim::NOWHERE, |held| Aim::of(&held))
}

fn under(at: Point) -> Aim {
    winsafe::HWND::WindowFromPoint(winsafe::POINT::with(at.x, at.y))
        .and_then(|hit| hit.GetAncestor(co::GA::ROOT))
        .map_or(Aim::NOWHERE, |root| Aim::of(&root))
}

fn ask_for(window: &winsafe::HWND) {
    let _asked: bool = window.SetForegroundWindow();
}

fn wait_for(intended: Aim) {
    for _read in 0..READS_AFTER_ASKING {
        if foreground() == intended {
            return;
        }
        std::thread::sleep(BETWEEN_READS);
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn the_window_under_a_point_is_the_window_drawn_there() {
        let title = format!("sprawling contract focus {}", std::process::id());
        let opened = super::super::fixture::Opened::at(&title, 0, 0, None);
        let centre = opened.bounds().centre().unwrap();
        assert_eq!(under(centre), Aim(opened.address()));
    }
}
