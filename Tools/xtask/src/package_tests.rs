// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code"
)]

use super::{ReleaseTarget, run_mei};

#[test]
fn mei_archive_carries_its_posix_binary_guide_and_licence() {
    let root = std::env::temp_dir().join(format!("sprawling-mei-package-{}", std::process::id()));
    if root.exists() {
        std::fs::remove_dir_all(&root).unwrap();
    }
    let triple = "x86_64-unknown-linux-musl";
    let release = root.join("target").join(triple).join("release");
    std::fs::create_dir_all(&release).unwrap();
    std::fs::create_dir_all(root.join("Mei")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace.package]\nversion = '0.0.17'\n",
    )
    .unwrap();
    std::fs::write(root.join("Mei/README.md"), b"guide").unwrap();
    std::fs::write(root.join("LICENSE"), b"licence").unwrap();
    std::fs::write(release.join("mei"), b"Mei binary").unwrap();
    std::fs::write(release.join("calyx"), b"Calyx binary").unwrap();

    let target = ReleaseTarget::Triple(triple.to_owned());
    run_mei(&root, &target).unwrap();
    let stem = format!("mei-0.0.17-{triple}");
    let archive = root.join("target/package").join(format!("{stem}.zip"));
    let mut zip = zip::ZipArchive::new(std::fs::File::open(archive).unwrap()).unwrap();
    let names: Vec<String> = (0..zip.len())
        .map(|index| zip.by_index(index).unwrap().name().unwrap().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            format!("{stem}/mei"),
            format!("{stem}/calyx"),
            format!("{stem}/README.md"),
            format!("{stem}/LICENSE")
        ]
    );
    assert_eq!(zip.by_index(0).unwrap().unix_mode().unwrap() & 0o111, 0o111);
    std::fs::remove_dir_all(root).unwrap();
}
