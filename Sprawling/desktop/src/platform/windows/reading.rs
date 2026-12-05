// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::Value;

use super::encode::{self, Format, Wanted};
use super::geometry::Inset;
use super::keys::Modifier;
use crate::refusal::{Refusal, RefusalCode};

const NOTCHES_BY_DEFAULT: i32 = -3;

pub(super) fn text<'a>(arguments: &'a Value, field: &str) -> Option<&'a str> {
    arguments.get(field).and_then(Value::as_str)
}

pub(super) fn held(arguments: &Value) -> Result<Vec<Modifier>, Refusal> {
    let Some(named) = arguments.get("modifiers") else {
        return Ok(Vec::new());
    };
    let Some(listed) = named.as_array() else {
        return Err(not_a_modifier("`modifiers` is not a list"));
    };
    listed
        .iter()
        .map(|one| {
            one.as_str()
                .ok_or_else(|| not_a_modifier("a modifier in the list is not a name"))
                .and_then(Modifier::parse)
        })
        .collect()
}

fn not_a_modifier(subject: &str) -> Refusal {
    Refusal::new(
        RefusalCode::InvalidArgs,
        "act on a window",
        subject.to_owned(),
        "send `modifiers` as an array of ctrl, alt, shift or win",
    )
}

pub(super) fn inset(arguments: &Value, field: &str) -> Option<Inset> {
    let at = arguments.get(field)?;
    Some(Inset {
        x: whole_signed(at, "x")?,
        y: whole_signed(at, "y")?,
    })
}

pub(super) fn whole(arguments: &Value, field: &str) -> Result<Option<u32>, Refusal> {
    match arguments.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(given) => given
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
            .map(Some)
            .ok_or_else(|| not_whole(field)),
    }
}

pub(super) fn generation(arguments: &Value) -> Result<Option<u64>, Refusal> {
    match arguments.get("generation") {
        None | Some(Value::Null) => Ok(None),
        Some(given) => given
            .as_u64()
            .map(Some)
            .ok_or_else(|| not_whole("generation")),
    }
}

pub(super) fn asked_for(arguments: &Value) -> Result<Wanted, Refusal> {
    let format = match text(arguments, "format") {
        Some(named) => Format::parse(named)?,
        None => encode::DEFAULT_FORMAT,
    };
    Ok(Wanted {
        format,
        scale: match whole(arguments, "scale")? {
            None => encode::DEFAULT_SCALE,
            Some(asked) if asked == 0 || asked > encode::SCALE_MAX => {
                return Err(outside_domain("scale", asked, 1, encode::SCALE_MAX));
            }
            Some(asked) => asked,
        },
        quality: match whole(arguments, "quality")? {
            None => encode::DEFAULT_QUALITY,
            Some(asked) => admitted_quality(asked)?,
        },
    })
}

fn admitted_quality(asked: u32) -> Result<u8, Refusal> {
    kernel::consts_policy::IMAGE_QUALITY
        .admit(asked)
        .map_err(|refused| {
            Refusal::new(
                RefusalCode::InvalidArgs,
                refused.action(),
                refused.subject(),
                refused.recovery(),
            )
        })?;
    u8::try_from(asked).map_err(|_| {
        Refusal::new(
            RefusalCode::InvalidArgs,
            "encode a picture",
            format!("quality {asked} is not a byte"),
            "pass a quality the tool's schema describes",
        )
    })
}

fn outside_domain(field: &str, asked: u32, low: u32, high: u32) -> Refusal {
    let subject = format!("`{field}` {asked} is outside {low}..={high}");
    let recovery =
        format!("pass `{field}` between {low} and {high}, as this tool's schema describes");
    Refusal::new(
        RefusalCode::InvalidArgs,
        "use the desktop",
        subject,
        &recovery,
    )
}

pub(super) fn region(arguments: &Value) -> Result<Option<(u32, u32, u32, u32)>, Refusal> {
    let Some(asked) = arguments.get("region") else {
        return Ok(None);
    };
    let side = |field: &str| {
        asked
            .get(field)
            .and_then(Value::as_i64)
            .and_then(|value| u32::try_from(value).ok())
    };
    let (Some(x), Some(y), Some(width), Some(height)) = (
        side("x"),
        side("y"),
        side("width").filter(|span| *span > 0),
        side("height").filter(|span| *span > 0),
    ) else {
        return Err(Refusal::new(
            RefusalCode::InvalidArgs,
            "capture a window",
            "that region is not four whole numbers inside the window".to_owned(),
            "send `region` as `x`, `y`, `width` and `height`, none of them negative and neither \
             side zero",
        ));
    };
    Ok(Some((x, y, width, height)))
}

pub(super) fn notches(arguments: &Value) -> i32 {
    arguments
        .get("to")
        .and_then(|to| whole_signed(to, "y"))
        .unwrap_or(NOTCHES_BY_DEFAULT)
}

fn whole_signed(object: &Value, field: &str) -> Option<i32> {
    object
        .get(field)
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
}

fn not_whole(field: &str) -> Refusal {
    Refusal::new(
        RefusalCode::InvalidArgs,
        "use the desktop",
        format!("`{field}` is not a whole number this server can use"),
        "send it as a non-negative integer, as this tool's schema describes",
    )
}

pub(super) fn missing(action: &str, field: &str, what: &str) -> Refusal {
    Refusal::new(
        RefusalCode::InvalidArgs,
        "act on a window",
        format!("`{action}` was asked for without `{field}`"),
        &format!("send `{field}`: {what}"),
    )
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
    use super::*;
    use serde_json::json;

    #[test]
    fn a_number_that_is_present_and_unusable_is_refused_rather_than_defaulted() {
        for wrong in [json!(-4), json!("100"), json!(1.5), json!(null)] {
            let arguments = json!({ "scale": wrong });
            if arguments["scale"].is_null() {
                assert_eq!(whole(&arguments, "scale").unwrap(), None);
                continue;
            }
            let refusal = whole(&arguments, "scale")
                .expect_err("a scale this server cannot use is not a scale of 100");
            assert_eq!(refusal.as_error()["data"]["code"], "E_INVALID_ARGS");
        }
        assert_eq!(whole(&json!({ "scale": 50 }), "scale").unwrap(), Some(50));
        assert_eq!(whole(&json!({}), "scale").unwrap(), None);
    }
}
