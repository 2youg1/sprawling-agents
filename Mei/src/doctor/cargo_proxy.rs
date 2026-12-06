// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::ffi::OsStr;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;

const CARGO: &str = if cfg!(windows) { "cargo.exe" } else { "cargo" };
const RUSTUP: &str = if cfg!(windows) {
    "rustup.exe"
} else {
    "rustup"
};
const PROXY_DIR: &str = "mei-cargo";
const VERSION: &str = "version";

pub(super) fn bin(cargo: &Path) -> Option<PathBuf> {
    let directory = cargo.parent()?.parent()?.join(PROXY_DIR);
    let original = directory.join("original");
    (directory.join(VERSION).is_file()
        && directory.join(CARGO).is_file()
        && original.join(CARGO).is_file()
        && original.join(RUSTUP).is_file())
    .then_some(directory)
}

pub(super) fn prepare(cargo: &Path, rustup: &Path, version: &str) -> io::Result<()> {
    if bin(cargo).is_some() {
        return Ok(());
    }
    let toolchain = cargo
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("invalid private Cargo path"))?;
    let stage = tempfile::tempdir_in(toolchain)?;
    let original = stage.path().join("original");
    std::fs::create_dir(&original)?;
    let rustup_copy = original.join(RUSTUP);
    std::fs::copy(rustup, &rustup_copy)?;
    let cargo_proxy = original.join(CARGO);
    if std::fs::hard_link(&rustup_copy, &cargo_proxy).is_err() {
        std::fs::copy(&rustup_copy, &cargo_proxy)?;
    }
    let mei = std::env::current_exe()?;
    let proxy = stage.path().join(CARGO);
    if std::fs::hard_link(&mei, &proxy).is_err() {
        std::fs::copy(mei, &proxy)?;
    }
    std::fs::write(stage.path().join(VERSION), version)?;
    std::fs::rename(stage.path(), toolchain.join(PROXY_DIR))
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei asks rustup how it resolves the caller's directory"
)]
pub(super) fn default_stable(rustup: &Path) -> bool {
    let mut command = Command::new(rustup);
    command
        .args(["show", "active-toolchain"])
        .env("RUSTUP_AUTO_INSTALL", "0");
    let active = super::toolchain::output(
        &mut command,
        Duration::from_secs(3),
        "read the active rustup toolchain",
        rustup,
    );
    active
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .is_some_and(|active| {
            active.lines().next().is_some_and(|line| {
                let line = line.trim();
                line.starts_with("stable-") && line.ends_with(" (default)")
            })
        })
}

pub fn run() -> Option<ExitCode> {
    let invoked = std::env::args_os().next()?;
    let name = Path::new(&invoked).file_name()?.to_str()?;
    if !name.eq_ignore_ascii_case(CARGO) && !name.eq_ignore_ascii_case("cargo") {
        return None;
    }
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?;
    if directory.file_name()? != OsStr::new(PROXY_DIR) {
        return None;
    }
    let result = dispatch(directory);
    Some(match result {
        Ok(status) => status,
        Err(error) => {
            eprintln!("Mei Cargo proxy: {error}");
            ExitCode::FAILURE
        }
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "the process is the Cargo command proxy"
)]
fn dispatch(directory: &Path) -> io::Result<ExitCode> {
    let original = directory.join("original");
    let rustup = original.join(RUSTUP);
    let mut args = std::env::args_os().skip(1).peekable();
    let explicit = args
        .peek()
        .is_some_and(|arg| arg.as_encoded_bytes().starts_with(b"+"))
        || std::env::var_os("RUSTUP_TOOLCHAIN").is_some();
    let mut command = if !explicit && default_stable(&rustup) {
        let version = std::fs::read_to_string(directory.join(VERSION))?;
        let home = directory
            .ancestors()
            .nth(3)
            .ok_or_else(|| io::Error::other("missing private rustup home"))?;
        let mut command = Command::new(rustup);
        command
            .env("RUSTUP_HOME", home)
            .args(["run", version.trim(), "cargo"]);
        command
    } else {
        Command::new(original.join(CARGO))
    };
    command.args(args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        Err(command.exec())
    }
    #[cfg(not(unix))]
    {
        let status = command.status()?;
        Ok(ExitCode::from(
            status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .unwrap_or(1),
        ))
    }
}
#[expect(
    clippy::disallowed_methods,
    reason = "Mei uses rustup to install an isolated Cargo toolchain"
)]
pub(super) fn install(
    rustup: &Path,
    root: &Path,
    expected: &str,
    cancelled: impl Fn() -> bool,
) -> io::Result<PathBuf> {
    let components = installed_components(rustup)?;
    if cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let home = root.join("rustup");
    let command = || {
        let mut command = Command::new(rustup);
        command
            .current_dir(root)
            .env("RUSTUP_HOME", &home)
            .env_remove("RUSTUP_TOOLCHAIN");
        command
    };
    super::toolchain::output(
        command().args([
            "toolchain",
            "install",
            expected,
            "--profile",
            "minimal",
            "--no-self-update",
            "--component",
            &components,
        ]),
        Duration::from_secs(300),
        "install the private Rust toolchain",
        &home,
    )?;
    let path = super::toolchain::output(
        command().args(["which", "--toolchain", expected, "cargo"]),
        Duration::from_secs(3),
        "find the private Cargo binary",
        &home,
    )?;
    let executable = PathBuf::from(std::str::from_utf8(&path).map_err(io::Error::other)?.trim());
    if !executable.starts_with(&home) {
        return Err(io::Error::other(
            "rustup returned a path outside the private Rust toolchain",
        ));
    }
    super::toolchain::verify_version(&executable, expected)?;
    prepare(&executable, rustup, expected)?;
    Ok(executable)
}

#[expect(
    clippy::disallowed_methods,
    reason = "preserve components from the original stable Rustup installation"
)]
fn installed_components(rustup: &Path) -> io::Result<String> {
    if !default_stable(rustup) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let mut command = Command::new(rustup);
    command
        .args(["component", "list", "--installed"])
        .env("RUSTUP_AUTO_INSTALL", "0");
    let installed = super::toolchain::output(
        &mut command,
        Duration::from_secs(3),
        "read the installed stable Rust components",
        rustup,
    )?;
    let components = std::str::from_utf8(&installed).map_err(io::Error::other)?;
    let components: Vec<_> = components.split_ascii_whitespace().collect();
    if components.is_empty() {
        return Err(io::Error::other(
            "rustup returned no installed stable components",
        ));
    }
    Ok(components.join(","))
}

pub(super) fn active_manager(cargo: &super::Program) -> Option<PathBuf> {
    let rustup = std::path::absolute(super::first_path_executable("rustup")?).ok()?;
    let proxy = same_file::is_same_file(&cargo.executable, &rustup).unwrap_or(false)
        || same_contents(&cargo.executable, &rustup).unwrap_or(false);
    (proxy && default_stable(&rustup)).then_some(rustup)
}

fn same_contents(cargo: &Path, rustup: &Path) -> io::Result<bool> {
    let cargo = std::fs::File::open(cargo)?;
    let rustup = std::fs::File::open(rustup)?;
    if cargo.metadata()?.len() != rustup.metadata()?.len() {
        return Ok(false);
    }
    let (mut cargo, mut rustup) = (BufReader::new(cargo), BufReader::new(rustup));
    loop {
        let (left, right) = (cargo.fill_buf()?, rustup.fill_buf()?);
        let shared = left.len().min(right.len());
        if shared == 0 {
            return Ok(left.is_empty() && right.is_empty());
        }
        if left.get(..shared) != right.get(..shared) {
            return Ok(false);
        }
        cargo.consume(shared);
        rustup.consume(shared);
    }
}
