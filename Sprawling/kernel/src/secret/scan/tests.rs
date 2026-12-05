// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use proptest::prelude::*;

#[test]
fn a_bare_hex_run_still_does_not_hit_without_its_prefix() {
    let hex64 = "0f1e2d3c".repeat(8);
    assert!(scan(format!("prev: {hex64}").as_bytes()).is_empty());
}

proptest! {

    #[test]
    fn scan_is_total_and_in_bounds(bytes in proptest::collection::vec(any::<u8>(), 0..256)) {
        for hit in scan(&bytes) {
            prop_assert!(hit.start.checked_add(hit.len).unwrap() <= bytes.len());
        }
    }

    #[test]
    fn scan_matches_the_reference_on_any_bytes(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        prop_assert_eq!(scan(&bytes), reference::scan(&bytes));
    }
}

#[test]
fn scan_matches_the_reference_on_the_test_corpus() {
    let mixed = "a1B2c3D4e5".repeat(9);
    let hex40 = ["9f3c1a7e5b", "20d48c6f1e", "a7b3905d2c", "e81f64b07a"].concat();
    let hex64 = "0f1e2d3c".repeat(8);
    let token = ["kJ8vQ2xR9m", "W4nZ7pL3sT", "6yB1cD5fG0", "hN8aE2iU4o"].concat();
    let mut corpus = vec![
        format!("config = \"sk-ant-{mixed}\" # key"),
        format!("token = {token} ok"),
        format!("prev: {}", "ab".repeat(32)),
        "run: 0198f6a2-7c4a-7bbb-9d1e-000000000001".to_owned(),
        format!("HMAC_KEY={hex40}"),
        format!("api_token: \"{hex40}\""),
        format!("{{\"secret\": \"{hex40}\"}}"),
        format!("commit {hex40} oid={hex40} KEY={}", "0f1e2d3c".repeat(5)),
        format!("KEY=gsk_{}", "a1B2c3D4e5".repeat(5)),
        format!("密钥 KEY = '{hex40}' 和 {token}é {mixed}"),
    ];
    for shape in &SECRET_SHAPES {
        corpus.push(format!("KEY={}{hex64}{mixed}", shape.prefix));
        corpus.push(format!("{}{}{}", shape.prefix, shape.prefix, &mixed[..12]));
    }
    for text in corpus {
        assert_eq!(
            scan(text.as_bytes()),
            reference::scan(text.as_bytes()),
            "{text}"
        );
    }
}

mod reference {
    use super::super::{
        ENTROPY_SPAN_MIN_BYTES, SECRET_ENTROPY_MIN, Work, charset_admits,
        entropy_millibits_per_char, token_byte,
    };
    use crate::consts_external::SECRET_SHAPES;
    use crate::secret::hex_run::{HEX_ENTROPY_MIN_MILLIBITS, HEX_SPAN_MIN_BYTES, label_before};
    use crate::secret::names_a_credential;
    use crate::secret::span::SecretSpan;

    fn count(work: &mut Work, bytes: usize) {
        work.bytes_read += bytes as u64;
    }

    fn entropy(work: &mut Work, run: &[u8]) -> u64 {
        work.entropy_readings += 1;
        count(work, run.len());
        entropy_millibits_per_char(run)
    }

    fn mixed_alphabet(work: &mut Work, bytes: &[u8]) -> bool {
        count(work, 3 * bytes.len());
        let has_upper = bytes.iter().any(u8::is_ascii_uppercase);
        let has_lower = bytes.iter().any(u8::is_ascii_lowercase);
        let has_digit = bytes.iter().any(u8::is_ascii_digit);
        has_upper && has_lower && has_digit
    }

    fn entropy_passes(work: &mut Work, bytes: &[u8]) -> bool {
        let mb = entropy(work, bytes);
        let num = u64::from(SECRET_ENTROPY_MIN.num);
        let den = u64::from(SECRET_ENTROPY_MIN.den);
        mb.saturating_mul(den) >= num.saturating_mul(1000)
    }

    fn overlaps(a: &SecretSpan, start: usize, len: usize) -> bool {
        let a_end = a.start.saturating_add(a.len);
        let b_end = start.saturating_add(len);
        a.start < b_end && start < a_end
    }

    fn is_labelled_hex_secret(work: &mut Work, bytes: &[u8], start: usize, end: usize) -> bool {
        let Some(run) = bytes.get(start..end) else {
            return false;
        };
        run.len() >= HEX_SPAN_MIN_BYTES
            && run.iter().all(u8::is_ascii_hexdigit)
            && entropy(work, run) >= HEX_ENTROPY_MIN_MILLIBITS
            && bytes
                .get(..start)
                .and_then(label_before)
                .is_some_and(names_a_credential)
    }

    fn find_shape_hits(work: &mut Work, bytes: &[u8]) -> Vec<SecretSpan> {
        let mut hits = Vec::new();
        for shape in &SECRET_SHAPES {
            let prefix = shape.prefix.as_bytes();
            if prefix.is_empty() || bytes.len() < prefix.len() {
                continue;
            }
            count(work, bytes.len());
            let mut at = 0usize;
            while let Some(window) = bytes.get(at..) {
                let Some(rel) = window.windows(prefix.len()).position(|w| w == prefix) else {
                    break;
                };
                let start = at + rel;
                let body_start = start + prefix.len();
                let mut end = body_start;
                while bytes
                    .get(end)
                    .is_some_and(|b| charset_admits(shape.charset, *b))
                {
                    end += 1;
                }
                count(work, end - body_start);
                let total = end - start;
                let (min_len, max_len) = (usize::from(shape.len.0), usize::from(shape.len.1));
                if total >= min_len {
                    hits.push(SecretSpan {
                        start,
                        len: total.min(max_len),
                        provider: Some(shape.provider),
                    });
                }
                at = body_start;
            }
        }
        hits.sort_by_key(|h| (h.start, h.len));
        hits
    }

    pub(super) fn scan(bytes: &[u8]) -> Vec<SecretSpan> {
        scan_counting(bytes).0
    }

    pub(super) fn scan_counting(bytes: &[u8]) -> (Vec<SecretSpan>, Work) {
        let mut work = Work::default();
        let mut hits = find_shape_hits(&mut work, bytes);
        let mut at = 0usize;
        while at < bytes.len() {
            if !bytes.get(at).copied().is_some_and(token_byte) {
                at += 1;
                continue;
            }
            let mut end = at;
            while bytes.get(end).copied().is_some_and(token_byte) {
                end += 1;
            }
            let len = end - at;
            count(&mut work, len);
            if len >= ENTROPY_SPAN_MIN_BYTES
                && !hits.iter().any(|h| overlaps(h, at, len))
                && (bytes.get(at..end).is_some_and(|run| {
                    mixed_alphabet(&mut work, run) && entropy_passes(&mut work, run)
                }) || is_labelled_hex_secret(&mut work, bytes, at, end))
            {
                hits.push(SecretSpan {
                    start: at,
                    len,
                    provider: None,
                });
            }
            at = end;
        }
        hits.sort_by_key(|h| (h.start, h.len));
        (hits, work)
    }
}
