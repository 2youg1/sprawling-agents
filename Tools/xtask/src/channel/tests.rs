// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::platform::{PLATFORMS, ROOT_PACKAGE};

#[test]
fn channel_packages_preserve_the_archive_binary_and_dispatch_both_runtimes() {
    use std::io::Write as _;
    let fixture = std::env::temp_dir().join(format!("sprawling-channel-{}", std::process::id()));
    let assets = fixture.join("assets");
    std::fs::create_dir_all(&assets).unwrap();
    std::fs::write(
        fixture.join("Cargo.toml"),
        "[workspace.package]
version = '0.0.10'
repository = 'https://example.invalid/source'
description = 'fixture description'
",
    )
    .unwrap();
    std::fs::create_dir_all(fixture.join("Mei")).unwrap();
    std::fs::write(
        fixture.join("Mei/Cargo.toml"),
        "[package]\ndescription = 'Archetype:Mei fixture'\n",
    )
    .unwrap();
    let row = &PLATFORMS[0];
    let archive = assets.join(format!("sprawling-0.0.10{}", row.suffix));
    let mut zip = zip::ZipWriter::new(std::fs::File::create(archive).unwrap());
    zip.start_file(
        format!("archive/{}", row.binary),
        zip::write::SimpleFileOptions::default()
            .system(zip::System::Unix)
            .unix_permissions(0o755),
    )
    .unwrap();
    zip.write_all(b"archive binary bytes").unwrap();
    zip.finish().unwrap();
    for row in PLATFORMS.iter().filter(|row| row.os != "win32") {
        let archive = assets.join(format!("mei-0.0.10{}", row.suffix));
        let mut zip = zip::ZipWriter::new(std::fs::File::create(archive).unwrap());
        zip.start_file(
            "archive/mei",
            zip::write::SimpleFileOptions::default()
                .system(zip::System::Unix)
                .unix_permissions(0o755),
        )
        .unwrap();
        zip.write_all(b"Mei archive binary bytes").unwrap();
        zip.start_file(
            "archive/calyx",
            zip::write::SimpleFileOptions::default()
                .system(zip::System::Unix)
                .unix_permissions(0o755),
        )
        .unwrap();
        zip.write_all(b"Calyx archive binary bytes").unwrap();
        zip.finish().unwrap();
    }
    let out = fixture.join("npm");
    super::run(&fixture, "v0.0.10-261005", &assets, &out).unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(out.join(ROOT_PACKAGE).join("package.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(manifest["bin"]["sprawling"], "bin/sprawling.js");
    assert_eq!(manifest["bin"][super::RUNTIME_ENTRY], "bin/sprawling.cmd");
    assert_eq!(manifest["description"], "fixture description");
    assert_eq!(
        std::fs::read(out.join(row.package).join("bin").join(row.binary)).unwrap(),
        b"archive binary bytes"
    );
    assert_eq!(
        std::fs::read_to_string(out.join(ROOT_PACKAGE).join("bin/sprawling.cmd")).unwrap(),
        super::LAUNCHER
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        assert_eq!(
            std::fs::metadata(out.join(row.package).join("bin").join(row.binary))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o755
        );
    }
    let mei_root = out.join("@sprawling/mei");
    let mei_manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(mei_root.join("package.json")).unwrap()).unwrap();
    assert_eq!(mei_manifest["bin"]["mei"], "bin/mei.js");
    assert_eq!(mei_manifest["bin"]["calyx"], "bin/calyx.js");
    assert_eq!(mei_manifest["bin"].as_object().unwrap().len(), 2);
    assert_eq!(
        mei_manifest["scripts"]["postinstall"],
        "bun bin/postinstall.js"
    );
    assert!(
        std::fs::read_to_string(mei_root.join("bin/mei.js"))
            .unwrap()
            .starts_with("#!/usr/bin/env bun\n")
    );
    assert_eq!(
        std::fs::read(mei_root.join("bin/mei.js")).unwrap(),
        std::fs::read(mei_root.join("bin/calyx.js")).unwrap()
    );
    assert!(
        std::fs::read_to_string(mei_root.join("bin/postinstall.js"))
            .unwrap()
            .contains("Fix your PATH")
    );
    assert!(!mei_root.join("bin/mei.cmd").exists());
    assert_eq!(
        mei_manifest["optionalDependencies"]
            .as_object()
            .unwrap()
            .len(),
        2
    );
    for row in PLATFORMS.iter().filter(|row| row.os != "win32") {
        let package = super::mei_package(row).expect("a POSIX row has a Mei package");
        assert_eq!(
            std::fs::read(out.join(package).join("bin/mei")).unwrap(),
            b"Mei archive binary bytes"
        );
        assert_eq!(
            std::fs::read(out.join(package).join("bin/calyx")).unwrap(),
            b"Calyx archive binary bytes"
        );
    }
    std::fs::remove_dir_all(fixture).unwrap();
}
