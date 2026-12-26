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
            Self::Host { child, exit: None } => stop_host(child).map_err(|err| {
                AxError::failure(
                    AxCode::ToolUnavailable,
                    "stop the backlog process",
                    err.to_string(),
                )
                .with_recovery("retry Halt; the backlog retains this process")
            }),
            #[cfg(windows)]
            Self::Native(child) => child.kill().map_err(|err| {
                crate::tools::native_windows::denied("stop the native process tree", err)
            }),
            Self::Container(lease) => lease.stop(),
        }
    }
}

fn stop_host(child: &mut Child) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use rustix::process::{Pid, Signal, kill_process_group};

        let group = Pid::from_child(child);
        if group != Pid::INIT {
            match kill_process_group(group, Signal::KILL) {
                Ok(()) => return Ok(()),
                Err(rustix::io::Errno::SRCH) => {}
                Err(err) => return Err(err.into()),
            }
        }
    }
    child.kill()
}
