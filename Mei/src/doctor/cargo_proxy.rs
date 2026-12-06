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
const PROXY_DIR: &str = "mei-cargo-v2";
const RELEASE: &str = env!("CARGO_PKG_VERSION");

pub(super) fn bin(cargo: &Path) -> Option<PathBuf> {
    let toolchain = cargo.parent()?.parent()?;
    let legacy_rustup = toolchain.join("mei-cargo").join("original").join(RUSTUP);
    prepare(cargo, &legacy_rustup).ok()
}

fn prepare(cargo: &Path, rustup: &Path) -> io::Result<PathBuf> {
    let toolchain = cargo
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("invalid private Cargo path"))?;
    let base = toolchain.join(PROXY_DIR);
    let original = base.join("original");
    let proxy = base.join(RELEASE);
    if !original.join(RUSTUP).is_file() || !original.join(CARGO).is_file() {
        std::fs::create_dir_all(&base)?;
        publish_directory(&base, &original, |stage| {
            let rustup_copy = stage.join(RUSTUP);
            std::fs::copy(rustup, &rustup_copy)?;
            link_or_copy(&rustup_copy, &stage.join(CARGO))
        })?;
    }
    if !proxy.join(CARGO).is_file() {
        let mei = std::env::current_exe()?;
        publish_directory(&base, &proxy, |stage| {
            link_or_copy(&mei, &stage.join(CARGO))
        })?;
    }
    Ok(proxy)
}

fn publish_directory(
    base: &Path,
    destination: &Path,
    populate: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let stage = tempfile::tempdir_in(base)?;
    populate(stage.path())?;
    match std::fs::rename(stage.path(), destination) {
        Ok(()) => Ok(()),
        Err(_) if destination.join(CARGO).is_file() => Ok(()),
        Err(error) => Err(error),
    }
}

fn link_or_copy(source: &Path, destination: &Path) -> io::Result<()> {
    if std::fs::hard_link(source, destination).is_err() {
        std::fs::copy(source, destination)?;
    }
    Ok(())
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei asks rustup how it resolves the caller's directory"
)]
fn default_toolchain(rustup: &Path) -> io::Result<Option<String>> {
    let mut command = Command::new(rustup);
    command
        .args(["show", "active-toolchain"])
        .env("RUSTUP_AUTO_INSTALL", "0");
    let active = super::toolchain::output(
        &mut command,
        Duration::from_secs(3),
        "read the active rustup toolchain",
        rustup,
    )?;
    let active = std::str::from_utf8(&active).map_err(io::Error::other)?;
    Ok(active.lines().next().and_then(|line| {
        let toolchain = line.trim().strip_suffix(" (default)")?;
        let host = toolchain.strip_prefix("stable-")?;
        host.as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
            .then(|| toolchain.to_owned())
    }))
}

pub fn run() -> Option<ExitCode> {
    let invoked = std::env::args_os().next()?;
    let name = Path::new(&invoked).file_name()?.to_str()?;
    if !name.eq_ignore_ascii_case(CARGO) && !name.eq_ignore_ascii_case("cargo") {
        return None;
    }
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?;
    if directory.file_name()? != OsStr::new(RELEASE)
        || directory.parent()?.file_name()? != OsStr::new(PROXY_DIR)
    {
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
    let base = directory
        .parent()
        .ok_or_else(|| io::Error::other("missing private Cargo proxy"))?;
    let original = base.join("original");
    let rustup = original.join(RUSTUP);
    let mut args = std::env::args_os().skip(1).peekable();
    let explicit = args
        .peek()
        .is_some_and(|arg| arg.as_encoded_bytes().starts_with(b"+"))
        || std::env::var_os("RUSTUP_TOOLCHAIN").is_some();
    let toolchain = base
        .parent()
        .ok_or_else(|| io::Error::other("missing private Rust toolchain"))?;
    let private_bin = toolchain.join("bin");
    let private = !explicit && default_toolchain(&rustup).is_ok_and(|value| value.is_some());
    let mut command = if private {
        Command::new(private_bin.join(CARGO))
    } else {
        Command::new(original.join(CARGO))
    };
    let bins = [directory, private_bin.as_path()];
    if private {
        command_path(&mut command, "PATH", &bins, &bins)?;
    } else {
        command_path(&mut command, "PATH", &[], &[&private_bin])?;
    }
    #[cfg(unix)]
    {
        let lib = toolchain.join("lib");
        let libs = [lib.as_path()];
        let variable = if cfg!(target_os = "macos") {
            "DYLD_FALLBACK_LIBRARY_PATH"
        } else {
            "LD_LIBRARY_PATH"
        };
        command_path(
            &mut command,
            variable,
            if private { &libs } else { &[] },
            &libs,
        )?;
    }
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

fn command_path(
    command: &mut Command,
    key: &str,
    prepend: &[&Path],
    remove: &[&Path],
) -> io::Result<()> {
    let previous = std::env::var_os(key);
    let existing = previous
        .iter()
        .flat_map(|path| std::env::split_paths(path))
        .filter(|path| !remove.contains(&path.as_path()));
    let updated = std::env::join_paths(
        prepend
            .iter()
            .copied()
            .map(Path::to_path_buf)
            .chain(existing),
    )
    .map_err(io::Error::other)?;
    if updated.is_empty() {
        command.env_remove(key);
    } else {
        command.env(key, updated);
    }
    Ok(())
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
    let stable = default_toolchain(rustup)?.ok_or(io::ErrorKind::Interrupted)?;
    let host = stable
        .strip_prefix("stable-")
        .ok_or(io::ErrorKind::InvalidData)?;
    let installed = installed_components(rustup, &stable)?;
    let (components, targets) = install_flags(&installed, host);
    let selected = format!("{expected}-{host}");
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
    let mut install = command();
    install.args([
        "toolchain",
        "install",
        &selected,
        "--profile",
        "minimal",
        "--no-self-update",
    ]);
    if !components.is_empty() {
        install.args(["--component", &components]);
    }
    if !targets.is_empty() {
        install.args(["--target", &targets]);
    }
    super::toolchain::output(
        &mut install,
        Duration::from_secs(300),
        "install the private Rust toolchain",
        &home,
    )?;
    let path = super::toolchain::output(
        command().args(["which", "--toolchain", &selected, "cargo"]),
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
    prepare(&executable, rustup)?;
    Ok(executable)
}

#[expect(
    clippy::disallowed_methods,
    reason = "preserve components from the original stable Rustup installation"
)]
fn installed_components(rustup: &Path, stable: &str) -> io::Result<String> {
    let mut command = Command::new(rustup);
    command
        .args(["component", "list", "--installed", "--toolchain", stable])
        .env("RUSTUP_AUTO_INSTALL", "0");
    let installed = super::toolchain::output(
        &mut command,
        Duration::from_secs(3),
        "read the installed stable Rust components",
        rustup,
    )?;
    let components = String::from_utf8(installed).map_err(io::Error::other)?;
    if components.trim().is_empty() {
        return Err(io::Error::other(
            "rustup returned no installed stable components",
        ));
    }
    Ok(components)
}

fn install_flags(installed: &str, host: &str) -> (String, String) {
    let mut components = Vec::new();
    let mut targets = Vec::new();
    let suffix = format!("-{host}");
    for package in installed.split_ascii_whitespace() {
        if let Some(target) = package.strip_prefix("rust-std-") {
            targets.push(target);
        } else {
            components.push(package.strip_suffix(&suffix).unwrap_or(package));
        }
    }
    (components.join(","), targets.join(","))
}

pub(super) fn active_manager(cargo: &super::Program, path: &OsStr) -> Option<PathBuf> {
    let rustup = std::path::absolute(super::first_path_executable("rustup", path)?).ok()?;
    let proxy = same_file::is_same_file(&cargo.executable, &rustup).unwrap_or(false)
        || same_contents(&cargo.executable, &rustup).unwrap_or(false);
    (proxy && default_toolchain(&rustup).is_ok_and(|toolchain| toolchain.is_some()))
        .then_some(rustup)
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
