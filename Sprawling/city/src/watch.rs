// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};

use kernel::{Address, AxCode, AxError, TimeMs};
use serde::Deserialize;

pub const WATCH_FILE: &str = "WATCH.toml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    name: String,
    matches: String,
    addr: Address,

    starts_work: bool,
}

impl Source {
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn matches(&self) -> &str {
        &self.matches
    }

    #[must_use]
    pub fn addr(&self) -> &Address {
        &self.addr
    }

    #[must_use]
    pub fn starts_work(&self) -> bool {
        self.starts_work
    }

    #[must_use]
    pub fn building(&self) -> &str {
        self.addr
            .as_str()
            .split('/')
            .next()
            .unwrap_or(self.addr.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Live { since: TimeMs },
    Down { since: TimeMs },
}

impl Link {
    #[must_use]
    pub fn is_live(&self) -> bool {
        matches!(self, Link::Live { .. })
    }

    #[must_use]
    pub fn since(&self) -> TimeMs {
        match self {
            Link::Live { since } | Link::Down { since } => *since,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watch {
    sources: Vec<Source>,
}

impl Watch {
    pub fn parse(text: &str) -> Result<Watch, AxError> {
        let file: WatchFile = toml::from_str(text).map_err(|err| refuse(err.to_string()))?;
        let mut sources = Vec::new();
        for row in file.source {
            if row.matches.is_empty() {
                return Err(refuse(format!(
                    "{}: an empty match takes everything; say what it takes",
                    row.name
                )));
            }
            let addr = Address::parse(&row.addr)?;
            if addr.is_reserved() {
                return Err(refuse(format!(
                    "{}: the city's own subtree does not answer arrivals",
                    row.name
                )));
            }
            sources.push(Source {
                name: row.name,
                matches: row.matches,
                addr,
                starts_work: row.starts_work,
            });
        }
        Ok(Watch { sources })
    }

    pub fn load(city_root: &Path) -> Result<Watch, AxError> {
        let path = watch_path(city_root);
        match std::fs::read_to_string(&path) {
            Ok(text) => Watch::parse(&text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Watch::default()),
            Err(err) => Err(AxError::failure(
                AxCode::StorageFatal,
                "read the city watch table",
                format!("{}: {err}", path.display()),
            )
            .with_recovery("fix the file's permissions; a watch table that exists is read")),
        }
    }

    #[must_use]
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }

    #[must_use]
    pub fn listening(&self, standing: &[Address]) -> Vec<&Source> {
        self.sources
            .iter()
            .filter(|source| {
                standing
                    .iter()
                    .any(|building| building.as_str() == source.building())
            })
            .collect()
    }
}

#[must_use]
pub fn watch_path(city_root: &Path) -> PathBuf {
    city_root.join(WATCH_FILE)
}

fn refuse(subject: String) -> AxError {
    AxError::failure(AxCode::ConfigInvalid, "read the city watch table", subject).with_recovery(
        "each `[[source]]` needs `name`, `matches` and `addr`; `starts_work` defaults to false",
    )
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WatchFile {
    #[serde(default)]
    source: Vec<SourceRow>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceRow {
    name: String,
    matches: String,
    addr: String,
    #[serde(default)]
    starts_work: bool,
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    const TABLE: &str = "\
[[source]]
name = \"github\"
matches = \"pull request\"
addr = \"lab/room1\"
starts_work = true

[[source]]
name = \"mail\"
matches = \"invoice\"
addr = \"mill/room1\"
";

    #[test]
    fn a_demolished_building_stops_listening_without_a_second_list() {
        let watch = Watch::parse(TABLE).unwrap();
        let standing = vec![Address::parse("lab").unwrap()];
        let live = watch.listening(&standing);
        assert_eq!(live.len(), 1);
        assert_eq!(live[0].name(), "github");
        assert_eq!(
            watch.listening(&[]).len(),
            0,
            "a city with no buildings hears nothing"
        );
    }

    #[test]
    fn an_empty_match_is_refused_where_it_is_written() {
        let err = Watch::parse("[[source]]\nname = \"x\"\nmatches = \"\"\naddr = \"lab/room1\"\n")
            .unwrap_err();
        assert_eq!(err.code(), &AxCode::ConfigInvalid);
        assert!(err.subject().contains("takes everything"));
    }
}
