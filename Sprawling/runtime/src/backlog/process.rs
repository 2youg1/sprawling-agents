// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::process::Child;

use kernel::{AxCode, AxError};

use crate::tools::ContainerLease;

use super::Exit;

pub(super) enum Process {
    Host {
        child: Child,
        exit: Option<Exit>,
    },
    #[cfg(windows)]
    Native(Box<desktop_ffi::confinement::OwnedProcess>),
    Container(Box<ContainerLease>),
}

impl Process {
    pub(super) fn client(&self) -> Option<&Child> {
        match self {
            Self::Host { child, exit } => exit.is_none().then_some(child),
            #[cfg(windows)]
            Self::Native(_) => None,
            Self::Container(lease) => lease.client(),
        }
    }

    pub(super) fn poll(&mut self) -> Result<Option<Exit>, AxError> {
        match self {
            Self::Host { child, exit } => {
                if exit.is_none() {
                    #[cfg(any(target_os = "linux", target_os = "macos"))]
                    if !ready_to_reap(child).map_err(stop_failed)? {
                        return Ok(None);
                    }
                    *exit = Exit::polled(child);
                }
                Ok(*exit)
            }
            #[cfg(windows)]
            Self::Native(child) => child
                .try_wait()
                .map(|exit| {
                    exit.map(|code| Exit::Ended {
                        code: i32::from_ne_bytes(code.to_ne_bytes()),
                    })
                })
                .map_err(|err| {
                    crate::tools::native_windows::denied("poll the native process", err)
                }),
            Self::Container(lease) => lease.poll(),
        }
    }

    pub(super) fn stop(&mut self) -> Result<(), AxError> {
        match self {
            Self::Host { exit: Some(_), .. } => Ok(()),
            Self::Host { child, exit: None } => stop_host(child).map_err(stop_failed),
            #[cfg(windows)]
            Self::Native(child) => child.kill().map_err(|err| {
                crate::tools::native_windows::denied("stop the native process tree", err)
            }),
            Self::Container(lease) => lease.stop(),
        }
    }
}

fn stop_failed(err: std::io::Error) -> AxError {
    AxError::failure(
        AxCode::ToolUnavailable,
        "stop the backlog process",
        err.to_string(),
    )
    .with_recovery("retry Halt; the backlog retains this process")
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn ready_to_reap(child: &Child) -> std::io::Result<bool> {
    use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};

    let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
    match waitid(WaitId::Pid(Pid::from_child(child)), options) {
        Ok(None) | Err(rustix::io::Errno::INTR) => Ok(false),
        Ok(Some(_)) => {
            stop_group(child)?;
            Ok(true)
        }
        Err(_) => Ok(true),
    }
}

fn stop_host(child: &mut Child) -> std::io::Result<()> {
    #[cfg(unix)]
    if stop_group(child)? {
        return Ok(());
    }
    child.kill()
}

#[cfg(unix)]
fn stop_group(child: &Child) -> std::io::Result<bool> {
    use rustix::process::{Pid, Signal, kill_process_group};

    let group = Pid::from_child(child);
    if group == Pid::INIT {
        return Ok(false);
    }
    match kill_process_group(group, Signal::KILL) {
        Ok(()) => Ok(true),
        Err(rustix::io::Errno::SRCH) => Ok(false),
        Err(err) => Err(err.into()),
    }
}
