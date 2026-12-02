// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::capability::{
    CapabilityAction, CapabilityCall, CapabilityError, CapabilitySession, ReportStage,
    ResourceSelector, ResultReport,
};
use crate::publication::{PageId, ParagraphId, ParagraphVersion, PublicationTime, RequestKey};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{Operation, Outcome};

pub(super) fn apply(
    authority: &mut CapabilitySession,
    operation: Operation,
    clock: impl FnOnce() -> Option<PublicationTime>,
) -> Outcome {
    match operation {
        Operation::List => match authority.tools_with_clock(clock) {
            Ok(actions) => Outcome::Listed(actions.into_iter().map(schema).collect()),
            Err(error) => refused(error),
        },
        Operation::Call { name, arguments } => {
            let Ok(action) = serde_json::from_value::<CapabilityAction>(Value::String(name)) else {
                return Outcome::UnknownTool;
            };
            let call = match action {
                CapabilityAction::PlanList => {
                    no_arguments(arguments).map(|()| CapabilityCall::PlanList)
                }
                CapabilityAction::ParagraphGet => paragraph(arguments),
                CapabilityAction::DraftCreate => draft(arguments),
                CapabilityAction::DiscussionPost => written(arguments, |body, request| {
                    CapabilityCall::DiscussionPost { body, request }
                }),
                CapabilityAction::TaskDelegate => delegation(arguments),
                CapabilityAction::ResultReturn => result(arguments),
                CapabilityAction::ChildResultGet => {
                    no_arguments(arguments).map(|()| CapabilityCall::ChildResultGet)
                }
            };
            let Some(call) = call else {
                return Outcome::InvalidArguments;
            };
            match authority.call_with_clock(call, clock) {
                Ok(reply) => match serde_json::to_value(reply) {
                    Ok(value) => Outcome::Completed(value),
                    Err(_serialization) => Outcome::Unavailable,
                },
                Err(error) => refused(error),
            }
        }
    }
}

fn refused(error: CapabilityError) -> Outcome {
    Outcome::Denied {
        code: error.code().to_owned(),
        hint: error.hint().to_owned(),
    }
}

fn schema(action: CapabilityAction) -> Value {
    let body = json!({ "type": "string", "minLength": 1 });
    let id = json!({ "type": "string", "pattern": "^[0-9a-f]{32}$" });
    let version = json!({ "type": "string", "pattern": "^[0-9a-f]{16}$" });
    let (description, properties) = match action {
        CapabilityAction::PlanList => (
            "List plan passages admitted by this Project grant.",
            json!({}),
        ),
        CapabilityAction::ParagraphGet => (
            "Read the authorized version of a plan paragraph.",
            json!({"page_id":id, "paragraph_id":id, "revision":version}),
        ),
        CapabilityAction::DraftCreate => (
            "Create an unpublished draft for the authorized paragraph.",
            json!({"page_id":id, "paragraph_id":id, "revision":version, "body":body, "request_key":id}),
        ),
        CapabilityAction::DiscussionPost => (
            "Post to the discussion bound to this grant.",
            json!({"body":body, "request_key":id}),
        ),
        CapabilityAction::TaskDelegate => (
            "Delegate within the already reviewed task and recipient scope.",
            json!({"request_key":id}),
        ),
        CapabilityAction::ResultReturn => (
            "Return progress or completion to this task's reviewer. When forwarding, use the approved direct child's receipt.",
            json!({"body":body, "request_key":id,
                "status":{"type":"string","enum":["progress","completed"],"default":"completed"},
                "git_oid":{"type":"string","pattern":"^([0-9a-f]{40}|[0-9a-f]{64})$"},
                "child_receipt":id}),
        ),
        CapabilityAction::ChildResultGet => (
            "Read the latest authorized report from this grant's direct child.",
            json!({}),
        ),
    };
    let required: Vec<_> = properties
        .as_object()
        .into_iter()
        .flat_map(|fields| fields.keys().map(String::as_str))
        .filter(|key| !matches!(*key, "status" | "git_oid" | "child_receipt"))
        .collect();
    json!({
        "name": action.name(),
        "description": description,
        "inputSchema": {
            "type": "object", "properties": properties, "required": required,
            "additionalProperties": false,
        },
    })
}

fn no_arguments(arguments: Value) -> Option<()> {
    (arguments.as_object().is_some_and(Map::is_empty)).then_some(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ParagraphArguments {
    page_id: String,
    paragraph_id: String,
    revision: String,
}

fn paragraph(arguments: Value) -> Option<CapabilityCall> {
    let Ok(value) = serde_json::from_value::<ParagraphArguments>(arguments) else {
        return None;
    };
    Some(CapabilityCall::ParagraphGet {
        source: source(&value.page_id, &value.paragraph_id, &value.revision)?,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftArguments {
    page_id: String,
    paragraph_id: String,
    revision: String,
    body: String,
    request_key: String,
}

fn draft(arguments: Value) -> Option<CapabilityCall> {
    let Ok(value) = serde_json::from_value::<DraftArguments>(arguments) else {
        return None;
    };
    let source = source(&value.page_id, &value.paragraph_id, &value.revision)?;
    Some(CapabilityCall::DraftCreate {
        source,
        body: value.body,
        request: request(&value.request_key)?,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BodyArguments {
    body: String,
    request_key: String,
}

fn written(
    arguments: Value,
    build: impl FnOnce(String, RequestKey) -> CapabilityCall,
) -> Option<CapabilityCall> {
    let Ok(value) = serde_json::from_value::<BodyArguments>(arguments) else {
        return None;
    };
    Some(build(value.body, request(&value.request_key)?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DelegationArguments {
    request_key: String,
}

fn delegation(arguments: Value) -> Option<CapabilityCall> {
    let Ok(value) = serde_json::from_value::<DelegationArguments>(arguments) else {
        return None;
    };
    Some(CapabilityCall::TaskDelegate {
        request: request(&value.request_key)?,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultArguments {
    body: String,
    request_key: String,
    #[serde(default)]
    status: ReportStage,
    #[serde(default, deserialize_with = "present_string")]
    git_oid: Option<String>,
    #[serde(default, deserialize_with = "present_string")]
    child_receipt: Option<String>,
}

fn present_string<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    String::deserialize(input).map(Some)
}

fn result(arguments: Value) -> Option<CapabilityCall> {
    let value: ResultArguments = serde_json::from_value(arguments).ok()?;
    if value
        .git_oid
        .as_ref()
        .is_some_and(|oid| !matches!(oid.len(), 40 | 64) || !is_lower_hex(oid))
    {
        return None;
    }
    let child_receipt = match value.child_receipt {
        Some(receipt) => Some(hex(&receipt, 32)?),
        None => None,
    };
    Some(CapabilityCall::ReportReturn {
        request: request(&value.request_key)?,
        report: ResultReport {
            body: value.body,
            stage: value.status,
            git_oid: value.git_oid,
            child_receipt,
        },
    })
}

fn source(page: &str, paragraph: &str, version: &str) -> Option<ResourceSelector> {
    let Ok(revision) = u64::try_from(hex(version, 16)?) else {
        return None;
    };
    Some(ResourceSelector {
        page: PageId(hex(page, 32)?),
        paragraph: ParagraphId(hex(paragraph, 32)?),
        revision: ParagraphVersion(revision),
    })
}

fn request(value: &str) -> Option<RequestKey> {
    hex(value, 32).map(RequestKey)
}

fn hex(raw: &str, len: usize) -> Option<u128> {
    if raw.len() != len || !is_lower_hex(raw) {
        return None;
    }
    let Ok(value) = u128::from_str_radix(raw, 16) else {
        return None;
    };
    Some(value)
}

fn is_lower_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
