// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

mod credentials;
mod framing;
mod reconnect;
mod trace;

use framing::read_http_request;

use crate::worker::fixture::*;
use crate::worker::*;

fn write_server_table(city_root: &Path, addr: &str, command: &str, args: &[String]) {
    let addr = Address::parse(addr).unwrap();
    let path = city::config_path(city_root, &addr, city::Layer::Building).unwrap();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(
        &path,
        format!(
            "[[mcp]]\nlabel = \"apps\"\ncommand = {}\nargs = {}\n",
            serde_json::to_string(command).unwrap(),
            serde_json::to_string(args).unwrap(),
        ),
    )
    .unwrap();
}

const SERVER_ANSWER: &str = "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"serverInfo\":{\"name\":\"apps\",\"version\":\"1\"},\"tools\":[{\"name\":\"ping\",\"description\":\"answer with pong\",\"inputSchema\":{\"type\":\"object\"}}],\"content\":[{\"type\":\"text\",\"text\":\"pong\"}]}}";

#[test]
fn a_confidential_building_starts_no_server_and_a_dead_one_is_simply_absent() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let (command, args) = agent_protocols::echoing(SERVER_ANSWER);
    write_server_table(dir.path(), "lab", &command, &args);
    let worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let config = city::load_config(dir.path(), &Address::parse("lab/room1").unwrap()).unwrap();

    let offered = admitted(&worker, &config, dir.path(), false);
    assert_eq!(offered.len(), 1);
    assert_eq!(kernel::Tool::meta(&offered[0]).name.as_str(), "apps_ping");
    assert_eq!(offered[0].remote(), "ping");

    assert!(
        admitted(&worker, &config, dir.path(), true).is_empty(),
        "a confidential building holds no outbound tool, and starts nothing to hold one"
    );

    write_server_table(dir.path(), "lab", "sprawling-no-such-server", &[]);
    let config = city::load_config(dir.path(), &Address::parse("lab/room1").unwrap()).unwrap();
    assert!(
        admitted(&worker, &config, dir.path(), false).is_empty(),
        "a service that is down today does not stop the building from working today"
    );
}

fn admitted(
    worker: &RunWorker,
    config: &kernel::FrozenConfig,
    root: &Path,
    confidential: bool,
) -> Vec<agent_protocols::McpTool> {
    worker
        .laying("")
        .unwrap()
        .mcp_tools(crate::worker::workbench::ConnectorJob {
            servers: &config.mcp,
            references: &config.mcp_references,
            building: &Address::parse("lab").unwrap(),
            session: &Address::parse("lab").unwrap(),
            write_root: root,
            confidential,
        })
}

fn no_secrets() -> gateway::SecretResolver {
    Box::new(|_| {
        Err(AxError::failure(
            kernel::AxCode::ConfigInvalid,
            "resolve a secret",
            "this server declares none",
        )
        .with_recovery("give the test server no secret"))
    })
}

#[test]
fn a_dispatch_whose_server_still_shakes_hands_leaves_the_desk_free() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let (starts, gate) = (dir.path().join("starts.txt"), dir.path().join("open"));
    let (command, args) = agent_protocols::gated(SERVER_ANSWER, &starts, &gate);
    write_server_table(dir.path(), "lab", &command, &args);
    let (base_url, _provider) = fake_openai(&["m-local"], vec![completion("done", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    let (answered, heard) = std::sync::mpsc::channel::<()>();
    let opener = {
        let gate = gate.clone();
        std::thread::spawn(move || {
            if heard
                .recv_timeout(std::time::Duration::from_secs(10))
                .is_err()
            {
                std::fs::write(&gate, "").unwrap();
            }
        })
    };

    worker.serve_one(crate::worker::Posted {
        command: wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "ask the outside service".to_owned(),
            goal: "one answer is enough".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        },
        reply: wire::Reply::nowhere(),
    });
    let answered_before_the_handshake = !gate.exists();
    std::fs::write(&gate, "").unwrap();
    drop(answered);
    opener.join().unwrap();
    worker.land_the_rest().unwrap();

    assert!(
        answered_before_the_handshake,
        "the desk answered the dispatch while its server still shook hands"
    );
}
