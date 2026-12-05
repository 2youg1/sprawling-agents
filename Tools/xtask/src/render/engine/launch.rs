// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::Read as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use crate::report::XtaskError;

const POLL: Duration = Duration::from_millis(100);

const DRAIN: Duration = Duration::from_secs(2);

const AFTER_KILL: Duration = Duration::from_secs(5);

pub(crate) struct Launch<'a> {
    pub(crate) cmd: &'a str,
    pub(crate) stderr: Stderr<'a>,

    pub(crate) patience: Duration,
    pub(crate) after_exit: AfterExit,
}

pub(crate) enum Stderr<'a> {
    Discarded,

    KeptIn(&'a Path),
}

#[derive(Clone, Copy)]
pub(crate) enum AfterExit {
    Drain,

    AwaitTree(Duration),
}

#[derive(Debug)]
pub(crate) struct Ran {
    pub(crate) stdout: Vec<u8>,
    pub(crate) tree: Tree,
}

#[derive(Debug)]
pub(crate) enum Tree {
    Released,

    Stray(String),
}

pub(crate) fn run(mut command: Command, launch: &Launch) -> Result<Ran, XtaskError> {
    let failed = |msg: String| XtaskError::Cmd {
        cmd: launch.cmd.to_owned(),
        msg,
    };
    let stderr = match launch.stderr {
        Stderr::Discarded => Stdio::null(),
        Stderr::KeptIn(path) => std::fs::File::create(path)
            .map(Stdio::from)
            .map_err(|source| XtaskError::Io {
                path: path.display().to_string(),
                source,
            })?,
    };
    in_own_group(&mut command);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .spawn()
        .map_err(|err| failed(err.to_string()))?;
    let arrived = read_in_background(&mut child).map_err(failed)?;
    let mut out = Vec::new();
    if !exits_within(&mut child, launch.patience).map_err(|err| failed(err.to_string()))? {
        let killed = kill_tree(&mut child);
        let released = drained(&arrived, &mut out, AFTER_KILL);
        return Err(failed(format!(
            "the engine did not finish within {} s, so its process tree was killed{}{}; \
             run the same command by hand to see where it stops",
            launch.patience.as_secs(),
            killed
                .err()
                .map_or_else(String::new, |why| format!(" ({why})")),
            if released {
                ""
            } else {
                ", and a process of it still held its output"
            },
        )));
    }
    match launch.after_exit {
        AfterExit::Drain => {
            while let Ok(bytes) = arrived.recv_timeout(DRAIN) {
                out.extend_from_slice(&bytes);
            }
        }
        AfterExit::AwaitTree(bound) => {
            if !drained(&arrived, &mut out, bound) {
                return Ok(Ran {
                    stdout: out,
                    tree: stray(&mut child, &arrived, bound),
                });
            }
        }
    }
    Ok(Ran {
        stdout: out,
        tree: Tree::Released,
    })
}

fn stray(child: &mut Child, arrived: &Receiver<Vec<u8>>, bound: Duration) -> Tree {
    let mut late = Vec::new();
    match kill_tree(child) {
        Ok(()) if drained(arrived, &mut late, AFTER_KILL) => Tree::Released,
        Ok(()) => Tree::Stray(format!(
            "a process of it held the output {} s after it exited and outlived the kill",
            bound.as_secs()
        )),
        Err(why) => Tree::Stray(format!(
            "a process of it held the output {} s after it exited and could not be killed: {why}",
            bound.as_secs()
        )),
    }
}

fn in_own_group(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }
    #[cfg(not(unix))]
    {
        let _unchanged = command;
    }
}

fn read_in_background(child: &mut Child) -> Result<Receiver<Vec<u8>>, String> {
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "the engine was started without a stdout to read".to_owned())?;
    let (send, arrived) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 64 * 1024];
        while let Ok(read) = stdout.read(&mut chunk) {
            let Some(bytes) = chunk.get(..read).filter(|bytes| !bytes.is_empty()) else {
                break;
            };
            if send.send(bytes.to_vec()).is_err() {
                break;
            }
        }
    });
    Ok(arrived)
}

fn exits_within(child: &mut Child, patience: Duration) -> std::io::Result<bool> {
    for _ in 0..polls_in(patience) {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
        std::thread::sleep(POLL);
    }
    Ok(child.try_wait()?.is_some())
}

fn drained(arrived: &Receiver<Vec<u8>>, out: &mut Vec<u8>, bound: Duration) -> bool {
    let mut quiet: u128 = 0;
    while quiet < polls_in(bound) {
        match arrived.recv_timeout(POLL) {
            Ok(bytes) => out.extend_from_slice(&bytes),
            Err(RecvTimeoutError::Disconnected) => return true,
            Err(RecvTimeoutError::Timeout) => quiet = quiet.saturating_add(1),
        }
    }
    false
}

fn polls_in(span: Duration) -> u128 {
    span.as_millis().checked_div(POLL.as_millis()).unwrap_or(0)
}

fn kill_tree(child: &mut Child) -> Result<(), String> {
    let pid = child.id().to_string();
    let mut tree = tree_kill_command(&pid);
    let status = tree
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let leader = child.kill().or_else(|err| match child.try_wait() {
        Ok(Some(_)) => Ok(()),
        Ok(None) | Err(_) => Err(err),
    });
    child
        .wait()
        .map_err(|err| format!("reaping it failed: {err}"))?;
    match (status, leader) {
        (Ok(status), Ok(())) if status.success() => Ok(()),
        (Ok(status), Ok(())) => Err(format!("the tree kill exited with {status}")),
        (Err(err), _) => Err(format!("the tree kill did not start: {err}")),
        (Ok(_), Err(err)) => Err(format!("killing the engine failed: {err}")),
    }
}

#[cfg(windows)]
#[expect(clippy::disallowed_methods, reason = "developer tool (child D4)")]
fn tree_kill_command(pid: &str) -> Command {
    let mut command = Command::new("taskkill");
    command.args(["/T", "/F", "/PID", pid]);
    command
}

#[cfg(not(windows))]
#[expect(clippy::disallowed_methods, reason = "developer tool (child D4)")]
fn tree_kill_command(pid: &str) -> Command {
    let mut command = Command::new("kill");
    command.args(["-KILL", "--", &format!("-{pid}")]);
    command
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::zombie_processes,
    clippy::disallowed_methods,
    reason = "test code: fixture processes are killed or exit on their own, and the stall test times itself"
)]
mod tests {

    use super::*;

    const FIXTURE: &str = "XTASK_LAUNCH_FIXTURE";
    const FIXTURE_TEST: &str = "render::engine::launch::tests::fixture";

    #[test]
    #[ignore = "a fixture process the launch tests start"]
    fn fixture() {
        match std::env::var(FIXTURE).as_deref() {
            Ok("says") => eprintln!("the engine said this"),
            Ok("stalls") => {
                let _helper = fixture_engine("hangs").spawn().unwrap();
                std::thread::sleep(Duration::from_secs(600));
            }
            Ok("hangs") => std::thread::sleep(Duration::from_secs(600)),
            Ok("leaves") => {
                fixture_engine("late").spawn().unwrap();
            }
            Ok("late") => {
                std::thread::sleep(Duration::from_secs(3));
                println!("written after the engine exited");
            }
            _ => {}
        }
    }

    fn fixture_engine(kind: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([FIXTURE_TEST, "--exact", "--ignored", "--nocapture"])
            .env(FIXTURE, kind);
        command
    }
}
