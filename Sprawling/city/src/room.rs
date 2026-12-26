// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::layout::{ARCHIVE_DIR, CityLayout};
use kernel::{Address, AxCode, AxError, SessionName};

const SUFFIX_LIMIT: u32 = 999;

pub fn all(city_root: &Path, building: &Address) -> Result<Vec<Address>, AxError> {
    let root = CityLayout::new(city_root).scope(building);
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let unreadable = |err: &std::io::Error| {
        AxError::failure(
            AxCode::StorageFatal,
            "list the rooms of a building",
            format!("{}: {err}", root.display()),
        )
        .with_recovery("check the building directory is readable")
    };
    let entries = std::fs::read_dir(&root).map_err(|err| unreadable(&err))?;
    let mut out = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| unreadable(&err))?;
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == ARCHIVE_DIR {
            continue;
        }
        if let Ok(addr) = Address::parse(&format!("{}/{name}", building.as_str())) {
            out.push(addr);
        }
    }

    out.sort_by(|left: &Address, right: &Address| left.as_str().cmp(right.as_str()));
    Ok(out)
}

pub fn open(city_root: &Path, building: &Address, name: &SessionName) -> Result<Address, AxError> {
    for attempt in 1..=SUFFIX_LIMIT {
        let candidate = if attempt == 1 {
            format!("{}/{}", building.as_str(), name.as_str())
        } else {
            format!("{}/{}-{attempt}", building.as_str(), name.as_str())
        };
        let addr = Address::parse(&candidate)?;
        let dir = CityLayout::new(city_root).scope(&addr);

        match std::fs::create_dir_all(dir.parent().unwrap_or(city_root))
            .and_then(|()| std::fs::create_dir(&dir))
        {
            Ok(()) => {
                crate::gitignore::seal_room(&dir)?;

                crate::spine_files::lay_out_handoff(&dir, &addr)?;
                return Ok(addr);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(AxError::failure(
                    AxCode::StorageFatal,
                    "open a room for this session",
                    format!("{}: {err}", dir.display()),
                )
                .with_recovery("check the city directory is writable"));
            }
        }
    }
    Err(AxError::failure(
        AxCode::InvalidArgs,
        "open a room for this session",
        name.as_str().to_owned(),
    )
    .with_recovery(
        "that name and its first 999 suffixes are taken; give this session another word",
    ))
}

pub fn prepare_checkout(checkout: &Path, room: &Address) -> Result<(), AxError> {
    use cap_fs_ext::DirExt;
    use cap_std::fs::Dir;

    if room.is_reserved() {
        return Err(AxError::failure(
            AxCode::InvalidArgs,
            "prepare a working directory",
            room.as_str(),
        )
        .with_recovery("choose a room outside the reserved metadata directories"));
    }
    let failed = |err: std::io::Error| {
        AxError::failure(
            AxCode::StorageFatal,
            "prepare a working directory",
            format!("{room}: {err}"),
        )
        .with_recovery(
            "check that every part of the room address is a writable directory without links",
        )
    };
    let mut parent =
        Dir::open_ambient_dir(checkout, cap_std::ambient_authority()).map_err(failed)?;
    for segment in room.as_str().split('/') {
        parent = match parent.open_dir_nofollow(segment) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                parent.create_dir(segment).map_err(failed)?;
                parent.open_dir_nofollow(segment).map_err(failed)?
            }
            result => result.map_err(failed)?,
        };
    }
    Ok(())
}

pub fn claim(city_root: &Path, room: &Address) -> Result<(), AxError> {
    if crate::building::Building::of(room)?.addr() == room {
        return Ok(());
    }
    let dir = CityLayout::new(city_root).scope(room);
    match std::fs::create_dir_all(dir.parent().unwrap_or(city_root))
        .and_then(|()| std::fs::create_dir(&dir))
    {
        Ok(()) => crate::gitignore::seal_room(&dir),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(err) => Err(AxError::failure(
            AxCode::StorageFatal,
            "make the room a dispatch works in",
            format!("{}: {err}", dir.display()),
        )
        .with_recovery("check the city directory is writable")),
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

    use kernel::Address;

    #[test]
    fn a_rooms_checkout_only_materializes_its_missing_directories() {
        let tree = tempfile::tempdir().unwrap();
        let room = Address::parse("lab/review/next").unwrap();
        let dir = tree.path().join(room.as_str());
        super::prepare_checkout(tree.path(), &room).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::write(dir.join("existing"), "kept").unwrap();
        super::prepare_checkout(tree.path(), &room).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("existing")).unwrap(),
            "kept"
        );
        for blocked in ["lab/review/next/existing", "lab/.git/a", "lab/.sprawling/a"] {
            assert!(
                super::prepare_checkout(tree.path(), &Address::parse(blocked).unwrap()).is_err()
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_checkout_never_follows_a_room_link() {
        let tree = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), tree.path().join("lab")).unwrap();
        let room = Address::parse("lab/review").unwrap();
        assert!(super::prepare_checkout(tree.path(), &room).is_err());
        assert!(!outside.path().join("review").exists());
    }

    #[test]
    fn a_claimed_rooms_seal_is_never_seen_half_written() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        const ROOMS: usize = 100;
        let dir = tempfile::tempdir().unwrap();
        let rooms: Vec<Address> = (0..ROOMS)
            .map(|n| Address::parse(&format!("lab/r{n}")).unwrap())
            .collect();
        let watching = AtomicUsize::new(0);
        let claimed = AtomicBool::new(false);
        let (seen, refused) = std::thread::scope(|scope| {
            let watcher = scope.spawn(|| {
                let mut seen = Vec::new();
                for (n, room) in rooms.iter().enumerate() {
                    let seal = dir.path().join(room.as_str()).join(".gitignore");
                    watching.store(n, Ordering::SeqCst);
                    loop {
                        if let Ok(bytes) = std::fs::read(&seal) {
                            seen.push(bytes);
                            break;
                        }
                        if claimed.load(Ordering::SeqCst) && !seal.exists() {
                            break;
                        }
                        std::hint::spin_loop();
                    }
                }
                seen
            });
            let mut refused = Vec::new();
            for (n, room) in rooms.iter().enumerate() {
                while watching.load(Ordering::SeqCst) < n {
                    std::hint::spin_loop();
                }
                if let Err(err) = super::claim(dir.path(), room) {
                    refused.push(err.to_string());
                }
            }
            claimed.store(true, Ordering::SeqCst);
            (watcher.join().unwrap(), refused)
        });
        let torn = seen
            .iter()
            .filter(|bytes| {
                bytes.as_slice() != format!("*\n!{}\n", crate::spine_files::HANDOFF_FILE).as_bytes()
            })
            .count();
        assert_eq!(
            (seen.len(), torn, refused),
            (ROOMS, 0, Vec::<String>::new()),
            "every room's seal is read whole"
        );
    }
}
