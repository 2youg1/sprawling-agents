// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use base64::Engine as _;
use serde_json::json;

fn shot(width: u32, height: u32, paint: impl Fn(u32, u32) -> u8) -> Shot {
    let mut raw = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let value = paint(x, y);
            raw.extend_from_slice(&[value, value, value, 255]);
        }
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a header this build wrote");
        writer
            .write_image_data(&raw)
            .expect("pixels this build made");
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Shot::read(&json!({ "data": encoded }), ImageType::Png).expect("bytes this build wrote")
}

fn blank() -> Shot {
    shot(96, 96, |_, _| 255)
}

#[test]
fn one_pixel_that_moved_is_reported_inside_one_box() {
    let after = shot(96, 96, |x, y| if (x, y) == (40, 50) { 0 } else { 255 });
    let difference = diff(&blank(), &after).unwrap();
    assert_eq!(
        difference.changed_q4(),
        1,
        "one pixel of 9216 is one ten-thousandth, rounded down"
    );
    assert_eq!(difference.boxes().len(), 1);
    let found = difference.boxes()[0];
    assert!(found.covers(40, 50), "{found:?}");
    assert!(!found.covers(0, 0), "{found:?}");
}
