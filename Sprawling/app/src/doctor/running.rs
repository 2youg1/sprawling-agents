// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;
use std::process::{Child, Stdio};
use std::time::Duration;

use accounting::Runnable;
use kernel::{AxCode, AxError};

pub(crate) const PATIENCE: u32 = 3_600;

const BUILD_PATIENCE: u32 = 24_000;

pub(crate) fn patience_for(runnable: &Runnable) -> u32 {
    match runnable.program() {
        "cargo" => BUILD_PATIENCE,
        _ => PATIENCE,
    }
}

const TICK: Duration = Duration::from_millis(50);

pub(crate) fn run(
    item: &str,
    runnable: &Runnable,
    patience: u32,
    log: &Path,
) -> Result<(), AxError> {
    let (stdout, stderr) = log_streams(item, log)?;
    let mut child = child::command(runnable.program())
        .args(runnable.args())
        .env("PATH", super::host::search_path())
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .map_err(|err| {
            AxError::failure(
                AxCode::ToolUnavailable,
                "install a tool",
                format!("{item}: {}: {err}", runnable.program()),
            )
            .with_recovery("install the package manager first, or run the printed line yourself")
        })?;
    let mut knocks = patience;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_ended_in_failure)) => {
                return Err(AxError::failure(
                    AxCode::ToolUnavailable,
                    "install a tool",
                    format!("{item}: {} ended in failure", runnable.spelled()),
                )
                .with_recovery(format!(
                    "read what it reported in {}, then run the line yourself in a terminal",
                    log.display()
                )));
            }
            Ok(None) => {}
            Err(err) => {
                return Err(unwatchable(item, runnable, &stop(&mut child), &err));
            }
        }
        let Some(left) = knocks.checked_sub(1) else {
            let waited = Waited { patience, log };
            return Err(overran(item, runnable, &waited, &stop(&mut child)));
        };
        knocks = left;
        std::thread::sleep(TICK);
    }
}

fn log_streams(item: &str, log: &Path) -> Result<(Stdio, Stdio), AxError> {
    let refused = |err: std::io::Error| {
        AxError::failure(
            AxCode::ToolUnavailable,
            "install a tool",
            format!(
                "{item}: its log {} could not be written: {err}",
                log.display()
            ),
        )
        .with_recovery("free the temporary directory, or run the line yourself in a terminal")
    };
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir).map_err(refused)?;
    }
    let file = std::fs::File::create(log).map_err(refused)?;
    let second = file.try_clone().map_err(refused)?;
    Ok((Stdio::from(file), Stdio::from(second)))
}

pub(super) fn stop(child: &mut Child) -> Option<String> {
    if let Err(err) = child.kill() {
        return Some(format!("it could not be stopped: {err}"));
    }
    match child.wait() {
        Ok(_reaped) => None,
        Err(err) => Some(format!("it was stopped but not reaped: {err}")),
    }
}

struct Waited<'a> {
    patience: u32,
    log: &'a Path,
}

fn overran(item: &str, runnable: &Runnable, waited: &Waited, stopping: &Option<String>) -> AxError {
    let seconds = TICK.saturating_mul(waited.patience).as_secs();
    let aftermath = match stopping {
        None => "it was stopped".to_owned(),
        Some(trouble) => trouble.clone(),
    };
    AxError::failure(
        AxCode::Timeout,
        "install a tool",
        format!(
            "{item}: {} was still running after {seconds}s, so {aftermath}",
            runnable.spelled()
        ),
    )
    .with_recovery(format!(
        "run this line yourself in a terminal, where it can take as long as it needs and ask \
         what it wants to ask; what it printed before it was stopped is in {}",
        waited.log.display()
    ))
}

fn unwatchable(
    item: &str,
    runnable: &Runnable,
    stopping: &Option<String>,
    err: &std::io::Error,
) -> AxError {
    let aftermath = match stopping {
        None => "it was stopped".to_owned(),
        Some(trouble) => trouble.clone(),
    };
    AxError::failure(
        AxCode::ToolOutcomeUnknown,
        "install a tool",
        format!(
            "{item}: {} could not be waited for: {err}; {aftermath}",
            runnable.spelled()
        ),
    )
    .with_recovery("check whether the tool is installed, and run the line yourself if it is not")
}
