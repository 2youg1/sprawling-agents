// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStdout};

use super::*;

pub(super) fn available() -> bool {
    Path::new("/tools/codex").is_file()
}

pub(super) fn verify(kusanagi: &Path) -> Result<()> {
    run(kusanagi, "", &Value::Null)?;

    let directory = tempfile::tempdir()?;
    let (mut project, anchor, unrelated) = guest::private_passages(directory.path())?;
    let now = fixture_time()?;
    let scope = guest::draft_scope(&project, anchor, now)?;
    let token = issue_capability(&mut project, scope, PublicationTime(now))?;
    let store = Arc::new(Mutex::new(project));
    let broker = Broker::start(CapabilitySession::open(Arc::clone(&store), token))?;
    let invite = broker.invitation();
    run(
        kusanagi,
        invite.as_str(),
        &json!({
            "approved": selector(anchor),
            "unapproved": selector(unrelated),
            "passage": guest::PROMPT,
            "draft": guest::REVIEW,
            "store_directory": directory.path(),
        }),
    )?;
    broker.shutdown()?;

    let project = store.lock().map_err(|_| "Project lock lost")?;
    let drafts = project.list_drafts(anchor)?;
    require(
        drafts.len() == 1
            && !drafts[0].published
            && drafts[0].body == guest::REVIEW
            && project.list_drafts(unrelated)?.is_empty(),
        "The Project did not retain exactly one unpublished scoped Codex draft",
    )?;
    println!("Encrypted Project recorded exactly one unpublished Agent draft");
    Ok(())
}

pub(super) struct Client {
    process: Child,
    replies: BufReader<ChildStdout>,
}

impl Client {
    pub(super) fn open(kusanagi: &Path, broker: &Broker) -> Result<Self> {
        let mut process = launch(kusanagi, "bridge", Stdio::piped())?;
        let replies = BufReader::new(process.stdout.take().ok_or("Missing Codex reply pipe")?);
        let mut client = Self { process, replies };
        let invitation = broker.invitation();
        prepare(&mut client.process, invitation.as_str(), &Value::Null)?;
        require(
            client.reply()? == json!({"ready": true}),
            "Codex bridge failed to initialize",
        )?;
        Ok(client)
    }

    pub(super) fn list(&mut self) -> Result<Value> {
        self.request(&json!({"kind": "list"}))
    }

    pub(super) fn call(&mut self, name: &str, arguments: &Value) -> Result<Value> {
        self.request(&json!({"kind": "call", "name": name, "arguments": arguments}))
    }

    fn request(&mut self, request: &Value) -> Result<Value> {
        let input = self
            .process
            .stdin
            .as_mut()
            .ok_or("Codex request pipe closed")?;
        serde_json::to_writer(&mut *input, request)?;
        writeln!(input)?;
        self.reply()
    }

    fn reply(&mut self) -> Result<Value> {
        let mut line = String::new();
        self.replies.by_ref().take(1_048_577).read_line(&mut line)?;
        require(
            line.ends_with('\n') && line.len() <= 1_048_576,
            "Invalid Codex bridge reply",
        )?;
        Ok(serde_json::from_str(&line)?)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        drop(self.process.stdin.take());
        let _terminated = self.process.kill();
        let _reaped = self.process.wait();
    }
}

fn verify_network() -> Result<()> {
    let network = std::fs::read_to_string("/proc/net/dev")?;
    require(
        network
            .lines()
            .skip(2)
            .all(|line| line.trim_start().starts_with("lo:")),
        "Run the Codex probe in the isolated outside lane",
    )
}

#[expect(
    clippy::disallowed_methods,
    reason = "the opt-in probe starts a second mount namespace for the supplied client"
)]
fn launch(kusanagi: &Path, mode: &str, stdout: Stdio) -> Result<Child> {
    verify_network()?;
    let mut command = Command::new("/usr/bin/bwrap");
    command.env_clear().stdin(Stdio::piped()).args([
        "--unshare-user",
        "--unshare-pid",
        "--unshare-ipc",
        "--unshare-uts",
        "--disable-userns",
        "--die-with-parent",
        "--clearenv",
        "--cap-drop",
        "ALL",
        "--proc",
        "/proc",
        "--dev",
        "/dev",
        "--tmpfs",
        "/tmp",
        "--tmpfs",
        "/codex-home",
        "--dir",
        "/work",
        "--dir",
        "/tools",
        "--chdir",
        "/work",
        "--setenv",
        "HOME",
        "/codex-home",
        "--setenv",
        "PATH",
        "/usr/bin",
        "--setenv",
        "TERM",
        "dumb",
    ]);
    for directory in ["/usr/bin", "/usr/lib", "/usr/lib64", "/lib", "/lib64"] {
        if Path::new(directory).is_dir() {
            command.args(["--ro-bind", directory, directory]);
        }
    }
    Ok(command
        .stdout(stdout)
        .args(["--ro-bind", "/tools/codex", "/tools/codex"])
        .args(["--ro-bind", "/tools/codex.py", "/tools/codex.py"])
        .arg("--ro-bind")
        .arg(kusanagi)
        .args([
            "/tools/kusanagi",
            "/usr/bin/python3",
            "/tools/codex.py",
            mode,
        ])
        .spawn()?)
}

fn prepare(process: &mut Child, invitation: &str, fixture: &Value) -> Result<()> {
    let input = process
        .stdin
        .as_mut()
        .ok_or("Missing the private probe pipe")?;
    writeln!(input, "{invitation}")?;
    serde_json::to_writer(&mut *input, fixture)?;
    writeln!(input)?;
    Ok(())
}

fn run(kusanagi: &Path, invitation: &str, fixture: &Value) -> Result<()> {
    let mut child = launch(kusanagi, "verify", Stdio::inherit())?;
    let write_fixture = prepare(&mut child, invitation, fixture);
    let status = child.wait()?;
    write_fixture?;
    require(
        status.success(),
        "The confined Codex app-server probe failed",
    )
}
