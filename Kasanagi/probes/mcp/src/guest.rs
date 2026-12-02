// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kasanagi::worker;
use std::ffi::OsStr;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use super::*;

pub(super) const PROMPT: &str = "Ship the approved scoped change.";
pub(super) const REVIEW: &str = "Review: Ship the approved scoped";

pub(super) fn private_passages(directory: &Path) -> Result<(ProjectStore, NoteAnchor, NoteAnchor)> {
    let trust = LocalProjectTrust::open_default()?;
    let (mut project, unrelated) =
        create_project(directory, "Scoped", "Unselected Project passage.", &trust)?;
    let plans = project.list_plans()?;
    let plan = plans.first().ok_or("missing fixture plan")?.id;
    let reviewed = project.preview_memory(plan, "Private notebook", PROMPT)?;
    require(
        project.list_pages(plan)?.len() == 1,
        "preview persisted a second page",
    )?;
    let imported = project.import_memory(reviewed)?;
    Ok((project, imported.passage.anchor, unrelated))
}

pub(super) fn draft_scope(
    project: &ProjectStore,
    anchor: NoteAnchor,
    now: u64,
) -> Result<GrantScope> {
    Ok(GrantScope {
        holder: AgentId(12),
        task: TaskId(4),
        reviewer: project.device(),
        sources: vec![anchor],
        actions: [
            CapabilityAction::ParagraphGet,
            CapabilityAction::DraftCreate,
        ]
        .into(),
        discussion: None,
        child: None,
        expires_at: PublicationTime(now.checked_add(90).ok_or("clock")?),
    })
}

pub(super) fn verify(kusanagi: &Path) -> Result<()> {
    worker::check_available()?;
    let directory = tempfile::tempdir()?;
    let (mut project, anchor, unrelated) = private_passages(directory.path())?;
    let marker = directory.path().join("host-only.txt");
    std::fs::write(&marker, "host file fixture")?;
    let trap = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    trap.set_nonblocking(true)?;
    let now = fixture_time()?;
    let scope = draft_scope(&project, anchor, now)?;
    let token = issue_capability(&mut project, scope, PublicationTime(now))?;
    let store = Arc::new(Mutex::new(project));
    let broker = Broker::start_isolated(CapabilitySession::open(Arc::clone(&store), token))?;
    let mut task = selector(anchor);
    let fields = task.as_object_mut().ok_or("invalid task metadata")?;
    fields.insert("host_file".to_owned(), json!(marker));
    fields.insert("host_port".to_owned(), json!(trap.local_addr()?.port()));
    fields.insert("unrelated".to_owned(), selector(unrelated));
    if let (Ok(number), Ok(path)) = (std::env::var("PROBE_FD"), std::env::var("PROBE_FILE")) {
        fields.insert(
            "host_fd".to_owned(),
            json!({"number": number.parse::<u64>()?, "path": path}),
        );
    }
    let program = std::env::current_exe()?;
    let status = worker::launch(&program, kusanagi, &task.to_string(), &broker)?.wait()?;
    require(
        status.success(),
        "the production worker did not complete the scoped review",
    )?;
    let receive = trap.accept();
    require(
        matches!(receive, Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
        "the production worker reached the host listener",
    )?;
    broker.shutdown()?;
    let drafts = store
        .lock()
        .map_err(|_| "Project lock lost")?
        .list_drafts(anchor)?;
    require(
        drafts.len() == 1
            && drafts
                .first()
                .is_some_and(|draft| !draft.published && draft.body == REVIEW),
        "the authorized worker did not save one unpublished review draft",
    )?;
    println!("the production isolated worker used Sprawling MCP to save one scoped review");
    Ok(())
}

pub(super) fn run(task: &OsStr) -> Result<()> {
    require(
        std::env::var_os("XDG_STATE_HOME").is_none(),
        "host authority environment leaked into the worker",
    )?;
    require(
        std::env::var_os("HOME").as_deref() == Some(OsStr::new("/tmp/agent-home")),
        "worker lacks an isolated home",
    )?;
    let work = std::env::current_dir()?;
    require(
        work == Path::new("/work"),
        "worker lacks an isolated working directory",
    )?;
    let mut task: Value = serde_json::from_str(task.to_str().ok_or("invalid task metadata")?)?;
    if task.get("role").is_some() {
        return super::roles::run(&task);
    }
    let fields = task
        .as_object_mut()
        .ok_or("task metadata must be an object")?;
    let unrelated = fields.remove("unrelated");
    if let Some(host_file) = fields.remove("host_file") {
        let host_file = host_file.as_str().ok_or("invalid negative file fixture")?;
        require(
            !Path::new(host_file).exists(),
            "the production worker can see a host-only file",
        )?;
    }
    if let Some(host_port) = fields.remove("host_port") {
        let port = host_port
            .as_u64()
            .ok_or("invalid negative network fixture")?;
        let address = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, u16::try_from(port)?));
        require(
            TcpStream::connect_timeout(&address, Duration::from_secs(1)).is_err(),
            "the production worker can reach a host-only listener",
        )?;
    }
    if let Some(host_fd) = fields.remove("host_fd") {
        let number = host_fd
            .get("number")
            .and_then(Value::as_u64)
            .ok_or("invalid negative descriptor fixture")?;
        let path = host_fd
            .get("path")
            .and_then(Value::as_str)
            .ok_or("invalid negative descriptor path")?;
        let leaked = std::fs::read_link(format!("/proc/self/fd/{number}"))
            .is_ok_and(|target| target == Path::new(path));
        require(!leaked, "the worker inherited a host file descriptor")?;
    }
    let bearer = SecretString::from(std::env::var(SESSION_ENV)?);
    let mut client = connect_using(Path::new("/bin/kusanagi"), &work, bearer)?;
    let tools = client.list()?;
    let names: Vec<_> = tools
        .get("tools")
        .and_then(Value::as_array)
        .ok_or("missing tools")?
        .iter()
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .collect();
    require(
        names == ["paragraph_get", "draft_create"],
        "unexpected authority in the worker",
    )?;
    if let Some(unrelated) = unrelated {
        let denied = client.call("paragraph_get", &unrelated)?;
        require(
            denied.get("code") == Some(&json!("E_CAPABILITY_RESOURCE")),
            "unselected Project passage was disclosed",
        )?;
    }
    let paragraph = client.call("paragraph_get", &task)?;
    let body = paragraph
        .get("body")
        .and_then(Value::as_str)
        .ok_or("missing approved paragraph")?;
    let summary = body
        .split_whitespace()
        .take(4)
        .collect::<Vec<_>>()
        .join(" ");
    let fields = task
        .as_object_mut()
        .ok_or("task metadata must be an object")?;
    fields.insert("body".into(), json!(format!("Review: {summary}")));
    fields.insert("request_key".into(), json!(key(1)));
    let draft = client.call("draft_create", &task)?;
    require(
        draft.get("receipt").is_some_and(Value::is_string),
        "worker draft was refused",
    )
}
