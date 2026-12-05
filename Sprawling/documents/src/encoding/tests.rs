// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn utf16_le(text: &str) -> Vec<u8> {
    let mut bytes = UTF16_LE_MARK.to_vec();
    bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    bytes
}

#[test]
fn decoded_text_encodes_back_to_its_own_bytes() {
    let marked = "\u{feff}行尾双空格  \r\n接续行。\n";
    assert_eq!(Encoding::Utf8Bom.decode(marked.as_bytes()).unwrap(), marked);
    let little = utf16_le("a\u{1d11e}b");
    let text = Encoding::Utf16Le.decode(&little).unwrap();
    assert_eq!(text, "\u{feff}a\u{1d11e}b");
    assert_eq!(utf16_le(text.trim_start_matches('\u{feff}')), little);
}
