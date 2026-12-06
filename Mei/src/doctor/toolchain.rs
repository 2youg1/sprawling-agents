// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{self, BufRead as _, Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Map, Value};

use super::{Environment, Paths, Program, cache, first_path_executable, install, lock};
use crate::child_exit;

const RELEASE: &str = env!("CARGO_PKG_VERSION");
const UPSTREAM: &str = include_str!("toolchain_upstream.py");
const MAX_LAG_DAYS: i64 = 365;
const RETRY_DELAY: u64 = 24 * 60 * 60;
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(8);
const UPGRADE_TIMEOUT: Duration = Duration::from_secs(300);
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const OUTPUT_LIMIT: u64 = 1024;
const OPTIONAL_LOCK_WAIT: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tool {
    Bun,
    Cargo,
}

const TOOLS: [Tool; 2] = [Tool::Bun, Tool::Cargo];

impl Tool {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Bun => "bun",
            Self::Cargo => "cargo",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        TOOLS.into_iter().find(|tool| tool.name() == name)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Selection(Vec<(Tool, Option<Selected>)>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Selected {
    program: Program,
    managed: bool,
}

impl Selection {
    pub(crate) fn version(&self, name: &str) -> Option<Option<&str>> {
        let tool = Tool::named(name)?;
        self.0.iter().find_map(|(selected, program)| {
            (*selected == tool).then(|| {
                program
                    .as_ref()
                    .map(|selected| selected.program.version.as_str())
            })
        })
    }

    pub(super) fn managed_bins(&self) -> impl Iterator<Item = &Path> {
        self.0.iter().filter_map(|(_, selected)| {
            let selected = selected.as_ref().filter(|selected| selected.managed)?;
            selected.program.executable.parent()
        })
    }

    pub(super) fn managed_tools(&self) -> Map<String, Value> {
        self.0
            .iter()
            .filter_map(|(tool, selected)| {
                let selected = selected.as_ref().filter(|selected| selected.managed)?;
                Some((
                    tool.name().to_owned(),
                    Value::from(selected.program.version.as_str()),
                ))
            })
            .collect()
    }
}

fn state_root() -> Option<PathBuf> {
    if std::env::var_os("MEI_DOCTOR_TOOLCHAINS").as_deref() == Some(std::ffi::OsStr::new("off")) {
        return None;
    }
    cache::state_root().ok().map(|root| root.join("toolchains"))
}

pub(crate) fn select(environment: &mut Environment, tools: &[Tool], now: u64) {
    let Some(root) = state_root().filter(|_| !tools.is_empty()) else {
        return;
    };
    environment.toolchains = Selection(
        tools
            .iter()
            .copied()
            .map(|tool| {
                let paths = Paths::new(root.join(tool.name()));
                let selection = choose(tool, &paths, environment, now);
                (tool, selection)
            })
            .collect(),
    );
}

pub(crate) fn restore(environment: &mut Environment, tools: &Map<String, Value>) {
    let Some(root) = state_root().filter(|_| !tools.is_empty()) else {
        return;
    };
    environment.toolchains = Selection(
        TOOLS
            .into_iter()
            .filter_map(|tool| {
                let selected_version = tools.get(tool.name())?.as_str()?;
                let program = private_program(&root.join(tool.name()), selected_version)?;
                verify_version(&program.executable, selected_version).ok()?;
                Some((tool, Some(managed_selection(program))))
            })
            .collect(),
    );
}

fn choose(tool: Tool, paths: &Paths, environment: &Environment, now: u64) -> Option<Selected> {
    let observed = probe(tool.name())?;
    let observed = Selected {
        program: observed,
        managed: false,
    };
    if stable(&observed.program.version).is_none() || (tool == Tool::Bun && bun_pinned()) {
        return Some(observed);
    }
    if let Some(managed) = cached(tool, paths, &observed.program, now) {
        return managed.or(Some(observed));
    }
    let Ok(_lock) = lock::Lock::acquire(paths, OPTIONAL_LOCK_WAIT) else {
        return Some(observed);
    };
    if let Some(managed) = cached(tool, paths, &observed.program, now) {
        return managed.or(Some(observed));
    }
    let manager = match tool {
        Tool::Bun => observed.program.executable.clone(),
        Tool::Cargo => match active_rustup(&observed.program) {
            Some(manager) => manager,
            None => return Some(observed),
        },
    };
    let installed = Installed {
        manager: &manager,
        version: &observed.program.version,
    };
    let outcome = match upgrade(tool, paths, environment, installed) {
        Ok(managed) => (managed, None),
        Err(_) => (None, Some(now.saturating_add(RETRY_DELAY))),
    };
    if let Err(error) = write_record(paths, &observed.program, &outcome) {
        eprintln!("cache the {} maintenance check: {error}", tool.name());
        return Some(observed);
    }
    outcome.0.map(managed_selection).or(Some(observed))
}

fn probe(name: &str) -> Option<Program> {
    let candidate = first_path_executable(name)?;
    let executable = std::path::absolute(candidate).ok()?;
    let version = version(&executable).ok()??;
    Some(Program::new(version, executable))
}

fn read_record(path: &Path) -> Option<Value> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn installed_record(root: &Path, version: &str) -> PathBuf {
    root.join(format!("installed-{version}.json"))
}

fn private_program(root: &Path, selected_version: &str) -> Option<Program> {
    stable(selected_version)?;
    let record = read_record(&installed_record(root, selected_version))?;
    let program = cache::program(&record, "managed")?;
    let root = std::fs::canonicalize(root).ok()?;
    let executable = std::fs::canonicalize(&program.executable).ok()?;
    (program.version == selected_version && executable.starts_with(root)).then_some(program)
}

fn cached(tool: Tool, paths: &Paths, observed: &Program, now: u64) -> Option<Option<Selected>> {
    let value = read_record(&paths.cache)?;
    if value.get("schema").and_then(Value::as_u64) != Some(1)
        || cache::program(&value, "observed").as_ref() != Some(observed)
        || value.get("mei").and_then(Value::as_str) != Some(RELEASE)
        || value
            .get("retry_after")
            .and_then(Value::as_u64)
            .is_some_and(|retry| now >= retry)
    {
        return None;
    }
    let Some(managed) = value.get("managed") else {
        return Some(None);
    };
    let managed = private_program(&paths.root, managed.as_str()?)?;
    if tool == Tool::Cargo && active_rustup(observed).is_none() {
        return Some(None);
    }
    Some(Some(managed_selection(managed)))
}

fn managed_selection(program: Program) -> Selected {
    Selected {
        program,
        managed: true,
    }
}

fn write_record(
    paths: &Paths,
    observed: &Program,
    outcome: &(Option<Program>, Option<u64>),
) -> io::Result<()> {
    let mut record = Map::from_iter([
        ("schema".to_owned(), Value::from(1)),
        ("mei".to_owned(), Value::from(RELEASE)),
        ("observed".to_owned(), cache::program_json(observed)),
    ]);
    if let Some(managed) = &outcome.0 {
        let program = cache::program_json(managed);
        let installation = serde_json::json!({"managed": program});
        publish_record(
            &paths.root,
            &installed_record(&paths.root, &managed.version),
            &installation,
        )?;
        record.insert("managed".to_owned(), Value::from(managed.version.as_str()));
    }
    if let Some(retry) = outcome.1 {
        record.insert("retry_after".to_owned(), Value::from(retry));
    }
    publish_record(&paths.root, &paths.cache, &record)
}

fn publish_record(root: &Path, path: &Path, record: &impl serde::Serialize) -> io::Result<()> {
    let mut candidate = tempfile::NamedTempFile::new_in(root)?;
    serde_json::to_writer(&mut candidate, &record)?;
    candidate.flush()?;
    candidate.persist(path).map_err(|error| error.error)?;
    Ok(())
}

fn bun_pinned() -> bool {
    let Ok(cwd) = std::env::current_dir() else {
        return true;
    };
    cwd.ancestors().any(|dir| {
        if dir.join(".bun-version").is_file() {
            return true;
        }
        let Ok(bytes) = std::fs::read(dir.join("package.json")) else {
            return false;
        };
        serde_json::from_slice::<Value>(&bytes).is_ok_and(|manifest| {
            manifest
                .get("packageManager")
                .and_then(Value::as_str)
                .is_some_and(|pin| pin.starts_with("bun@"))
        })
    })
}

fn stable(version: &str) -> Option<[u32; 3]> {
    fn component(part: &str) -> Option<u32> {
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then_some(())?;
        part.parse().ok()
    }

    let mut parts = version.split('.');
    let numbers = [
        component(parts.next()?)?,
        component(parts.next()?)?,
        component(parts.next()?)?,
    ];
    parts.next().is_none().then_some(numbers)
}

struct Installed<'a> {
    manager: &'a Path,
    version: &'a str,
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei runs optional toolchain maintenance outside city child management"
)]
fn upgrade(
    tool: Tool,
    paths: &Paths,
    environment: &Environment,
    installed: Installed<'_>,
) -> io::Result<Option<Program>> {
    let mut check = Command::new(&environment.python.executable);
    check
        .args(["-I", "-c", UPSTREAM, tool.name(), installed.version])
        .current_dir(&paths.root);
    let release = output(
        &mut check,
        LOOKUP_TIMEOUT,
        "read the toolchain releases",
        &paths.root,
    )?;
    let value: Value = serde_json::from_slice(&release)?;
    let latest = value
        .get("version")
        .and_then(Value::as_str)
        .ok_or_else(|| io::Error::other("missing stable version"))?;
    let lag = value
        .get("lag_days")
        .and_then(Value::as_i64)
        .ok_or_else(|| io::Error::other("missing release date difference"))?;
    let newer = matches!((stable(latest), stable(installed.version)), (Some(latest), Some(current)) if latest > current);
    if !newer || lag < MAX_LAG_DAYS {
        return Ok(None);
    }
    let executable = match tool {
        Tool::Bun => install_bun(installed.manager, paths, latest)?,
        Tool::Cargo => install_cargo(installed.manager, paths, latest)?,
    };
    Ok(Some(Program::new(latest, executable)))
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei checks the caller's selected rustup toolchain"
)]
fn active_rustup(cargo: &Program) -> Option<PathBuf> {
    let rustup = std::path::absolute(first_path_executable("rustup")?).ok()?;
    if cargo.executable.parent() != rustup.parent() {
        return None;
    }
    let mut command = Command::new(&rustup);
    command
        .args(["show", "active-toolchain"])
        .env("RUSTUP_AUTO_INSTALL", "0");
    let active = output(
        &mut command,
        PROBE_TIMEOUT,
        "read the active rustup toolchain",
        &rustup,
    )
    .ok()?;
    let active = std::str::from_utf8(&active).ok()?.lines().next()?.trim();
    (active.starts_with("stable-") && active.ends_with(" (default)")).then_some(rustup)
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei upgrades a copy of Bun in a private staging directory"
)]
fn install_bun(source: &Path, paths: &Paths, expected: &str) -> io::Result<PathBuf> {
    let stage = tempfile::tempdir_in(&paths.root)?;
    let name = if cfg!(windows) { "bun.exe" } else { "bun" };
    let executable = stage.path().join(name);
    std::fs::copy(source, &executable)?;
    let mut command = Command::new(&executable);
    command
        .args(["upgrade", "--stable"])
        .current_dir(stage.path())
        .env("BUN_INSTALL", stage.path());
    output(
        &mut command,
        UPGRADE_TIMEOUT,
        "upgrade the private Bun binary",
        &executable,
    )?;
    verify_version(&executable, expected)?;
    Ok(stage.keep().join(name))
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei uses rustup to install an isolated Cargo toolchain"
)]
fn install_cargo(rustup: &Path, paths: &Paths, expected: &str) -> io::Result<PathBuf> {
    let home = paths.root.join("rustup");
    let command = || {
        let mut command = Command::new(rustup);
        command
            .current_dir(&paths.root)
            .env("RUSTUP_HOME", &home)
            .env_remove("RUSTUP_TOOLCHAIN");
        command
    };
    output(
        command().args([
            "toolchain",
            "install",
            expected,
            "--profile",
            "minimal",
            "--no-self-update",
        ]),
        UPGRADE_TIMEOUT,
        "install the private Rust toolchain",
        &home,
    )?;
    let path = output(
        command().args(["which", "--toolchain", expected, "cargo"]),
        PROBE_TIMEOUT,
        "find the private Cargo binary",
        &home,
    )?;
    let executable = PathBuf::from(std::str::from_utf8(&path).map_err(io::Error::other)?.trim());
    if !executable.starts_with(&home) {
        return Err(io::Error::other(
            "rustup returned a path outside the private Rust toolchain",
        ));
    }
    verify_version(&executable, expected)?;
    Ok(executable)
}

fn output(
    command: &mut Command,
    timeout: Duration,
    action: &str,
    subject: &Path,
) -> io::Result<Vec<u8>> {
    command.stdin(Stdio::null());
    let deadline = install::Deadline::after(timeout).map_err(io::Error::other)?;
    install::run(&deadline, command, action, subject)
        .map(|output| output.stdout)
        .map_err(io::Error::other)
}

fn verify_version(executable: &Path, expected: &str) -> io::Result<()> {
    if version(executable)?.as_deref() == Some(expected) {
        Ok(())
    } else {
        Err(io::Error::other(
            "the private tool reports a different version from the stable release",
        ))
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei probes the version of a local executable"
)]
pub(crate) fn version(executable: &Path) -> io::Result<Option<String>> {
    let mut capture = tempfile::tempfile()?;
    let mut child = Command::new(executable)
        .arg("--version")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("COREPACK_ENABLE_NETWORK", "0")
        .stdin(Stdio::null())
        .stdout(capture.try_clone()?)
        .stderr(Stdio::null())
        .spawn()?;
    let status = child_exit::wait(&mut child, PROBE_TIMEOUT);
    if !matches!(status, Ok(Some(_))) {
        child_exit::terminate(&mut child).map_err(|err| match err {
            child_exit::TerminateError::Kill(err) | child_exit::TerminateError::Wait(err) => err,
        })?;
    }
    if !status?.is_some_and(|status| status.success()) {
        return Ok(None);
    }
    capture.rewind()?;
    let mut line = Vec::new();
    let count = io::BufReader::new(capture.take(OUTPUT_LIMIT)).read_until(b'\n', &mut line)?;
    if u64::try_from(count).is_ok_and(|count| count == OUTPUT_LIMIT) && !line.ends_with(b"\n") {
        return Ok(None);
    }
    let Ok(text) = std::str::from_utf8(&line) else {
        return Ok(None);
    };
    Ok(text
        .split_ascii_whitespace()
        .find(|word| {
            word.as_bytes().first().is_some_and(u8::is_ascii_digit)
                && word.contains('.')
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'))
        })
        .map(str::to_owned))
}
