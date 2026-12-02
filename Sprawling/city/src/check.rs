// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};

use kernel::{Address, AxCode, AxError};
use serde::de::DeserializeOwned;

use crate::config_layers::{ConfigFile, Layer, LayerFile};
use crate::format::FormatFile;
use crate::policy::{RulesShape, evaluate, rules_path};
use crate::schedule::{Schedule, ScheduleFile, schedule_path};
use crate::watch::{Watch, WatchFile, watch_path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: PathBuf,
    pub at: Option<Position>,
    pub error: AxError,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub read: usize,
    pub findings: Vec<Finding>,
}

pub(crate) enum CityFile {
    Config(LayerFile),
    Rules { path: PathBuf, addr: Address },
    Schedule(PathBuf),
    Watch(PathBuf),
}

pub fn check(city_root: &Path) -> Result<Report, AxError> {
    let mut report = Report::default();
    for file in files(city_root)? {
        let Some(text) = read(file.path())? else {
            continue;
        };
        report.read = report.read.saturating_add(1);
        if let Err(error) = file.parse(&text) {
            report.findings.push(Finding {
                path: file.path().to_owned(),
                at: file.locate(&text),
                error,
            });
        }
    }
    Ok(report)
}

pub(crate) fn files(city_root: &Path) -> Result<Vec<CityFile>, AxError> {
    let mut files = vec![CityFile::Config(LayerFile::city(city_root))];
    for building in crate::building::all(city_root)? {
        files.push(CityFile::Config(LayerFile::at(
            city_root,
            &building,
            Layer::Building,
        )?));
        files.push(CityFile::Rules {
            path: rules_path(city_root, &building),
            addr: building.clone(),
        });
        for room in crate::room::all(city_root, &building)? {
            files.push(CityFile::Config(LayerFile::at(
                city_root,
                &room,
                Layer::Resident,
            )?));
        }
    }
    files.push(CityFile::Schedule(schedule_path(city_root)));
    files.push(CityFile::Watch(watch_path(city_root)));
    Ok(files)
}

impl CityFile {
    fn path(&self) -> &Path {
        match self {
            Self::Config(file) => file.path(),
            Self::Rules { path, .. } | Self::Schedule(path) | Self::Watch(path) => path,
        }
    }

    pub(crate) fn versioned(&self) -> Option<(&Path, FormatFile)> {
        match self {
            Self::Config(file) => Some((file.path(), FormatFile::LayerConfig)),
            Self::Rules { path, .. } => Some((path, FormatFile::Rules)),
            Self::Schedule(_) | Self::Watch(_) => None,
        }
    }

    fn parse(&self, text: &str) -> Result<(), AxError> {
        match self {
            Self::Config(file) => file.parse(text).map(drop),
            Self::Rules { addr, .. } => evaluate(addr, text).map(drop),
            Self::Schedule(_) => Schedule::parse(text).map(drop),
            Self::Watch(_) => Watch::parse(text).map(drop),
        }
    }

    fn locate(&self, text: &str) -> Option<Position> {
        match self {
            Self::Config(_) => span_of::<ConfigFile>(text),
            Self::Rules { .. } => span_of::<RulesShape>(text),
            Self::Schedule(_) => span_of::<ScheduleFile>(text),
            Self::Watch(_) => span_of::<WatchFile>(text),
        }
    }
}

fn span_of<Shape: DeserializeOwned>(text: &str) -> Option<Position> {
    let start = toml::from_str::<Shape>(text).err()?.span()?.start;
    let before = text.get(..start)?;
    let line_start = before
        .rfind('\n')
        .map_or(0, |newline| newline.saturating_add(1));
    Some(Position {
        line: before.matches('\n').count().saturating_add(1),
        column: before.get(line_start..)?.chars().count().saturating_add(1),
    })
}

fn read(path: &Path) -> Result<Option<String>, AxError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(AxError::failure(
            AxCode::StorageFatal,
            "check a city's files",
            format!("{}: {err}", path.display()),
        )
        .with_recovery("fix the file's permissions, then check again")),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
#[path = "check/tests.rs"]
mod tests;
