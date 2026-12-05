// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn what_never_completed_is_asked_again_and_what_was_refused_is_not() {
    let cut = std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "the body stopped");
    for exchange in [
        ProviderFailure::Cut(&cut),
        ProviderFailure::Silence { quiet_ms: 5 },
    ] {
        assert_eq!(
            provider_err("read provider response", &exchange).retry(),
            Retry::Unknown
        );
    }
    let refused = provider_err(
        "call provider",
        &ProviderFailure::Refused {
            url: "http://house/v1",
            status: reqwest::StatusCode::BAD_REQUEST,
            headers: &reqwest::header::HeaderMap::new(),
        },
    );
    assert_eq!(refused.retry(), Retry::No, "it would answer the same way");
    assert!(refused.subject().contains("answered 400"));
    let shape = ProviderFailure::Unreadable("no data array".to_owned());
    assert_eq!(
        provider_err("read the model list", &shape).retry(),
        Retry::No
    );
}
#[test]
fn a_provider_that_says_busy_or_broken_is_asked_again_and_one_that_refuses_is_not() {
    let asked_again = |code: u16| {
        let status = reqwest::StatusCode::from_u16(code).unwrap();
        provider_err(
            "call provider",
            &ProviderFailure::Refused {
                url: "http://house/v1",
                status,
                headers: &reqwest::header::HeaderMap::new(),
            },
        )
        .retry()
            == Retry::Yes
    };
    let statuses = [400, 401, 403, 404, 408, 422, 429, 500, 502, 503, 504, 529];
    let retried: Vec<u16> = statuses.into_iter().filter(|&c| asked_again(c)).collect();
    assert_eq!(retried, [408, 429, 500, 502, 503, 504, 529]);
}

#[test]
fn a_refusal_advances_exactly_for_a_rejected_key_or_an_exhausted_quota() {
    let headers = reqwest::header::HeaderMap::new();
    let statuses = [400, 401, 402, 403, 404, 408, 413, 422, 429, 500, 503, 529];
    for status in statuses {
        for outgrew in [false, true] {
            for quota in [false, true] {
                let body = serde_json::json!({ "error": {
                    "message": if outgrew { "maximum context length is 8192 tokens" } else { "no" },
                    "type": if quota { "insufficient_quota" } else { "invalid_request_error" },
                    "code": serde_json::Value::Null,
                }})
                .to_string();
                let failure = ProviderFailure::refusal(
                    "http://house/v1",
                    reqwest::StatusCode::from_u16(status).unwrap(),
                    &headers,
                    &Ok(body),
                );
                let json = serde_json::to_value(provider_err("call provider", &failure)).unwrap();
                let overflow = matches!(status, 400 | 413) && outgrew;
                let exhausted = status == 429 && quota;
                let busy = matches!(status, 408 | 429) || status >= 500;
                let kind = if overflow {
                    "overflow"
                } else if exhausted {
                    "quota"
                } else {
                    "refused"
                };
                let retry = if busy && !overflow && !exhausted {
                    "yes"
                } else {
                    "no"
                };
                let account = (status == 401 || exhausted).then(|| serde_json::json!("advance"));
                assert_eq!(
                    (&json["provider"], &json["retry"], json.get("account")),
                    (
                        &serde_json::json!({ "kind": kind, "status": status }),
                        &serde_json::json!(retry),
                        account.as_ref()
                    ),
                    "status {status}, outgrew {outgrew}, quota {quota}"
                );
            }
        }
    }
}

#[test]
fn a_reported_error_advances_exactly_for_an_exhausted_quota() {
    let said = |kind: &str| {
        let json = serde_json::to_value(provider_err(
            "read provider stream",
            &ProviderFailure::Reported { kind },
        ))
        .unwrap();
        (json["retry"].clone(), json.get("account").cloned())
    };
    assert_eq!(
        [
            said("insufficient_quota"),
            said("rate_limit_exceeded"),
            said("invalid_prompt")
        ],
        [
            (serde_json::json!("no"), Some(serde_json::json!("advance"))),
            (serde_json::json!("yes"), None),
            (serde_json::json!("no"), None),
        ]
    );
}

#[test]
fn a_request_that_outgrew_the_window_is_told_how_to_fit_again() {
    use super::super::config::Endpoint;
    use super::super::fakes::{config, fake_provider, request};
    use super::super::redemption::redemption;
    use kernel::AxCode;
    let said = serde_json::json!({
        "type": "error",
        "error": { "type": "invalid_request_error",
                   "message": "prompt is too long: 210000 tokens > 200000 maximum" },
    })
    .to_string();
    let (url, handle) = fake_provider(vec![(400, said)], false);
    let mut endpoint = Endpoint::new(config(&url), redemption()).unwrap();
    let err = endpoint.call(&request()).unwrap_err();
    assert_eq!(
        (
            err.code(),
            err.retry(),
            err.recovery().contains("/new --carry")
        ),
        (&AxCode::Provider, Retry::No, true),
        "{}",
        err.recovery()
    );
    assert!(
        !err.subject().contains("210000"),
        "the body is never quoted back"
    );
    drop(handle.join());
}
