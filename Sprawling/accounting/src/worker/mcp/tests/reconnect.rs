// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn listen_for_events(listener: &std::net::TcpListener, route: &str) -> std::net::TcpStream {
    use std::io::{BufRead as _, Write as _};

    let (stream, _) = listener.accept().unwrap();
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .unwrap();
    let mut request = std::io::BufReader::new(stream);
    let mut line = String::new();
    request.read_line(&mut line).unwrap();
    assert_eq!(line, "GET /events HTTP/1.1\r\n");
    loop {
        line.clear();
        assert_ne!(request.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
    }
    let mut stream = request.into_inner();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\nevent: endpoint\ndata: {route}\n\n",
    )
    .unwrap();
    stream
}

fn restarting_event_server() -> (kernel::McpServer, std::thread::JoinHandle<()>) {
    use std::io::Write as _;

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/events", listener.local_addr().unwrap());
    let serving = std::thread::spawn(move || {
        for (route, tool) in [("/before", "preview"), ("/after", "outline")] {
            let mut events = listen_for_events(&listener, route);
            for method in [
                "initialize",
                "notifications/initialized",
                "tools/list",
                "tools/call",
            ] {
                let (stream, _) = listener.accept().unwrap();
                let (mut post, headers, request) = read_http_request(stream);
                assert_eq!(
                    headers.lines().next().unwrap(),
                    format!("POST {route} HTTP/1.1")
                );
                assert_eq!(request["method"], method);
                let result = match method {
                    "initialize" => serde_json::json!({
                        "protocolVersion": agent_protocols::PROTOCOL_VERSION,
                        "serverInfo": {"name": "documents"},
                    }),
                    "tools/list" => serde_json::json!({"tools": [{"name": tool}]}),
                    "tools/call" => {
                        assert_eq!(request["params"]["name"], tool);
                        serde_json::json!({"content": [{"type": "text", "text": "fresh outline"}]})
                    }
                    _ => serde_json::Value::Null,
                };
                post.get_mut()
                    .write_all(
                        b"HTTP/1.1 202 Accepted\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                    )
                    .unwrap();
                if method == "notifications/initialized"
                    || (tool == "preview" && method == "tools/call")
                {
                    continue;
                }
                let answer =
                    serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": result});
                write!(events, "event: message\ndata: {answer}\n\n").unwrap();
            }
        }
    });
    (
        kernel::McpServer {
            label: kernel::ServerLabel::parse("documents").unwrap(),
            transport: kernel::McpTransport::Sse {
                url,
                headers: Vec::new(),
            },
        },
        serving,
    )
}

#[test]
fn an_ended_sse_connection_reopens_on_the_same_write_root() {
    use kernel::Tool as _;

    let root = tempfile::tempdir().unwrap();
    let (server, serving) = restarting_event_server();
    let residents = Residents::default();
    let (first, reached) = residents
        .tools(&server, root.path(), false, &no_secrets())
        .unwrap();
    assert!(matches!(reached, Reached::Connected(_)));
    assert_eq!(first[0].remote(), "preview");
    let call = kernel::ToolCall {
        id: "read-preview".to_owned(),
        name: first[0].meta().name.clone(),
        args: kernel::Payload::new(serde_json::Map::new()).unwrap(),
    };
    let unknown = first[0].invoke(&call).unwrap_err();
    assert_eq!(unknown.retry(), kernel::Retry::Unknown);
    let retired = first[0].invoke(&call).unwrap_err();
    assert_eq!(retired.retry(), kernel::Retry::No);
    assert!(retired.recovery().contains("open a new stream"));

    let (second, reached) = residents
        .tools(&server, root.path(), false, &no_secrets())
        .unwrap();
    assert!(matches!(reached, Reached::Connected(_)));
    assert_eq!(second[0].remote(), "outline");
    let answer = second[0]
        .invoke(&kernel::ToolCall {
            id: "read-outline".to_owned(),
            name: second[0].meta().name.clone(),
            ..call
        })
        .unwrap();
    assert_eq!(
        answer.result.as_map()["content"][0]["text"],
        "fresh outline"
    );
    serving.join().unwrap();
}
