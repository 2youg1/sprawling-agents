// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::broker::{Broker, ISOLATED_SOCKET, SESSION_ENV};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const BWRAP: &str = "/usr/bin/bwrap";
const SYSTEM_PYTHON: &str = "/usr/bin/python3";
const PROBE: &str = "/usr/bin/true";
const WORKER: &str = "/bin/agent";
const MCP: &str = "/bin/kusanagi";
const MAX_TASK_BYTES: usize = 4_096;
const CLOSE_AND_EXEC: &str = r#"
import errno
import os
import sys

for descriptor in os.listdir('/proc/self/fd'):
    number = int(descriptor)
    if number > 2:
        try:
            os.close(number)
        except OSError as error:
            if error.errno != errno.EBADF:
                raise
os.execv(sys.argv[1], sys.argv[1:])
"#;

pub fn check_available() -> io::Result<()> {
    let mut command = isolated()?;
    bind(&mut command, Path::new(PROBE), WORKER);
    if command.arg(WORKER).status()?.success() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "The kernel refused the required worker namespaces",
        ))
    }
}

pub fn launch(program: &Path, kusanagi: &Path, task: &str, broker: &Broker) -> io::Result<Child> {
    let program = native(program)?;
    let kusanagi = native(kusanagi)?;
    let socket = broker.isolated_socket().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            "The worker requires a private isolated Project broker",
        )
    })?;
    if task.len() > MAX_TASK_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "The approved worker task metadata is too large",
        ));
    }
    let mut command = isolated()?;
    bind(&mut command, &program, WORKER);
    bind(&mut command, &kusanagi, MCP);
    bind(&mut command, socket, ISOLATED_SOCKET);
    let invitation = broker.invitation();
    command
        .env(SESSION_ENV, invitation.as_str())
        .env(super::TASK_ENV, task)
        .arg(WORKER)
        .spawn()
}

#[expect(
    clippy::disallowed_methods,
    reason = "launch through the kernel namespace boundary with an initially empty environment"
)]
fn isolated() -> io::Result<Command> {
    if !Path::new(BWRAP).is_file() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Install bubblewrap at /usr/bin/bwrap to run an isolated Agent",
        ));
    }
    if !Path::new(SYSTEM_PYTHON).is_file() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "System Python at /usr/bin/python3 is required to remove inherited host descriptors",
        ));
    }
    let mut command = Command::new(SYSTEM_PYTHON);
    command
        .env_clear()
        .args(["-I", "-S", "-c", CLOSE_AND_EXEC, BWRAP])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .args([
            "--unshare-user",
            "--unshare-net",
            "--unshare-pid",
            "--unshare-ipc",
            "--unshare-uts",
            "--disable-userns",
            "--cap-drop",
            "ALL",
            "--die-with-parent",
            "--new-session",
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--tmpfs",
            "/tmp",
            "--tmpfs",
            "/home",
            "--dir",
            "/tmp/agent-home",
            "--tmpfs",
            "/work",
            "--chdir",
            "/work",
            "--dir",
            "/bin",
            "--dir",
            "/run",
            "--dir",
            "/run/kasanagi",
            "--setenv",
            "PATH",
            "/bin",
            "--setenv",
            "HOME",
            "/tmp/agent-home",
        ]);
    for directory in ["/lib", "/lib64", "/usr/lib", "/usr/lib64"] {
        if Path::new(directory).is_dir() {
            bind(&mut command, Path::new(directory), directory);
        }
    }
    Ok(command)
}

fn bind(command: &mut Command, source: &Path, destination: &str) {
    command.arg("--ro-bind").arg(source).arg(destination);
}

fn native(program: &Path) -> io::Result<PathBuf> {
    if !program.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Choose an absolute path to an approved native executable",
        ));
    }
    let program = program.canonicalize()?;
    if !program.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Choose a regular native executable",
        ));
    }
    let mut file = File::open(&program)?;
    let mut header = [0; 4];
    file.read_exact(&mut header)?;
    if header != *b"\x7fELF" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Choose a native Linux executable for the isolated worker",
        ));
    }
    Ok(program)
}
