// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::Value;

use crate::ContainerImage;
use crate::address::{Address, SESSION_NAME_MAX, SessionName};
use crate::error::AxCode;
use crate::idem::IdemKey;
use crate::locator::{B3Hash, GitOid, Locator};
use crate::tool::ServerLabel;

fn string_schema(description: &str, pattern: Option<&str>) -> Schema {
    let mut schema = Schema::default();
    schema.insert("type".to_owned(), Value::from("string"));
    schema.insert("description".to_owned(), Value::from(description));
    if let Some(pattern) = pattern {
        schema.insert("pattern".to_owned(), Value::from(pattern));
    }
    schema
}

const ADDRESS_PATTERN: &str = concat!(
    r"^(?:[^/\\:\p{Cc}]*[^/\\:\p{Cc}.\p{White_Space}])",
    r"(?:/[^/\\:\p{Cc}]*[^/\\:\p{Cc}.\p{White_Space}])*$"
);

const RUN_ID_PATTERN: &str = r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$";

const SERVER_LABEL_PATTERN: &str = "^[a-z0-9]+$";

fn session_name_pattern() -> String {
    let head = r"^\p{White_Space}*(?:[^\p{White_Space}/\\:\p{Cc}.]|[^\p{White_Space}/\\:\p{Cc}]";
    let longest = SESSION_NAME_MAX.saturating_sub(2);
    let middle = format!(r"[^/\\:\p{{Cc}}]{{0,{longest}}}");
    let tail = r"[^/\\:\p{Cc}.\p{White_Space}])\p{White_Space}*$";
    format!("{head}{middle}{tail}")
}

impl JsonSchema for ContainerImage {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("ContainerImage")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "A full local immutable image ID admitted by ContainerImage::parse.",
            Some(&format!(
                r"^{}[{}]{{{}}}(?![\s\S])",
                Self::PREFIX,
                Self::HEX_DIGITS,
                Self::DIGEST_LENGTH
            )),
        )
    }
}

impl JsonSchema for AxCode {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("AxCode")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        let codes: Vec<Value> = AxCode::ALL
            .iter()
            .map(|code| Value::from(code.as_str()))
            .collect();
        let mut schema = string_schema(
            "One of the closed set of error codes, as `AxCode::as_str` spells it.",
            None,
        );
        schema.insert("enum".to_owned(), Value::Array(codes));
        schema
    }
}

impl JsonSchema for Address {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Address")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "A canonical relative path inside the city: `/`-separated segments, none empty, \
             none `.` or `..`, no backslash, no `:`, no control character, and no segment \
             ending in a dot or whitespace, as `kernel::Address::parse` accepts it.",
            Some(ADDRESS_PATTERN),
        )
    }
}

impl JsonSchema for ServerLabel {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("ServerLabel")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "How one external tool server is named inside this city: ascii lowercase letters \
             and digits, at least one, as `kernel::ServerLabel::parse` accepts it.",
            Some(SERVER_LABEL_PATTERN),
        )
    }
}

impl JsonSchema for crate::event::RunId {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("RunId")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "A run's identity in the one spelling the city writes it: a hyphenated uuid in \
             lower case, as `kernel::RunId::parse` accepts it. Bare hex, braces, the \
             `urn:uuid:` prefix and upper case are refused.",
            Some(RUN_ID_PATTERN),
        )
    }
}

impl JsonSchema for SessionName {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("SessionName")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        let pattern = session_name_pattern();
        string_schema(
            "What the User calls one session: one address segment of at most 64 characters, \
             with the whitespace at either end trimmed, as `kernel::address::SessionName::parse` \
             accepts it. The city refuses the reserved directory's own name as well.",
            Some(&pattern),
        )
    }
}

impl JsonSchema for IdemKey {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("IdemKey")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "The deduplication key of one outward action: `idem1-` then 32 lowercase hex digits.",
            Some("^idem1-[0-9a-f]{32}$"),
        )
    }
}

impl JsonSchema for B3Hash {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("B3Hash")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "A BLAKE3 digest: exactly 64 lowercase hex digits.",
            Some("^[0-9a-f]{64}$"),
        )
    }
}

impl JsonSchema for GitOid {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("GitOid")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "A git object id: exactly 40 lowercase hex digits.",
            Some("^[0-9a-f]{40}$"),
        )
    }
}

impl JsonSchema for Locator {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Locator")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(
            "Where content is: `cas:b3-<hash>` or `file:<address>@<oid>`, each with an optional `#L<a>-<b>` or `#B<a>-<b>` range, as `kernel::locator` parses it.",
            None,
        )
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code"
)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;
    use regex::Regex;

    use super::*;
    use crate::address::RESERVED_PREFIX;
    static SESSION_NAME_MATCHER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&session_name_pattern()).unwrap());

    fn boundary() -> Vec<String> {
        let mut pieces: Vec<String> = "a|ab|notes.md|.|..|.sprawling|.SPRAWLING|x."
            .split('|')
            .map(str::to_owned)
            .collect();
        pieces.insert(0, String::new());
        for glyph in "\u{0}\t \u{85}\u{a0}\u{200b}\u{feff}/\\:é中🦀".chars() {
            pieces.push(glyph.to_string());
        }
        for length in [61, 62, 63, 64, 65, 70] {
            pieces.push("x".repeat(length));
        }
        pieces
    }

    fn boundary_text() -> impl Strategy<Value = String> {
        prop::collection::vec(prop::sample::select(boundary()), 0..5)
            .prop_map(|pieces| pieces.concat())
    }

    proptest! {

        #[test]
        fn the_session_name_pattern_parts_from_the_constructor_on_one_word(raw in boundary_text()) {
            let matched = SESSION_NAME_MATCHER.is_match(&raw);
            let parsed = SessionName::parse(&raw).is_ok();
            prop_assert!(matched || !parsed);
            if matched && !parsed {
                prop_assert!(raw.trim().eq_ignore_ascii_case(RESERVED_PREFIX), "{}", raw);
            }
        }
    }
}
