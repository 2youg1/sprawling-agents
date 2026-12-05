// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(feature = "server")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::Request;
use tower::ServiceExt;
use wire::{Answer, Command, Reply, ServeConfig};

const AT: &str = "127.0.0.1:2501";

fn config() -> ServeConfig {
    ServeConfig {
        workspace: None,
        deltas: tokio::sync::broadcast::channel(16).0,
        logs: tokio::sync::broadcast::channel(16).0,
        outputs: tokio::sync::broadcast::channel(16).0,
        outputs_so_far: Arc::new(Vec::new),
        monitor: wire::MonitorFeed {
            watch: Arc::new(|_| -> Box<dyn Send> { Box::new(()) }),
            samples: tokio::sync::broadcast::channel(1).0,
            beat: Arc::new(|_| {}),
        },
        client: Arc::new(wire::ClientAssets::Embedded(&[])),
        commands: Arc::new(|_, _| Ok(())),
        drop_sink: Arc::new(|_, _| Ok(String::new())),
        transcribe_sink: Arc::new(|_, _| Ok(String::new())),
        events: tokio::sync::broadcast::channel(16).0,
        queries: Arc::new(|_| {
            (
                kernel::Seq::FIRST,
                Ok(Answer::Unavailable {
                    query: "none".to_owned(),
                    reason: None,
                }),
            )
        }),
        secrets: Arc::new(|_: Command<kernel::Sealed<String>>, _: Reply| Ok(())),
        acp: Arc::new(|_, _| {
            Ok(wire::AcpProgress {
                run: String::new(),
                turns: 0,
                finished: true,
            })
        }),
        city: None,
        head: Arc::default(),
        epoch: None,
        door: wire::LocalDoor::new(
            Vec::new(),
            wire::DoorSenses {
                clock: Arc::new(|| Ok(kernel::TimeMs::new(0))),
                monotonic: Arc::new(|| tokio::time::Instant::now().into_std()),
                entropy: Arc::new(|bytes: &mut [u8]| {
                    bytes.fill(7);
                    Ok(())
                }),
            },
            Arc::new(|_: &[wire::PairedBrowser]| Ok(())),
        )
        .unwrap(),
    }
}

#[tokio::test]
async fn a_workspace_browser_must_hold_a_key_and_reach_the_loopback_listener() {
    let at: SocketAddr = AT.parse().unwrap();
    let key = kernel::B3Hash::digest(b"native-key");
    for (face, bearer, expected) in [
        (wire::BindFace::Loopback { key }, None, 403),
        (
            wire::BindFace::Exposed { key },
            Some("Bearer native-key"),
            403,
        ),
        (
            wire::BindFace::Loopback { key },
            Some("Bearer native-key"),
            200,
        ),
    ] {
        let mut config = config();
        config.workspace = Some(Arc::new(|_| {
            Ok(wire::WorkspaceReply::Workspaces(Vec::new()))
        }));
        let app = wire::router(&config, face, &wire::ListenerOrigins::of(at)).unwrap();
        let mut request = Request::builder()
            .method("POST")
            .uri("/workspace")
            .header("host", AT)
            .header("content-type", "application/json");
        if let Some(bearer) = bearer {
            request = request.header("authorization", bearer);
        }
        let response = app
            .oneshot(
                request
                    .body(Body::from(r#"{"kind":"workspaces"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), expected);
    }
}

#[tokio::test]
async fn an_invitation_enrolls_one_browser_on_loopback_only() {
    let at: SocketAddr = AT.parse().unwrap();
    let remote: SocketAddr = "192.0.2.48:32768".parse().unwrap();
    let key = kernel::B3Hash::digest(b"native-key");
    let face = wire::BindFace::Loopback { key };
    let config = config();
    let invitation = config.door.issue_display_code().unwrap();
    let app = wire::router(&config, face, &wire::ListenerOrigins::of(at)).unwrap();
    let post = |field: &str, value: &str| {
        Request::builder()
            .method("POST")
            .uri("/pair")
            .header("host", AT)
            .header("origin", format!("http://{AT}"))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::json!({field: value, "public_key": "01".repeat(32), "label": "browser"})
                    .to_string(),
            ))
            .unwrap()
    };
    let local = app.clone().layer(MockConnectInfo(at));
    let elsewhere = app.layer(MockConnectInfo(remote));
    assert_eq!(
        elsewhere
            .oneshot(post("open", &invitation))
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        local
            .clone()
            .oneshot(post("code", &invitation))
            .await
            .unwrap()
            .status(),
        422
    );
    assert_eq!(
        local
            .clone()
            .oneshot(post("open", "wrong"))
            .await
            .unwrap()
            .status(),
        403
    );
    let (left, right) = tokio::join!(
        local.clone().oneshot(post("open", &invitation)),
        local.oneshot(post("open", &invitation))
    );
    let mut outcomes = [
        left.unwrap().status().as_u16(),
        right.unwrap().status().as_u16(),
    ];
    outcomes.sort_unstable();
    assert_eq!(outcomes, [200, 403]);
}
