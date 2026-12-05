// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use kernel::Address;

use super::holding::Views;
use super::prepared::Prepared;

impl Views {
    pub(in crate::views) fn find_ask(&self, under: &Address, text: &str) -> Prepared {
        Prepared::Find(self.city_root.clone(), under.clone(), text.to_owned())
    }
}

pub(in crate::views) fn find_answer(
    city_root: &Path,
    under: Address,
    text: String,
) -> wire::FindAnswer {
    let (paths, walked) = walk(&city_root.join(under.as_str()), &text.to_lowercase());
    wire::FindAnswer {
        under,
        text,
        paths,
        walked,
    }
}

fn walk(root: &Path, needle: &str) -> (Vec<Address>, wire::Walked) {
    let mut found = Vec::new();
    let mut seen: usize = 0;
    let mut levels: VecDeque<(PathBuf, String)> =
        VecDeque::from([(root.to_path_buf(), String::new())]);
    while let Some((dir, prefix)) = levels.pop_front() {
        for (name, is_dir) in entries(&dir) {
            seen = seen.saturating_add(1);
            if found.len() >= wire::FIND_MAX || seen > wire::FIND_WALK_MAX {
                return (found, wire::Walked::Cut);
            }
            let relative = format!("{prefix}{name}");
            if is_dir {
                if name != kernel::GIT_METADATA {
                    levels.push_back((dir.join(&name), format!("{relative}/")));
                }
            } else if name.to_lowercase().contains(needle)
                && let Ok(path) = Address::parse(&relative)
            {
                found.push(path);
            }
        }
    }
    (found, wire::Walked::Whole)
}

fn entries(dir: &Path) -> Vec<(String, bool)> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<(String, bool)> = read
        .flatten()
        .filter_map(|entry| {
            let kind = entry.file_type().ok()?;
            (!kind.is_symlink()).then(|| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    kind.is_dir(),
                )
            })
        })
        .collect();
    names.sort_unstable();
    names
}
