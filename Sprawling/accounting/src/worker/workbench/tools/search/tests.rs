// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{BufRead as _, Read as _, Write as _};

use super::*;
use crate::worker::RunWorker;
use crate::worker::fixture::*;

mod live;
mod rounds;

#[derive(Clone, Copy)]
enum Reply {
    Answer,

    Status(u16),
}

#[derive(Debug, Clone)]
struct Sent {
    key: Option<String>,
    request: serde_json::Value,
}

impl Sent {
    fn method(&self) -> &str {
        self.request["method"].as_str().unwrap_or("")
    }
}

type Decide = fn(&Sent) -> Reply;

fn hosted(
    remote: &'static str,
    schema: serde_json::Value,
    decide: Decide,
) -> (String, Arc<Mutex<Vec<Sent>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/mcp", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut reader = std::io::BufReader::new(stream.unwrap());
            let (mut key, mut length) = (None, 0);
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse::<usize>().unwrap();
                }
                if lower.starts_with("x-api-key:") {
                    key = line
                        .split_once(':')
                        .map(|(_, value)| value.trim().to_owned());
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let sent = Sent {
                key,
                request: serde_json::from_slice(&body).unwrap(),
            };
            let reply = decide(&sent);
            kept.lock().unwrap().push(sent.clone());
            let result = match sent.method() {
                "initialize" => serde_json::json!({
                    "protocolVersion": agent_protocols::PROTOCOL_VERSION,
                    "serverInfo": {"name": "supplier"}
                }),
                "tools/list" => serde_json::json!({
                    "tools": [{"name": remote, "inputSchema": schema}]
                }),
                _ => serde_json::json!({"content": [{"type": "text", "text": "one result"}]}),
            };
            let (status, answer) = match reply {
                Reply::Status(status) => (status, Vec::new()),
                Reply::Answer if sent.request.get("id").is_none() => (202, Vec::new()),
                Reply::Answer => (
                    200,
                    serde_json::to_vec(&serde_json::json!({
                        "jsonrpc": "2.0", "id": sent.request["id"], "result": result
                    }))
                    .unwrap(),
                ),
            };
            let head = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                answer.len()
            );
            let stream = reader.get_mut();
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(&answer).unwrap();
        }
    });
    (url, seen)
}

fn vendor_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {"q": {"type": "string"}, "count": {"type": "number"}},
        "required": ["q"]
    })
}

fn account(id: &str) -> ProviderAccount {
    ProviderAccount {
        id: ServerLabel::parse(id).unwrap(),
        reference: Some(kernel::SecretRef::parse(&format!("secret:search/{id}")).unwrap()),
        header: Some("x-api-key".to_owned()),
    }
}

fn vendor(url: &str, accounts: &[&str]) -> SearchConfiguration {
    let id = ServerLabel::parse("vendor").unwrap();
    SearchConfiguration::Custom {
        selected: id.clone(),
        suppliers: vec![SearchSupplier {
            id,
            url: url.to_owned(),
            remote: "vendor_search".to_owned(),
            query_field: "q".to_owned(),
            objective_field: None,
            count_field: Some("count".to_owned()),
            accounts: accounts.iter().map(|id| account(id)).collect(),
        }],
    }
}

fn worker_holding(city_root: &Path, ids: &[&str]) -> RunWorker {
    init_city(city_root).unwrap();
    let mut worker =
        RunWorker::new(city_root, runtime::diagnostics::Diagnostics::off(), hands()).unwrap();
    for id in ids {
        worker
            .handle(wire::Command::PutSecret {
                realm: "search".to_owned(),
                name: (*id).to_owned(),
                value: kernel::Sealed::new(Box::new(format!("key-{id}"))),
            })
            .unwrap();
    }
    worker
}

fn offered(worker: &RunWorker, root: &Path, configuration: &SearchConfiguration) -> WebSearch {
    worker
        .laying("")
        .unwrap()
        .web_search(
            &kernel::BuildingPolicy::new(false),
            configuration,
            root,
            RunId::CITY,
        )
        .unwrap()
        .unwrap()
}

fn search(tool: &WebSearch, args: serde_json::Value) -> Result<ToolOutcome, AxError> {
    tool.invoke(&ToolCall {
        id: "search".to_owned(),
        name: tool.meta().name.clone(),
        args: kernel::Payload::of(&args).unwrap(),
    })
}

fn calls_from(seen: &Mutex<Vec<Sent>>, key: &str) -> Vec<Sent> {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|sent| sent.key.as_deref() == Some(key))
        .cloned()
        .collect()
}
