// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::super::{Absence, Fault, Platform, Presence, Version};

pub(super) fn font_at(
    platform: Platform,
    home: Option<PathBuf>,
    local_app_data: Option<OsString>,
    files: &[&str],
) -> Presence {
    let system = match platform {
        Platform::Windows => windows_font_root(),
        Platform::MacOs => Ok(vec![PathBuf::from("/Library/Fonts")]),
        Platform::Linux => Ok(vec![
            PathBuf::from("/usr/local/share/fonts"),
            PathBuf::from("/usr/share/fonts"),
        ]),
    };
    font_in(
        platform,
        FontLocations {
            home,
            local_app_data,
            system,
        },
        files,
    )
}

struct FontLocations {
    home: Option<PathBuf>,
    local_app_data: Option<OsString>,
    system: Result<Vec<PathBuf>, UnreadableRoot>,
}

struct UnreadableRoot {
    at: PathBuf,
    said: String,
}

#[cfg(windows)]
fn windows_font_root() -> Result<Vec<PathBuf>, UnreadableRoot> {
    crate::privacy::windows::system_root()
        .map(|root| vec![root.join("Fonts")])
        .map_err(|err| UnreadableRoot {
            at: crate::privacy::windows::system_root_location(),
            said: err.to_string(),
        })
}

#[cfg(not(windows))]
fn windows_font_root() -> Result<Vec<PathBuf>, UnreadableRoot> {
    Ok(Vec::new())
}

fn font_in(platform: Platform, locations: FontLocations, files: &[&str]) -> Presence {
    let mut roots = Vec::new();
    if let Platform::Windows = platform
        && let Some(local) = locations.local_app_data
    {
        roots.push(
            PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }
    if let Some(home) = locations.home.as_ref() {
        match platform {
            Platform::Windows => roots.push(
                home.join("scoop")
                    .join("apps")
                    .join("maple-mono-nf-cn")
                    .join("current"),
            ),
            Platform::MacOs => roots.push(home.join("Library").join("Fonts")),
            Platform::Linux => {
                roots.push(home.join(".local").join("share").join("fonts"));
                roots.push(home.join(".fonts"));
            }
        }
    }
    let depth = if matches!(platform, Platform::Linux) {
        4
    } else {
        0
    };

    let mut trouble: Option<Presence> = None;
    for root in roots {
        for file in files {
            match font_under(&root, file, depth) {
                Some(answer @ Presence::Present { .. }) => return answer,
                Some(answer @ Presence::Broken { .. }) => {
                    trouble.get_or_insert(answer);
                }
                _ => {}
            }
        }
    }
    match locations.system {
        Ok(roots) => {
            for root in roots {
                for file in files {
                    match font_under(&root, file, depth) {
                        Some(answer @ Presence::Present { .. }) => return answer,
                        Some(answer @ Presence::Broken { .. }) => {
                            trouble.get_or_insert(answer);
                        }
                        _ => {}
                    }
                }
            }
        }
        Err(UnreadableRoot { at, said }) => {
            trouble.get_or_insert(Presence::Broken {
                at,
                fault: Fault::Unreadable(said),
            });
        }
    }
    if let Some(answer) = trouble {
        return answer;
    }
    if locations.home.is_none() {
        Presence::Absent(Absence::NoHome)
    } else {
        Presence::Absent(Absence::NotInstalled)
    }
}

fn font_under(root: &Path, file: &str, depth: usize) -> Option<Presence> {
    let candidate = root.join(file);
    match std::fs::metadata(&candidate) {
        Ok(meta) if meta.is_file() => {
            return Some(Presence::Present {
                at: candidate,
                version: Version::Silent,
            });
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => {
            return Some(Presence::Broken {
                at: candidate,
                fault: Fault::Unreadable(err.to_string()),
            });
        }
    }
    if depth == 0 {
        return None;
    }
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
        Err(err) => {
            return Some(Presence::Broken {
                at: root.to_path_buf(),
                fault: Fault::Unreadable(err.to_string()),
            });
        }
    };
    let mut directories = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                return Some(Presence::Broken {
                    at: root.to_path_buf(),
                    fault: Fault::Unreadable(err.to_string()),
                });
            }
        };
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => directories.push(entry.path()),
            Ok(_) => {}
            Err(err) => {
                return Some(Presence::Broken {
                    at: entry.path(),
                    fault: Fault::Unreadable(err.to_string()),
                });
            }
        }
    }
    directories.sort();
    for directory in directories {
        if let Some(answer) = font_under(&directory, file, depth.saturating_sub(1)) {
            return Some(answer);
        }
    }
    None
}
