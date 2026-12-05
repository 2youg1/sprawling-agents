// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};

use kernel::layout::CityLayout;
use kernel::{AxCode, AxError, TimeMs};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Preference,

    Decision,

    Correction,

    Fact,
}

impl Kind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Preference => "preference",
            Kind::Decision => "decision",
            Kind::Correction => "correction",
            Kind::Fact => "fact",
        }
    }

    pub fn parse(raw: &str) -> Result<Kind, AxError> {
        match raw {
            "preference" => Ok(Kind::Preference),
            "decision" => Ok(Kind::Decision),
            "correction" => Ok(Kind::Correction),
            "fact" => Ok(Kind::Fact),
            other => Err(AxError::failure(
                AxCode::InvalidArgs,
                "read an archive kind",
                other.to_owned(),
            )
            .with_recovery("preference, decision, correction or fact")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,

    pub day: u64,

    pub subject: String,

    pub at: PathBuf,
}

#[must_use]
pub fn day_of(at: TimeMs) -> u64 {
    at.value().saturating_div(86_400_000)
}

pub fn entry(
    city_root: &Path,
    building: &kernel::Address,
    kind: Kind,
    at: TimeMs,
    subject: &str,
) -> Result<Entry, AxError> {
    if subject.trim().is_empty() {
        return Err(AxError::failure(
            AxCode::InvalidArgs,
            "file an archive entry",
            "an entry with no subject".to_owned(),
        )
        .with_recovery("give it the line you would want to see months from now"));
    }
    let day = day_of(at);
    Ok(Entry {
        kind,
        day,
        subject: subject.trim().to_owned(),
        at: CityLayout::new(city_root)
            .archive(building)
            .join(kind.as_str())
            .join(format!("{day}-{}.md", slug(subject))),
    })
}

pub fn file(entry: &Entry, body: &str) -> Result<(), AxError> {
    let text = format!("# {}\n\n{body}\n", entry.subject);
    crate::document::replace(&entry.at, text.as_bytes())
}

pub fn index(city_root: &Path, building: &kernel::Address) -> Result<Vec<Entry>, AxError> {
    let root = CityLayout::new(city_root).archive(building);
    let mut entries = Vec::new();
    if !root.exists() {
        return Ok(entries);
    }
    for kind in [
        Kind::Preference,
        Kind::Decision,
        Kind::Correction,
        Kind::Fact,
    ] {
        let dir = root.join(kind.as_str());
        if !dir.exists() {
            continue;
        }
        let listed = std::fs::read_dir(&dir).map_err(|err| {
            AxError::failure(
                AxCode::StorageFatal,
                "read an archive",
                format!("{}: {err}", dir.display()),
            )
            .with_recovery(
                "give this process permission to list the archive directory named \
                 above, then ask for the archive again",
            )
        })?;
        for item in listed {
            let path = item
                .map_err(|err| {
                    AxError::failure(
                        AxCode::StorageFatal,
                        "read an archive",
                        format!("{}: {err}", dir.display()),
                    )
                    .with_recovery(
                        "give this process permission to list the archive directory \
                         named above, then ask for the archive again",
                    )
                })?
                .path();
            if path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|err| {
                AxError::failure(
                    AxCode::StorageFatal,
                    "read an archive entry",
                    format!("{}: {err}", path.display()),
                )
                .with_recovery(
                    "give this process permission to read the file named above, or \
                     move it out of the archive directory",
                )
            })?;
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default();
            let day = stem
                .split_once('-')
                .and_then(|(day, _)| day.parse::<u64>().ok())
                .unwrap_or_default();
            entries.push(Entry {
                kind,
                day,
                subject: subject_of(&text),
                at: path,
            });
        }
    }
    entries.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then(left.day.cmp(&right.day))
            .then(left.subject.cmp(&right.subject))
    });
    Ok(entries)
}

fn subject_of(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .trim_start_matches(['#', ' '])
        .to_owned()
}

fn slug(subject: &str) -> String {
    let mut out = String::new();
    for ch in subject.trim().chars() {
        if out.chars().count() >= 48 {
            break;
        }
        if ch.is_ascii_alphanumeric() {
            out.extend(ch.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed = out.trim_end_matches('-').to_owned();
    if trimmed.is_empty() {
        "entry".to_owned()
    } else {
        trimmed
    }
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
    use kernel::Address;

    fn lab() -> Address {
        Address::parse("lab").unwrap()
    }

    #[test]
    fn an_entry_without_a_line_worth_reading_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        assert!(entry(dir.path(), &lab(), Kind::Fact, TimeMs::new(0), "   ").is_err());
    }
}
