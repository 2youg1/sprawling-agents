// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::io::Write as _;
use std::net::SocketAddrV4;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use agent_protocols::{McpLink, Outbound, Rpc};
use kasanagi::broker::{Broker, BrokerActivity, SESSION_ENV};
use kasanagi::capability::{
    AgentId, CapabilityAction, CapabilitySession, GrantScope, TaskId, issue_capability,
    list_agent_discussion, list_agent_results, revoke_capability,
};
use kasanagi::project_store::{LocalProjectTrust, ProjectStore};
use kasanagi::publication::{NoteAnchor, PublicationTime};
use kernel::{AxCode, AxError, McpTransport, Sealed, SecretRef, TimeoutMs};
use secrecy::{ExposeSecret, SecretString};
use serde_json::{Value, json};

const TIMEOUT: TimeoutMs = TimeoutMs(5_000);
type Result<T> = std::result::Result<T, Box<dyn Error>>;

mod codex;
mod coding;
mod guest;
mod roles;

fn main() -> Result<()> {
    if let Some(task) = std::env::var_os(kasanagi::worker::TASK_ENV) {
        return guest::run(&task);
    }
    let command = std::env::args_os()
        .nth(1)
        .ok_or("provide a built kusanagi binary")?;
    let path = Path::new(&command).canonicalize()?;
    require(
        std::env::var_os("XDG_STATE_HOME").is_some(),
        "set a disposable XDG_STATE_HOME before running this fixture",
    )?;
    let mode = std::env::args().nth(2);
    if mode.as_deref() == Some("--production-worker") {
        return guest::verify(&path);
    }
    if mode.as_deref() == Some("--coding") {
        return coding::verify(&path);
    }
    if mode.as_deref() == Some("--codex") {
        return codex::verify(&path);
    }
    let trust = LocalProjectTrust::open_default()?;
    let directory = tempfile::tempdir()?;
    let (mut project, anchor) = create_project(
        directory.path(),
        "Owned",
        "Ship the reviewed narrow change.",
        &trust,
    )?;
    let (_away, other) = create_project(directory.path(), "Foreign", "Foreign passage", &trust)?;
    let now = fixture_time()?;
    let parent = GrantScope {
        holder: AgentId(10),
        task: TaskId(4),
        reviewer: project.device(),
        sources: vec![anchor],
        actions: [
            CapabilityAction::PlanList,
            CapabilityAction::ParagraphGet,
            CapabilityAction::DraftCreate,
            CapabilityAction::DiscussionPost,
            CapabilityAction::TaskDelegate,
            CapabilityAction::ResultReturn,
        ]
        .into(),
        discussion: Some(anchor),
        child: Some(Box::new(GrantScope {
            holder: AgentId(11),
            task: TaskId(4),
            reviewer: project.device(),
            sources: vec![anchor],
            actions: [
                CapabilityAction::ParagraphGet,
                CapabilityAction::ResultReturn,
            ]
            .into(),
            discussion: None,
            child: None,
            expires_at: PublicationTime(now.checked_add(90).ok_or("clock")?),
        })),
        expires_at: PublicationTime(now.checked_add(120).ok_or("clock")?),
    };
    let token = issue_capability(&mut project, parent, PublicationTime(now))?;
    let revoke = token.revocation();
    let store = Arc::new(Mutex::new(project));
    let mut broker = Broker::start(CapabilitySession::open(Arc::clone(&store), token))?;
    let events = broker
        .take_activity()
        .ok_or("missing trusted activity receiver")?;
    let ordinary = kasanagi::worker::launch(&std::env::current_exe()?, &path, "{}", &broker);
    require(
        matches!(ordinary, Err(denied) if denied.kind() == std::io::ErrorKind::PermissionDenied),
        "worker launcher accepted a non-isolated Project connection",
    )?;
    let mut parent = connected(&path, directory.path(), &broker)?;
    let plans = parent.call("plan_list", &json!({}))?;
    require(
        plans.pointer("/items/0/title") == Some(&json!("Owned")),
        "discovery disclosed the wrong plan",
    )?;
    let foreign = parent.call("paragraph_get", &selector(other))?;
    require(
        foreign.get("code") == Some(&json!("E_CAPABILITY_RESOURCE")),
        "foreign resource was admitted",
    )?;
    let mut draft = selector(anchor);
    let fields = draft.as_object_mut().ok_or("invalid fixture bookmark")?;
    fields.insert("request_key".to_owned(), json!(key(3)));
    fields.insert("body".to_owned(), json!("Keep the reviewed change narrow."));
    let created = parent.call("draft_create", &draft)?;
    let retried = parent.call("draft_create", &draft)?;
    require(
        created.get("receipt").is_some()
            && created.get("receipt") == retried.get("receipt")
            && retried.get("replayed") == Some(&json!(true)),
        "retry created a different draft",
    )?;
    let discussed = parent.call(
        "discussion_post",
        &json!({"request_key":key(4), "body":"Ready to review."}),
    )?;
    let discussion_receipt = discussed
        .get("receipt")
        .and_then(Value::as_str)
        .ok_or("missing discussion receipt")?;

    let queued = parent.call("task_delegate", &json!({"request_key": key(1)}))?;
    let dispatch = queued
        .get("receipt")
        .and_then(Value::as_str)
        .ok_or("missing delegation receipt")?;
    require(
        events.recv_timeout(std::time::Duration::from_secs(2))? == BrokerActivity::Delegated,
        "committed delegation did not notify the supervisor",
    )?;
    let handoff = broker
        .take_next_child()?
        .ok_or("authorized child was not handed to the desktop")?;
    require(
        handoff.receipt == dispatch && handoff.holder == AgentId(11) && handoff.task == TaskId(4),
        "trusted handoff widened the signed destination",
    )?;
    require(
        broker.take_next_child()?.is_none(),
        "child capability was handed over twice",
    )?;
    drop(parent);
    require(
        events.recv_timeout(std::time::Duration::from_secs(2))? == BrokerActivity::Closed,
        "supervisor did not see parent connection close",
    )?;
    let child_broker = Broker::start(handoff.session)?;
    let mut child = connected(&path, directory.path(), &child_broker)?;
    let tools = child.list()?;
    let names: Vec<_> = tools
        .get("tools")
        .and_then(Value::as_array)
        .ok_or("missing tools")?
        .iter()
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .collect();
    require(
        names == ["paragraph_get", "result_return"],
        "child discovery widened its grant",
    )?;
    verify_result_schema(&tools, &mut child)?;
    let selected = child.call("paragraph_get", &selector(anchor))?;
    let text = selected
        .get("body")
        .and_then(Value::as_str)
        .ok_or("missing approved paragraph")?;
    let summary = review_in_worker(text)?;
    let returned = child.call(
        "result_return",
        &json!({"request_key": key(2), "body": summary}),
    )?;
    let receipt = returned
        .get("receipt")
        .and_then(Value::as_str)
        .ok_or("missing result receipt")?;
    {
        let mut project = store.lock().map_err(|_| "Project lock lost")?;
        let drafted = project.list_drafts(anchor)?;
        require(
            drafted.len() == 1 && drafted.first().is_some_and(|draft| !draft.published),
            "draft was duplicated or published",
        )?;
        let discussion = list_agent_discussion(&mut project, anchor)?;
        require(
            discussion.len() == 1
                && discussion.first().is_some_and(|post| {
                    post.receipt == discussion_receipt
                        && post.sources == [anchor]
                        && post.body == "Ready to review."
                }),
            "scoped discussion lost its provenance",
        )?;
        let reviewed = list_agent_results(&mut project)?;
        let [result] = &reviewed[..] else {
            return Err("expected exactly one review result".into());
        };
        require(
            result.body == summary
                && result.receipt == receipt
                && result.sources == [anchor]
                && result.holder == AgentId(11)
                && result.task == TaskId(4),
            "trusted review lost result binding",
        )?;
        revoke_capability(&mut project, revoke)?;
    }
    require(
        child.list()?.get("tools") == Some(&json!([])),
        "parent revocation left child authority",
    )?;
    println!("Sprawling MCP routed one scoped task and Kasanagi verified its review return");
    Ok(())
}

fn create_project(
    directory: &Path,
    title: &str,
    body: &str,
    trust: &LocalProjectTrust,
) -> Result<(ProjectStore, NoteAnchor)> {
    let private = SecretString::from(format!("ephemeral fixture for {title}"));
    let mut store =
        ProjectStore::create_with_trust(&directory.join(format!("{title}.db")), &private, trust)?;
    let plan = store.create_plan(title)?;
    let page = store.create_page(plan.id, "Reviewed page", [store.device()].into())?;
    let anchor = store.add_paragraph(page.id, body)?.anchor;
    Ok((store, anchor))
}

struct Sprawling {
    rpc: Rpc,
    wire: McpLink,
}

fn connected(program: &Path, directory: &Path, broker: &Broker) -> Result<Sprawling> {
    let ticket = SecretString::from(broker.invitation().as_str().to_owned());
    connect_using(program, directory, ticket)
}

fn connect_using(program: &Path, directory: &Path, ticket: SecretString) -> Result<Sprawling> {
    let transport = McpTransport::Stdio {
        command: program
            .to_str()
            .ok_or("binary path must be Unicode")?
            .to_owned(),
        args: Vec::new(),
        env: vec![(SESSION_ENV.to_owned(), "secret:mcp/review".to_owned())],
    };
    let resolve: gateway::SecretResolver = Box::new(move |name: &SecretRef| {
        if name.name() == "review" {
            return Ok(Sealed::new(Box::new(ticket.expose_secret().to_owned())));
        }
        Err(AxError::failure(
            AxCode::CredentialMissing,
            "open the scoped fixture",
            "an unknown credential",
        )
        .with_recovery("Use the invitation issued for this local review."))
    });
    let mut wire =
        McpLink::open(&transport, directory, &resolve).map_err(|error| error.to_string())?;
    let mut rpc = Rpc::new();
    let opened = agent_protocols::handshake(&mut wire, &mut rpc, TIMEOUT)
        .map_err(|error| error.to_string())?;
    require(
        opened.server == "kusanagi" && opened.protocol_version == agent_protocols::PROTOCOL_VERSION,
        "unexpected MCP server",
    )?;
    Ok(Sprawling { rpc, wire })
}

impl Sprawling {
    fn list(&mut self) -> Result<Value> {
        let message = self.rpc.list_tools();
        self.exchange(&message)
    }

    fn call(&mut self, name: &str, arguments: &Value) -> Result<Value> {
        let message = self
            .rpc
            .call_tool(name, arguments)
            .map_err(|error| error.to_string())?;
        let mut response = self.exchange(&message)?;
        let content = response
            .as_object_mut()
            .and_then(|result| result.remove("structuredContent"));
        content.ok_or_else(|| "tool did not return structured content".into())
    }

    fn exchange(&mut self, message: &str) -> Result<Value> {
        let reply = self
            .wire
            .call(message, TIMEOUT)
            .map_err(|error| error.to_string())?;
        Ok(Rpc::read(&reply).map_err(|error| error.to_string())?)
    }
}

fn selector(source: NoteAnchor) -> Value {
    json!({
        "page_id": format!("{:032x}", source.page.0),
        "paragraph_id": format!("{:032x}", source.paragraph.0),
        "revision": format!("{:016x}", source.paragraph_version.0),
    })
}

fn verify_result_schema(tools: &Value, child: &mut Sprawling) -> Result<()> {
    let schema = &tools["tools"][1]["inputSchema"];
    let fields = &schema["properties"];
    require(
        schema["required"] == json!(["body", "request_key"])
            && fields["status"]["enum"] == json!(["progress", "completed"])
            && fields["status"]["default"] == "completed"
            && fields["git_oid"]["type"] == "string"
            && fields["child_receipt"]["type"] == "string"
            && schema["additionalProperties"] == false,
        "result tool schema did not describe the supported report contract",
    )?;
    let mut invalid =
        json!({"body": "Synthetic progress", "request_key": key(2), "status": "queued"});
    require(
        child.call("result_return", &invalid).is_err(),
        "unsupported result status was accepted",
    )?;
    invalid["status"] = json!("completed");
    invalid["git_oid"] = json!("A".repeat(40));
    require(
        child.call("result_return", &invalid).is_err(),
        "noncanonical Git object ID was accepted",
    )?;
    invalid["git_oid"] = Value::Null;
    require(
        child.call("result_return", &invalid).is_err(),
        "null Git object ID was accepted as a string",
    )
}

fn key(id: u128) -> String {
    format!("{id:032x}")
}

#[expect(
    clippy::disallowed_methods,
    reason = "the fixture launches only the pre-mounted Mei inside the isolated namespace"
)]
fn review_in_worker(text: &str) -> Result<String> {
    let Some(address) = std::env::var_os("KASANAGI_PROBE_MEI_ROUTE") else {
        return Ok(text
            .split_whitespace()
            .take(4)
            .collect::<Vec<_>>()
            .join(" "));
    };
    let address: SocketAddrV4 = address
        .to_str()
        .ok_or("invalid fixture destination")?
        .parse()?;
    require(
        address.ip().is_loopback(),
        "the fixture destination must be inside the local namespace",
    )?;
    let mut worker = Command::new("/tools/mei")
        .env_clear()
        .env("PATH", "/tools:/usr/bin")
        .env("MEI_DOCTOR_DIR", "/tmp/mei-doctor")
        .env("ANTHROPIC_BASE_URL", format!("http://{address}"))
        .env("HARNESS_MODEL", "fixture/review")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    worker
        .stdin
        .take()
        .ok_or("worker stdin unavailable")?
        .write_all(format!("Review only this paragraph:\n{text}").as_bytes())?;
    let output = worker.wait_with_output()?;
    require(
        output.status.success(),
        "isolated Mei could not complete the fixture task",
    )?;
    let summary = String::from_utf8(output.stdout)?;
    require(
        summary == "Ship only the reviewed change.",
        "unexpected output from isolated Mei",
    )?;
    Ok(summary)
}

#[expect(
    clippy::disallowed_methods,
    reason = "probe assembly samples current time for a short-lived Project fixture"
)]
fn fixture_time() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn require(condition: bool, error: &'static str) -> Result<()> {
    if condition { Ok(()) } else { Err(error.into()) }
}
