// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#[cfg(not(target_os = "linux"))]
use {crate::broker::Broker, std::io, std::path::Path, std::process::Child};

pub const TASK_ENV: &str = "KASANAGI_TASK";

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{check_available, launch};

#[cfg(not(target_os = "linux"))]
pub fn check_available() -> io::Result<()> {
    Err(unsupported())
}

#[cfg(not(target_os = "linux"))]
pub fn launch(
    _program: &Path,
    _kusanagi: &Path,
    _task: &str,
    _broker: &Broker,
) -> io::Result<Child> {
    Err(unsupported())
}

#[cfg(not(target_os = "linux"))]
fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "Agent execution requires verified Linux namespace isolation on this build",
    )
}
