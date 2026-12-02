// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::{Arc, Mutex};

use kasanagi::broker::Broker;
use kasanagi::capability::{
    AgentId, CapabilityAction, CapabilityRevocation, CapabilitySession, CapabilityToken,
    GrantScope, TaskId, issue_capability, revoke_capability,
};
use kasanagi::project_store::ProjectStore;
use kasanagi::publication::{NoteAnchor, PublicationTime};
use kasanagi::worker;
use tempfile::TempDir;

use crate::publication_time;
use crate::workspace::{Result, Workspace};

pub(crate) const SESSION_SECONDS: u64 = 300;
const PROGRAM_BYTES: u64 = 256 * 1024 * 1024;

pub(crate) struct SessionReview {
    pub program: PathBuf,
    pub endpoint: PathBuf,
    pub source: NoteAnchor,
    pub body: String,
    programs: Arc<TempDir>,
}

impl SessionReview {
    pub fn prepare(workspace: &Workspace, executable: &str) -> Result<Self> {
        if !cfg!(target_os = "linux") {
            return Err("Local MCP clients require the verified Linux worker sandbox.".into());
        }
        let source = workspace
            .margin
            .as_ref()
            .ok_or("Select a paragraph first.")?
            .anchor;
        let program = Path::new(executable);
        if !program.is_absolute() {
            return Err("Enter the absolute path to the local MCP client executable.".into());
        }
        let program = program
            .canonicalize()
            .map_err(|_| "The chosen MCP executable could not be opened.")?;
        if !program.is_file() {
            return Err("Choose a local MCP client executable file.".into());
        }
        let body = workspace.with_store(|store| Ok(store.get_paragraph(source)?.body))?;
        let executable = std::env::current_exe()?;
        let name = if cfg!(windows) {
            "kusanagi.exe"
        } else {
            "kusanagi"
        };
        let endpoint = executable.with_file_name(name).canonicalize().map_err(
            |_| "The matching Kasanagi MCP executable is missing from this installation.",
        )?;
        if !endpoint.is_file() {
            return Err(
                "The matching Kasanagi MCP executable is missing from this installation.".into(),
            );
        }
        let programs = Arc::new(tempfile::tempdir()?);
        copy_program(&program, &programs.path().join("client"))?;
        copy_program(&endpoint, &programs.path().join("mcp-endpoint"))?;
        Ok(Self {
            program,
            endpoint,
            source,
            body,
            programs,
        })
    }

    pub fn start(&self, workspace: &Arc<Mutex<ProjectStore>>) -> Result<LocalSession> {
        worker::check_available()?;
        let now = publication_time()?;
        let expiry = now
            .0
            .checked_add(SESSION_SECONDS)
            .ok_or("Session time exceeds its range.")?;
        let mut store = workspace
            .lock()
            .map_err(|_| "Reopen the Project to resume local access.")?;
        let scope = GrantScope {
            holder: AgentId(random_id()?),
            task: TaskId(random_id()?),
            reviewer: store.device(),
            sources: vec![self.source],
            actions: BTreeSet::from([
                CapabilityAction::ParagraphGet,
                CapabilityAction::DraftCreate,
            ]),
            discussion: None,
            child: None,
            expires_at: PublicationTime(expiry),
        };
        let token = issue_capability(&mut store, scope, now)?;
        drop(store);
        let revocation = token.revocation();
        let result = launch_client(self, Arc::clone(workspace), token, revocation);
        if result.is_err() {
            let mut store = workspace
                .lock()
                .map_err(|_| "Reopen the Project to resume local access.")?;
            revoke_capability(&mut store, revocation)?;
        }
        result
    }
}

pub(crate) struct LocalSession {
    broker: Broker,
    revocation: CapabilityRevocation,
    client: Child,
    _programs: Arc<TempDir>,
}

impl LocalSession {
    pub fn stop(&mut self, workspace: &Workspace) -> Result<()> {
        self.broker.revoke()?;
        stop_client(&mut self.client)?;
        workspace.with_store(|store| Ok(revoke_capability(store, self.revocation)?))
    }

    pub fn shut_down(mut self, workspace: &Workspace) -> Result<()> {
        self.broker.revoke()?;
        stop_client(&mut self.client)?;
        self.broker.shutdown()?;
        workspace.with_store(|store| Ok(revoke_capability(store, self.revocation)?))
    }
}

fn launch_client(
    review: &SessionReview,
    workspace: Arc<Mutex<ProjectStore>>,
    token: CapabilityToken,
    revocation: CapabilityRevocation,
) -> Result<LocalSession> {
    let broker = Broker::start_isolated(CapabilitySession::open(workspace, token))?;
    let anchor = review.source;
    let selector = format!(
        r#"{{"page_id":"{:032x}","paragraph_id":"{:032x}","revision":"{:016x}"}}"#,
        anchor.page.0, anchor.paragraph.0, anchor.paragraph_version.0
    );
    let programs = Arc::clone(&review.programs);
    let client = worker::launch(
        &programs.path().join("client"),
        &programs.path().join("mcp-endpoint"),
        &selector,
        &broker,
    )?;
    Ok(LocalSession {
        broker,
        revocation,
        client,
        _programs: programs,
    })
}

pub(crate) fn copy_program(source: &Path, target: &Path) -> Result<()> {
    if !source.is_file() {
        return Err("Choose a regular native executable file.".into());
    }
    let mut input = File::open(source)?;
    let metadata = input.metadata()?;
    if !metadata.is_file() || metadata.len() > PROGRAM_BYTES {
        return Err("Choose a native executable no larger than 256 MiB.".into());
    }
    let mut header = [0_u8; 4];
    input.read_exact(&mut header)?;
    if header != *b"\x7fELF" {
        return Err("Choose a Linux native ELF executable for the local task.".into());
    }
    let mut output = File::create_new(target)?;
    output.write_all(&header)?;
    let payload_limit = PROGRAM_BYTES - header.len() as u64;
    let copied = io::copy(&mut input.take(payload_limit + 1), &mut output)?;
    if copied > payload_limit {
        return Err("Choose a native executable no larger than 256 MiB.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        output.set_permissions(std::fs::Permissions::from_mode(0o500))?;
    }
    Ok(())
}

fn stop_client(client: &mut Child) -> Result<()> {
    if client.try_wait()?.is_none() {
        client.kill()?;
        client.wait()?;
    }
    Ok(())
}

fn random_id() -> Result<u128> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| "System randomness is unavailable.")?;
    Ok(u128::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{Result, copy_program};

    #[test]
    fn changing_the_original_cannot_replace_the_reviewed_executable() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let original = fixture.path().join("chosen-client");
        let staged = fixture.path().join("reviewed-client");
        let reviewed = b"\x7fELF reviewed client";
        fs::write(&original, reviewed)?;
        copy_program(&original, &staged)?;
        fs::write(&original, b"\x7fELF different client")?;
        assert_eq!(fs::read(&staged)?, reviewed);
        Ok(())
    }
}
