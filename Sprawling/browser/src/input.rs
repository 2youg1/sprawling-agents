// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxCode, AxError};
use serde_json::{Map, Value, json};

use crate::act::{Point, STEPS_MAX};
use crate::port::Frame;
use crate::session::{ContextId, Session};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DragPath {
    pub from: Origin,
    pub to: Point,
    pub steps: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Element(String),

    Viewport(Point),
}

const SHARED_ID_DEPTH_MAX: u8 = 8;

pub fn pointer_frame(
    session: &mut Session,
    context: &ContextId,
    path: &DragPath,
) -> Result<Frame, AxError> {
    let (origin, to, steps) = (&path.from, path.to, path.steps);
    if steps == 0 || steps > STEPS_MAX {
        return Err(AxError::failure(
            AxCode::InvalidArgs,
            "drag on a page",
            format!("{steps} steps"),
        )
        .with_recovery(format!(
            "pass between 1 and {STEPS_MAX} intermediate pointer moves"
        )));
    }
    let mut actions: Vec<Value> = Vec::new();
    match origin {
        Origin::Element(shared_id) => {
            actions.push(json!({
                "type": "pointerMove",
                "x": 0,
                "y": 0,
                "origin": { "type": "element", "element": { "sharedId": shared_id } },
            }));
        }
        Origin::Viewport(from) => {
            actions.push(json!({
                "type": "pointerMove",
                "x": from.x,
                "y": from.y,
                "origin": "viewport",
            }));
        }
    }
    actions.push(json!({ "type": "pointerDown", "button": 0 }));
    if let Origin::Viewport(from) = origin {
        let span_x = to.x.checked_sub(from.x).ok_or_else(step_overflow)?;
        let span_y = to.y.checked_sub(from.y).ok_or_else(step_overflow)?;
        for step in 1..steps {
            let along = i64::from(step);
            let count = i64::from(steps);
            let x = from
                .x
                .checked_add(
                    span_x
                        .checked_mul(along)
                        .and_then(|v| v.checked_div(count))
                        .ok_or_else(step_overflow)?,
                )
                .ok_or_else(step_overflow)?;
            let y = from
                .y
                .checked_add(
                    span_y
                        .checked_mul(along)
                        .and_then(|v| v.checked_div(count))
                        .ok_or_else(step_overflow)?,
                )
                .ok_or_else(step_overflow)?;
            actions.push(json!({
                "type": "pointerMove",
                "x": x,
                "y": y,
                "origin": "viewport",
            }));
        }
    }
    actions.push(json!({
        "type": "pointerMove",
        "x": to.x,
        "y": to.y,
        "origin": "viewport",
    }));
    actions.push(json!({ "type": "pointerUp", "button": 0 }));
    session.frame(
        "input.performActions",
        json!({
            "context": context.as_str(),
            "actions": [{
                "type": "pointer",
                "id": "mouse",
                "parameters": { "pointerType": "mouse" },
                "actions": actions,
            }],
        }),
    )
}

pub fn wheel_frame(
    session: &mut Session,
    context: &ContextId,
    at: Option<Point>,
    by: Point,
) -> Result<Frame, AxError> {
    let mut action = Map::new();
    action.insert("type".to_owned(), Value::String("scroll".to_owned()));
    if let Some(at) = at {
        action.insert("x".to_owned(), Value::from(at.x));
        action.insert("y".to_owned(), Value::from(at.y));
        action.insert("origin".to_owned(), Value::String("viewport".to_owned()));
    }
    action.insert("deltaX".to_owned(), Value::from(by.x));
    action.insert("deltaY".to_owned(), Value::from(by.y));
    session.frame(
        "input.performActions",
        json!({
            "context": context.as_str(),
            "actions": [{
                "type": "wheel",
                "id": "wheel",
                "actions": [Value::Object(action)],
            }],
        }),
    )
}

pub fn shared_id_of(value: &Value) -> Result<String, AxError> {
    if let Some(found) = seek_shared_id(value, SHARED_ID_DEPTH_MAX) {
        return Ok(found);
    }
    Err(AxError::failure(
        AxCode::WireMismatch,
        "resolve a page element",
        "the reply carried no element id",
    )
    .with_recovery(
        "take a fresh snapshot and act again; an element that left the page cannot be dragged",
    ))
}

fn seek_shared_id(value: &Value, depth: u8) -> Option<String> {
    if depth == 0 {
        return None;
    }
    let next = depth.saturating_sub(1);
    match value {
        Value::Object(map) => {
            if let Some(Value::String(id)) = map.get("sharedId") {
                return Some(id.clone());
            }
            map.values().find_map(|child| seek_shared_id(child, next))
        }
        Value::Array(items) => items.iter().find_map(|child| seek_shared_id(child, next)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => None,
    }
}

fn step_overflow() -> AxError {
    AxError::failure(
        AxCode::InvalidArgs,
        "drag on a page",
        "the pointer path does not fit a coordinate",
    )
    .with_recovery("drag a shorter distance, or in more than one call")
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

    fn context() -> ContextId {
        ContextId::parse("c1").unwrap()
    }

    #[test]
    fn a_step_count_outside_the_bound_is_refused() {
        let mut session = Session::new();
        let err = pointer_frame(
            &mut session,
            &context(),
            &DragPath {
                from: Origin::Viewport(Point { x: 0, y: 0 }),
                to: Point { x: 1, y: 1 },
                steps: STEPS_MAX.saturating_add(1),
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), &AxCode::InvalidArgs);
    }
}
