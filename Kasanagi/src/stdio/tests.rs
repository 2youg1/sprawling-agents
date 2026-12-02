// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![expect(clippy::expect_used, reason = "report which stdio check failed")]

use super::serve;
use serde_json::{Value, json};
use std::io::{self, BufReader, Read};

const LIMIT: usize = 65_536;

fn exchange(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    serve(BufReader::new(input), &mut output).expect("serve MCP messages");
    output
}

fn replies(output: &[u8]) -> Vec<Value> {
    std::str::from_utf8(output)
        .expect("stdout is UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("stdout carries only JSON-RPC replies"))
        .collect()
}

fn id_and_error(reply: &Value) -> (Value, Value) {
    (
        reply.get("id").expect("reply carries an ID").clone(),
        reply.pointer("/error/code").cloned().unwrap_or(Value::Null),
    )
}

fn errors(output: &[u8]) -> Vec<(Value, Value)> {
    replies(output)
        .iter()
        .map(|reply| {
            assert_eq!(reply.get("jsonrpc").and_then(Value::as_str), Some("2.0"));
            assert!(reply.get("result").is_none());
            assert!(
                reply
                    .pointer("/error/data/recovery")
                    .is_some_and(Value::is_string)
            );
            id_and_error(reply)
        })
        .collect()
}

#[test]
fn a_migrating_agent_can_probe_but_cannot_claim_authority() {
    let output = exchange(
        br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{"grant":"untrusted-capability"},"clientInfo":{"name":"migrating-agent","version":"1","principal":"local-operator"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":"list\ntools","method":"tools/list","params":{"grant":"untrusted-capability"}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"publish","arguments":{"project":"untrusted-project","grant":"untrusted-capability"}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"untrusted-name"}}
{"jsonrpc":"2.0","id":5,"method":"ping"}
"#,
    );
    let refusal = |id| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32602,
                "message": "Tool unavailable on this connection",
                "data": {
                    "code": "E_GATE_DENIED",
                    "recovery": "Call tools/list and invoke only advertised tools. This connection has no verified Project grant."
                }
            }
        })
    };
    assert_eq!(
        replies(&output),
        vec![
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {"name": "kusanagi", "version": env!("CARGO_PKG_VERSION")}
                }
            }),
            json!({"jsonrpc":"2.0", "id":"list\ntools", "result":{"tools":[]}}),
            refusal(3),
            refusal(4),
            json!({"jsonrpc":"2.0", "id":5, "result":{}}),
        ]
    );
}

#[test]
fn only_the_client_handshake_notification_completes_initialization() {
    let output = exchange(
        br#"{"jsonrpc":"2.0","method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":"fresh","method":"tools/list"}
{"jsonrpc":"2.0","id":"bad-init","method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{}}}
{"jsonrpc":"2.0","id":"init","method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}
{"jsonrpc":"2.0","id":"wrong-kind","method":"notifications/initialized"}
{"jsonrpc":"2.0","method":"notifications/initialized","params":[]}
{"jsonrpc":"2.0","id":"early-call","method":"tools/call","params":{"name":"publish"}}
{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}
{"jsonrpc":"2.0","id":"repeat-init","method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}
{"jsonrpc":"2.0","id":"bad-call","method":"tools/call","params":{"name":"publish","arguments":[]}}
{"jsonrpc":"2.0","id":"ready","method":"tools/list"}
"#,
    );
    let responses = replies(&output);
    assert_eq!(
        responses.iter().map(id_and_error).collect::<Vec<_>>(),
        vec![
            (json!("fresh"), json!(-32002)),
            (json!("bad-init"), json!(-32602)),
            (json!("init"), Value::Null),
            (json!("wrong-kind"), json!(-32601)),
            (json!("early-call"), json!(-32002)),
            (json!("repeat-init"), json!(-32600)),
            (json!("bad-call"), json!(-32602)),
            (json!("ready"), Value::Null),
        ],
    );
    assert_eq!(
        responses
            .get(2)
            .and_then(|reply| reply.pointer("/result/protocolVersion"))
            .and_then(Value::as_str),
        Some("2025-06-18")
    );
    assert_eq!(
        responses.last().and_then(|reply| reply.get("result")),
        Some(&json!({"tools":[]}))
    );
}

#[test]
fn invalid_frames_and_requests_keep_the_pipe_usable() {
    let output = exchange(
        b"{\"jsonrpc\":\"2.0\"\n\xff\n[]\n\
          {\"jsonrpc\":\"1.0\",\"id\":0,\"method\":\"ping\"}\n\
          {\"jsonrpc\":\"2.0\",\"id\":null,\"method\":\"ping\"}\n\
          {\"jsonrpc\":\"2.0\",\"id\":1.25,\"method\":\"ping\"}\n\
          {\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"unknown\"}\n\
          {\"jsonrpc\":\"2.0\",\"method\":\"unknown\"}\n\
          {\"jsonrpc\":\"2.0\",\"id\":99,\"result\":{}}\n\
          {\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}\n\
          {\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"ping\",\"params\":[]}\n",
    );
    assert_eq!(
        errors(&output),
        vec![
            (Value::Null, json!(-32700)),
            (Value::Null, json!(-32700)),
            (Value::Null, json!(-32600)),
            (Value::Null, json!(-32600)),
            (Value::Null, json!(-32600)),
            (Value::Null, json!(-32600)),
            (json!(7), json!(-32601)),
            (json!(8), json!(-32602)),
        ],
    );
}

#[test]
fn eof_discards_fragments_and_numeric_ids_survive_a_full_frame() {
    const ID: &str = "123456789012345678901234567890";
    let ping = format!(r#"{{"jsonrpc":"2.0","id":{ID},"method":"ping"}}"#);
    assert!(exchange(b"").is_empty());
    assert!(exchange(ping.as_bytes()).is_empty());

    let mut full = ping.into_bytes();
    full.resize(LIMIT, b'\r');
    full.push(b'\n');
    let output = exchange(&full);
    assert_eq!(
        String::from_utf8(output).expect("UTF-8 reply"),
        format!("{{\"jsonrpc\":\"2.0\",\"id\":{ID},\"result\":{{}}}}\n")
    );
}

struct OpenInput<'a>(&'a [u8]);

impl Read for OpenInput<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.0.is_empty() {
            return Err(io::Error::other(
                "the server waited for more input beyond the limit",
            ));
        }
        self.0.read(buffer)
    }
}

#[test]
fn a_frame_one_byte_over_the_limit_is_rejected_before_eof() {
    let frame = vec![b' '; LIMIT.saturating_add(1)];
    let mut output = Vec::new();
    serve(BufReader::new(OpenInput(&frame)), &mut output).expect("serve rejects without EOF");
    assert_eq!(errors(&output), vec![(Value::Null, json!(-32003))]);
}

mod authorized {
    mod oversized;

    use super::*;
    use crate::broker::{Broker, Client, publication_time};
    use crate::capability::{
        AgentId, CapabilityAction, CapabilitySession, GrantScope, TaskId, issue_capability,
        list_agent_discussion, revoke_capability,
    };
    use crate::identity::ProjectDeviceKey;
    use crate::project_store::{LocalProjectTrust, ProjectStore};
    use crate::publication::{NoteAnchor, PublicationTime};
    use crate::stdio::{Phase, Session};
    use secrecy::SecretString;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    fn project(
        path: &Path,
        name: &str,
        body: &str,
        trust: &LocalProjectTrust,
    ) -> (ProjectStore, NoteAnchor) {
        let passphrase = SecretString::from(format!("stdio fixture for {name}"));
        let mut store = ProjectStore::create_with_trust(path, &passphrase, trust)
            .expect("create encrypted Project");
        let plan = store.create_plan(name).expect("create plan");
        let source = "Personal notes";
        let reviewed = store
            .preview_memory(plan.id, source, body)
            .expect("review exact private passage");
        assert!(
            store
                .list_pages(plan.id)
                .expect("preview does not write")
                .is_empty()
        );
        let memory = store
            .import_memory(reviewed)
            .expect("confirm private passage import");
        assert_eq!(memory.passage.body, body);
        assert_eq!(
            store
                .page_readers(memory.page.id)
                .expect("private memory audience"),
            [store.device()].into()
        );
        let origin = store
            .memory_origin(memory.passage.anchor)
            .expect("persisted provenance")
            .expect("imported memory provenance");
        assert_eq!(origin.source_label, source);
        assert_eq!(origin.importing_device, store.device());
        (store, memory.passage.anchor)
    }

    fn rpc(session: &mut Session, request: Value) -> Option<Value> {
        let frame = serde_json::to_vec(&request).expect("encode request");
        let reply = session.answer(&frame)?;
        let mut written = Vec::new();
        reply.write(&mut written).expect("write response");
        Some(serde_json::from_slice(&written).expect("decode response"))
    }

    fn request(session: &mut Session, id: u64, method: &str, params: Value) -> Value {
        rpc(
            session,
            json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params}),
        )
        .expect("respond to request")
    }

    fn call(session: &mut Session, id: u64, name: &str, arguments: Value) -> Value {
        request(
            session,
            id,
            "tools/call",
            json!({"name":name, "arguments":arguments}),
        )
    }

    fn selector(source: NoteAnchor) -> Value {
        json!({"page_id":format!("{:032x}", source.page.0), "paragraph_id":format!("{:032x}", source.paragraph.0), "revision":format!("{:016x}", source.paragraph_version.0)})
    }

    fn structured(reply: &Value) -> &Value {
        reply
            .pointer("/result/structuredContent")
            .expect("structured tool result")
    }

    #[test]
    fn the_private_broker_serves_one_live_scoped_project_session() {
        let directory = tempfile::tempdir().expect("temporary Projects");
        let trust = LocalProjectTrust::in_test_directory(&directory.path().join("independent"))
            .expect("fixture's independent Project trust");
        let (mut store, source) = project(
            &directory.path().join("notes.db"),
            "Scoped plan",
            "Reviewed paragraph",
            &trust,
        );
        let (_foreign, foreign) = project(
            &directory.path().join("foreign.db"),
            "Other plan",
            "Foreign passage",
            &trust,
        );
        let second =
            ProjectDeviceKey::generate(store.project()).expect("second synthetic Project device");
        store
            .register_verified_member(second.public_key())
            .expect("admit the other reader");
        let plan = store.list_plans().expect("the selected plan");
        let plan = plan.first().expect("one selected plan").id;
        let shared = store
            .create_page(
                plan,
                "Shared discussion",
                [store.device(), second.public_key()].into(),
            )
            .expect("create the shared destination");
        let discussion = store
            .add_paragraph(shared.id, "Shared material")
            .expect("shared target")
            .anchor;
        let now = publication_time().expect("trusted clock");
        let scope = GrantScope {
            holder: AgentId(3),
            task: TaskId(9),
            reviewer: store.device(),
            sources: vec![source],
            actions: [
                CapabilityAction::PlanList,
                CapabilityAction::ParagraphGet,
                CapabilityAction::DraftCreate,
                CapabilityAction::DiscussionPost,
            ]
            .into(),
            discussion: Some(discussion),
            child: None,
            expires_at: PublicationTime(now.0.saturating_add(90)),
        };
        let capability = issue_capability(&mut store, scope, now).expect("issue signed grant");
        let revocation = capability.revocation();
        let trusted = Arc::new(Mutex::new(store));
        let broker = Broker::start(CapabilitySession::open(Arc::clone(&trusted), capability))
            .expect("start private broker");
        let invitation = broker.invitation();
        let mut wrong = broker.invitation();
        let digit = wrong.pop().expect("ticket carries a secret");
        wrong.push(if digit == '0' { '1' } else { '0' });
        assert!(Client::open(&wrong).is_err());
        let client = Client::open(&invitation).expect("attach to the verified broker");
        assert!(
            Client::open(&invitation).is_err(),
            "the initial handshake consumes the invitation"
        );
        let mut session = Session {
            phase: Phase::Fresh,
            broker: Some(client),
        };
        let initialized = request(
            &mut session,
            1,
            "initialize",
            json!({"protocolVersion":"2025-06-18", "capabilities":{},"clientInfo":{"name":"fixture-client", "version":"1"}}),
        );
        assert_eq!(
            initialized.pointer("/result/protocolVersion"),
            Some(&json!("2025-06-18"))
        );
        assert!(
            rpc(
                &mut session,
                json!({"jsonrpc":"2.0", "method":"notifications/initialized"})
            )
            .is_none()
        );

        let list = request(&mut session, 2, "tools/list", json!({}));
        let tools = list
            .pointer("/result/tools")
            .and_then(Value::as_array)
            .expect("an authorized tool list");
        let names: Vec<_> = tools
            .iter()
            .filter_map(|tool| tool.get("name").and_then(Value::as_str))
            .collect();
        assert_eq!(
            names,
            [
                "plan_list",
                "paragraph_get",
                "draft_create",
                "discussion_post"
            ]
        );
        let unknown = call(&mut session, 12, "unknown_tool", json!({}));
        assert_eq!(
            unknown.pointer("/error/data/code"),
            Some(&json!("E_UNKNOWN_TOOL"))
        );

        let plans = call(&mut session, 3, "plan_list", json!({}));
        assert_eq!(
            structured(&plans).pointer("/items/0/title"),
            Some(&json!("Scoped plan"))
        );
        let read = call(&mut session, 4, "paragraph_get", selector(source));
        assert_eq!(
            structured(&read).get("body"),
            Some(&json!("Reviewed paragraph"))
        );
        let against_reader_scope = call(
            &mut session,
            13,
            "discussion_post",
            json!({
                "body":"Private-source summary", "request_key":"00000000000000000000000000000003"
            }),
        );
        assert_eq!(
            structured(&against_reader_scope).get("code"),
            Some(&json!("E_CAPABILITY_DISCLOSURE"))
        );
        let denied = call(&mut session, 5, "paragraph_get", selector(foreign));
        assert_eq!(
            structured(&denied).get("code"),
            Some(&json!("E_CAPABILITY_RESOURCE"))
        );
        assert!(!denied.to_string().contains("Foreign passage"));
        let denied = call(
            &mut session,
            6,
            "result_return",
            json!({"body":"not in grant", "request_key":"00000000000000000000000000000002"}),
        );
        assert_eq!(
            structured(&denied).get("code"),
            Some(&json!("E_CAPABILITY_ACTION"))
        );

        let mut draft = selector(source);
        let fields = draft.as_object_mut().expect("selector object");
        fields.insert("body".to_owned(), json!("Agent's scoped draft"));
        fields.insert(
            "request_key".to_owned(),
            json!("00000000000000000000000000000001"),
        );
        let created = call(&mut session, 7, "draft_create", draft.clone());
        let retried = call(&mut session, 8, "draft_create", draft);
        let receipt = structured(&created).get("receipt");
        assert!(receipt.is_some_and(Value::is_string));
        assert_eq!(receipt, structured(&retried).get("receipt"));
        assert_eq!(structured(&retried).get("replayed"), Some(&json!(true)));
        {
            let mut store = trusted.lock().expect("trusted Project lock");
            let drafts = store.list_drafts(source).expect("read durable draft");
            assert_eq!(drafts.len(), 1);
            assert_eq!(
                drafts.first().map(|draft| draft.body.as_str()),
                Some("Agent's scoped draft")
            );
            assert!(
                list_agent_discussion(&mut store, discussion)
                    .expect("inspect shared destination")
                    .is_empty()
            );
            revoke_capability(&mut store, revocation).expect("revoke grant");
        }
        assert_eq!(
            request(&mut session, 9, "tools/list", json!({})).pointer("/result/tools"),
            Some(&json!([]))
        );
        let after_revocation = call(&mut session, 10, "paragraph_get", selector(source));
        assert_eq!(
            structured(&after_revocation).get("code"),
            Some(&json!("E_CAPABILITY_REVOKED"))
        );
        broker.revoke().expect("close the private route");
        assert_eq!(
            request(&mut session, 11, "tools/list", json!({})).pointer("/result/tools"),
            Some(&json!([]))
        );
        broker
            .shutdown()
            .expect("join broker and release its Project reference");
        assert_eq!(Arc::strong_count(&trusted), 1);
    }
}
