// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use kasanagi::broker::{Broker, BrokerActivity};
use kasanagi::capability::{
    AgentId, AgentOutput, CapabilityAction, CapabilitySession, GrantScope, ReportStage, TaskId,
    issue_capability, list_latest_agent_task_results, revoke_capability,
};
use kasanagi::identity::ProjectPublicKey;
use kasanagi::project_store::ProjectStore;
use kasanagi::publication::{NoteAnchor, PublicationTime};
use kasanagi::worker;
use tempfile::TempDir;

use crate::mcp_session::copy_program;
use crate::publication_time;
use crate::workspace::Result;

const INSTRUCTION_BYTES: usize = 512;
pub(super) const TASK_SECONDS: u64 = 300;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Slot {
    Coordinator,
    Secondary,
    Worker,
}

impl Slot {
    pub fn label(self) -> &'static str {
        match self {
            Self::Coordinator => "Coordinator",
            Self::Secondary => "Secondary agent",
            Self::Worker => "Worker",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Coordinator => "coordinator",
            Self::Secondary => "secondary",
            Self::Worker => "worker",
        }
    }

    fn next(self) -> Option<Self> {
        match self {
            Self::Coordinator => Some(Self::Secondary),
            Self::Secondary => Some(Self::Worker),
            Self::Worker => None,
        }
    }

    pub fn lifetime_seconds(self) -> u64 {
        match self {
            Self::Coordinator => TASK_SECONDS,
            Self::Secondary => 240,
            Self::Worker => 180,
        }
    }
}

pub(crate) struct Program {
    pub slot: Slot,
    pub original: PathBuf,
    pub holder: AgentId,
    staged: PathBuf,
}

pub(crate) struct Approval {
    pub anchor: NoteAnchor,
    pub body: String,
    pub instruction: String,
    pub git_oid: Option<String>,
    pub reviewer: ProjectPublicKey,
    pub actors: [Program; 3],
    pub task: TaskId,
    endpoint: PathBuf,
    directory: TempDir,
}

#[derive(Clone, Copy)]
pub(crate) struct Task {
    pub id: TaskId,
    actors: [(Slot, AgentId); 3],
}

impl Task {
    pub fn role(self, holder: AgentId) -> Option<Slot> {
        self.actors
            .into_iter()
            .find(|(_, actor)| *actor == holder)
            .map(|(slot, _)| slot)
    }

    pub fn latest(self, reports: Vec<AgentOutput>) -> Vec<AgentOutput> {
        let mut latest = BTreeMap::new();
        for report in reports {
            if let Some(slot) = self.role(report.holder) {
                let _previous = latest.insert(slot, report);
            }
        }
        latest.into_values().collect()
    }
}

impl Approval {
    pub fn prepare(
        store: &Mutex<ProjectStore>,
        anchor: NoteAnchor,
        paths: [&str; 3],
        instruction: &str,
    ) -> Result<Self> {
        let instruction = instruction.trim();
        if instruction.is_empty() || instruction.len() > INSTRUCTION_BYTES {
            return Err("Enter a task instruction of up to 512 UTF-8 bytes.".into());
        }
        let (body, reviewer, git_oid) = {
            let store = store
                .lock()
                .map_err(|_| "Reopen the Project to resume local access.")?;
            (
                store.get_paragraph(anchor)?.body,
                store.device(),
                store.approved_repository_commit(anchor)?,
            )
        };
        let directory = tempfile::tempdir()?;
        let [coordinator, secondary, worker] = paths;
        let root = directory.path();
        let actors = [
            prepare_program(root, Slot::Coordinator, coordinator)?,
            prepare_program(root, Slot::Secondary, secondary)?,
            prepare_program(root, Slot::Worker, worker)?,
        ];
        let executable = std::env::current_exe()?;
        let name = if cfg!(windows) {
            "kusanagi.exe"
        } else {
            "kusanagi"
        };
        let endpoint = root.join("mcp-endpoint");
        copy_program(&executable.with_file_name(name), &endpoint)?;
        Ok(Self {
            anchor,
            body,
            instruction: instruction.into(),
            git_oid,
            reviewer,
            actors,
            task: TaskId(random_id()?),
            endpoint,
            directory,
        })
    }

    pub fn task(&self) -> Task {
        Task {
            id: self.task,
            actors: self
                .actors
                .each_ref()
                .map(|actor| (actor.slot, actor.holder)),
        }
    }

    fn grant(&self, now: PublicationTime) -> Result<GrantScope> {
        let [coordinator, secondary, worker] = &self.actors;
        let leaf = self.scope(worker, now, None)?;
        let role = self.scope(secondary, now, Some(leaf))?;
        self.scope(coordinator, now, Some(role))
    }

    fn scope(
        &self,
        actor: &Program,
        now: PublicationTime,
        child: Option<GrantScope>,
    ) -> Result<GrantScope> {
        let mut actions = BTreeSet::from([
            CapabilityAction::ParagraphGet,
            CapabilityAction::ResultReturn,
        ]);
        if child.is_some() {
            actions.insert(CapabilityAction::TaskDelegate);
            actions.insert(CapabilityAction::ChildResultGet);
        }
        Ok(GrantScope {
            holder: actor.holder,
            task: self.task,
            reviewer: self.reviewer,
            sources: vec![self.anchor],
            actions,
            discussion: None,
            child: child.map(Box::new),
            expires_at: PublicationTime(
                now.0
                    .checked_add(actor.slot.lifetime_seconds())
                    .ok_or("Task deadline is out of range.")?,
            ),
        })
    }

    fn metadata(&self, actor: Slot) -> Result<String> {
        let anchor = self.anchor;
        Ok(serde_json::to_string(&serde_json::json!({
            "role": actor.key(),
            "task": format!("{:032x}", self.task.0),
            "instruction": self.instruction,
            "git_oid": self.git_oid,
            "source": {
                "page_id": format!("{:032x}", anchor.page.0),
                "paragraph_id": format!("{:032x}", anchor.paragraph.0),
                "revision": format!("{:016x}", anchor.paragraph_version.0),
            },
        }))?)
    }
}

fn prepare_program(root: &Path, slot: Slot, path: &str) -> Result<Program> {
    let path = Path::new(path);
    if !path.is_absolute() {
        return Err(format!(
            "Enter the absolute path of the {} executable.",
            slot.label()
        )
        .into());
    }
    let original = path.canonicalize()?;
    let staged = root.join(slot.key());
    copy_program(&original, &staged)?;
    Ok(Program {
        slot,
        original,
        staged,
        holder: AgentId(random_id()?),
    })
}

fn random_id() -> Result<u128> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| "System randomness is unavailable.")?;
    Ok(u128::from_be_bytes(bytes))
}

pub(super) enum Event {
    Activity(Slot, BrokerActivity),
    Stop,
}

pub(super) struct Stop {
    cancelled: Arc<AtomicBool>,
    send: mpsc::Sender<Event>,
}

impl Stop {
    pub fn request(&self) {
        self.cancelled.store(true, Ordering::Release);
        let _already_stopped = self.send.send(Event::Stop).is_err();
    }

    pub fn requested(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

pub(super) enum Finish {
    Stopped,
    Returned,
}

struct Running {
    broker: Broker,
    child: Child,
}

impl Running {
    fn close(mut self) -> Result<()> {
        let revoked = self.broker.revoke();
        let closed = terminate(&mut self.child);
        let shutdown = self.broker.shutdown();
        revoked?;
        closed?;
        shutdown?;
        Ok(())
    }
}

fn terminate(child: &mut Child) -> std::io::Result<()> {
    if child.try_wait()?.is_none() {
        child.kill()?;
        child.wait()?;
    }
    Ok(())
}

pub(super) struct Pipeline {
    send: mpsc::Sender<Event>,
    events: mpsc::Receiver<Event>,
    active: BTreeMap<Slot, Running>,
    cancelled: Arc<AtomicBool>,
}

impl Pipeline {
    pub fn new() -> (Self, Stop) {
        let (send, events) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let control = Stop {
            cancelled: Arc::clone(&cancelled),
            send: send.clone(),
        };
        (
            Self {
                send,
                events,
                active: BTreeMap::new(),
                cancelled,
            },
            control,
        )
    }

    pub fn run(mut self, approval: Approval, store: Arc<Mutex<ProjectStore>>) -> Result<Finish> {
        worker::check_available()?;
        let token = {
            let mut project = store
                .lock()
                .map_err(|_| "Reopen the Project to resume local access.")?;
            if self.cancelled.load(Ordering::Acquire) {
                return Ok(Finish::Stopped);
            }
            let now = publication_time()?;
            let current = project.get_paragraph(approval.anchor)?;
            if current.body != approval.body
                || project.device() != approval.reviewer
                || project.approved_repository_commit(approval.anchor)? != approval.git_oid
            {
                return Err(
                    "The source or reviewing device changed. Review the task again.".into(),
                );
            }
            issue_capability(&mut project, approval.grant(now)?, now)?
        };
        let revocation = token.revocation();
        let ran = self.execute(
            &approval,
            CapabilitySession::open(Arc::clone(&store), token),
        );
        let stopped = self.stop_all();
        let mut project = store
            .lock()
            .map_err(|_| "Reopen the Project to resume local access.")?;
        let revoked = revoke_capability(&mut project, revocation);
        drop(approval.directory);
        let completed = ran?;
        stopped?;
        revoked?;
        if completed
            && !list_latest_agent_task_results(&mut project, approval.task)?
                .iter()
                .any(|report| {
                    report.holder == approval.actors[0].holder
                        && report.stage == ReportStage::Completed
                        && report.child_receipt.is_some()
                })
        {
            return Err("The Agent task stopped before an authorized result was returned.".into());
        }
        Ok(if completed {
            Finish::Returned
        } else {
            Finish::Stopped
        })
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the local task supervisor bounds worker lifetime by monotonic time"
    )]
    fn execute(&mut self, approval: &Approval, session: CapabilitySession) -> Result<bool> {
        if self.cancelled.load(Ordering::Acquire) {
            return Ok(false);
        }
        self.start(approval, Slot::Coordinator, session)?;
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(TASK_SECONDS))
            .ok_or("Task deadline is out of range.")?;
        while !self.active.is_empty() {
            let event = self
                .events
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "The local Agent task did not finish before its deadline.")?;
            if self.cancelled.load(Ordering::Acquire) {
                return Ok(false);
            }
            match event {
                Event::Stop => return Ok(false),
                Event::Activity(slot, BrokerActivity::Delegated) => {
                    self.start_child(approval, slot)?
                }
                Event::Activity(slot, BrokerActivity::Closed) => {
                    if let Some(actor) = self.active.remove(&slot) {
                        actor.close()?;
                    }
                }
            }
        }
        Ok(true)
    }

    fn start_child(&mut self, approval: &Approval, parent: Slot) -> Result<()> {
        let next = parent
            .next()
            .ok_or("The approved Worker cannot delegate.")?;
        let actor = self
            .active
            .get(&parent)
            .ok_or("The parent Agent is no longer active.")?;
        let candidate = actor
            .broker
            .take_next_child()?
            .ok_or("The delegated task is no longer available.")?;
        let expected = approval
            .actors
            .iter()
            .find(|actor| actor.slot == next)
            .ok_or("The child Agent was not approved.")?;
        if candidate.task != approval.task || candidate.holder != expected.holder {
            return Err("The delegated task no longer matches the approved Agent.".into());
        }
        self.start(approval, next, candidate.session)
    }

    fn start(&mut self, approval: &Approval, slot: Slot, session: CapabilitySession) -> Result<()> {
        if self.active.contains_key(&slot) {
            return Err("The approved Agent was already started.".into());
        }
        let actor = approval
            .actors
            .iter()
            .find(|actor| actor.slot == slot)
            .ok_or("This Agent was not approved.")?;
        let metadata = approval.metadata(slot)?;
        let mut broker = Broker::start_isolated(session)?;
        let events = broker
            .take_activity()
            .ok_or("The local Agent status channel is unavailable.")?;
        let send = self.send.clone();
        let _watcher = thread::Builder::new()
            .name("kasanagi-local-agent-status".into())
            .spawn(move || {
                for activity in events {
                    if send.send(Event::Activity(slot, activity)).is_err() {
                        break;
                    }
                }
            })?;
        let child = worker::launch(&actor.staged, &approval.endpoint, &metadata, &broker)?;
        let _prior = self.active.insert(slot, Running { broker, child });
        Ok(())
    }

    fn stop_all(self) -> Result<()> {
        let mut first = Ok(());
        for actor in self.active.into_values() {
            let closed = actor.close();
            if first.is_ok() {
                first = closed;
            }
        }
        first
    }
}
