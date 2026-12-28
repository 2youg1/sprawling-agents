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
        #[cfg(target_os = "macos")]
        Err(rustix::io::Errno::PERM) if finished_macos_group(child.id()) => Ok(true),
        Err(err) => Err(err.into()),
    }
}

#[cfg(target_os = "macos")]
fn finished_macos_group(group: u32) -> bool {
    let snapshot = child::command("/bin/ps")
        .env_clear()
        .env("COMMAND_MODE", "unix2003")
        .env("LC_ALL", "C")
        .args([
            "-x",
            "-g",
            &group.to_string(),
            "-o",
            "pid=",
            "-o",
            "pgid=",
            "-o",
            "state=",
        ])
        .output();
    snapshot.is_ok_and(|output| {
        output.status.success()
            && output.stderr.is_empty()
            && std::str::from_utf8(&output.stdout).is_ok_and(|rows| only_zombies(group, rows))
    })
}

#[cfg(any(target_os = "macos", test))]
fn only_zombies(group: u32, rows: &str) -> bool {
    let mut saw_leader = false;
    for row in rows.lines() {
        let mut fields = row.split_ascii_whitespace();
        let (Some(pid), Some(pgid), Some(state), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return false;
        };
        let (Ok(pid), Ok(pgid)) = (pid.parse::<u32>(), pgid.parse::<u32>()) else {
            return false;
        };
        if pid == 0
            || pgid != group
            || state
                .strip_prefix('Z')
                .is_none_or(|flags| !flags.bytes().all(|flag| b"<NXVLs+".contains(&flag)))
        {
            return false;
        }
        saw_leader |= pid == group;
    }
    saw_leader
}

#[cfg(test)]
mod tests {
    use super::only_zombies;

    #[test]
    fn a_group_refusal_needs_positive_evidence_of_an_exited_group() {
        assert!(only_zombies(42, " 42 42 Z \n 43 42 Z+\n"));
        assert!(!only_zombies(42, "42 42 Z\n43 42 S\n"));
        assert!(!only_zombies(42, "42 42 R\n"));
        assert!(!only_zombies(42, "43 42 Z\n"));
        assert!(!only_zombies(42, "42 42 Z\n43 8 Z\n"));
        assert!(!only_zombies(42, "42 42 Z\n43 42\n"));
        assert!(!only_zombies(42, "42 42 Zombie\n"));
        assert!(!only_zombies(42, ""));
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
    fn an_exited_group_can_be_stopped_and_reaped_without_losing_its_status() {
        use super::{Exit, Process, finished_macos_group};
        use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};

        let child = child::command("/bin/sh")
            .args(["-c", "exit 23"])
            .spawn()
            .unwrap();
        let status = waitid(
            WaitId::Pid(Pid::from_child(&child)),
            WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
        )
        .unwrap();
        assert!(status.is_some());
        let witnessed = finished_macos_group(child.id());
        let mut process = Process::Host { child, exit: None };
        process.stop().unwrap();
        assert!(witnessed);
        assert_eq!(process.poll().unwrap(), Some(Exit::Ended { code: 23 }));
        assert_eq!(process.poll().unwrap(), Some(Exit::Ended { code: 23 }));
        process.stop().unwrap();
    }
}
