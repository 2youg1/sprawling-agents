// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn encoded_picture(format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::DynamicImage::new_rgb8(1, 1)
        .write_to(&mut std::io::Cursor::new(&mut bytes), format)
        .unwrap();
    bytes
}

#[test]
fn a_picture_one_byte_past_four_mib_is_refused_by_the_picture_cap() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("lab")).unwrap();
    let mut bytes = encoded_picture(image::ImageFormat::Png);
    bytes.resize(4_194_305, 0);
    std::fs::write(dir.path().join("lab/large.png"), bytes).unwrap();
    let (tool, _catalog) = tool(dir.path());

    let err = tool.invoke(&call("lab/large.png")).unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
    assert!(err.recovery().contains("4194304"), "{err}");
}
