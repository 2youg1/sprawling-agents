// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::Address;

pub(super) fn listing_answer(city_root: &Path, at: Option<Address>) -> wire::ListingAnswer {
    wire::ListingAnswer {
        entries: list(&resolve(city_root, at.as_ref())),
        at,
    }
}

pub(super) fn resolve(city_root: &Path, at: Option<&Address>) -> std::path::PathBuf {
    match at {
        Some(addr) => city_root.join(addr.as_str()),
        None => city_root.to_path_buf(),
    }
}

fn list(dir: &Path) -> Vec<wire::Entry> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut directories = Vec::new();
    let mut files = Vec::new();
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();

        let Ok(meta) = std::fs::metadata(entry.path()) else {
            continue;
        };
        if meta.is_dir() {
            directories.push(wire::Entry {
                name,
                kind: wire::EntryKind::Directory,
            });
        } else {
            files.push(wire::Entry {
                name,
                kind: wire::EntryKind::File { bytes: meta.len() },
            });
        }
    }
    directories.sort_by(|a, b| a.name.cmp(&b.name));
    files.sort_by(|a, b| a.name.cmp(&b.name));
    directories.extend(files);
    directories
}
