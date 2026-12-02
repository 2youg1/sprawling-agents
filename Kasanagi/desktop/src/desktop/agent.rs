// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{AppContext as _, Context, Entity, FocusHandle, Focusable as _, Window};

use kasanagi::capability::{
    AgentOutput, adopt_agent_result, list_agent_results, list_latest_agent_task_results,
};
use kasanagi::publication::NoteAnchor;

use super::Desktop;
use super::controls::CloseTarget;
use super::mcp::McpStage;
use crate::workspace::{Result, Workspace};

mod pipeline;
mod profiles;

use kasanagi::project_store::CoordinatorSlot;

pub(crate) use pipeline::{Approval, Task};
use pipeline::{Finish, Pipeline, Stop};

pub(crate) struct AgentPanel {
    pub slot: CoordinatorSlot,
    pub coordinator: Entity<InputState>,
    pub secondary: Entity<InputState>,
    pub worker: Entity<InputState>,
    pub instruction: Entity<TextareaState>,
    pub focus: FocusHandle,
    pub stage: AgentStage,
    pub recent: Option<Task>,
}

pub(crate) enum AgentStage {
    Closed,
    Configure,
    Preparing,
    Review(Box<Approval>),
    Running(RunningTask),
    Results(Results),
}

pub(crate) struct RunningTask {
    pub task: Task,
    anchor: NoteAnchor,
    pub progress: Vec<AgentOutput>,
    stop: Stop,
    close: Option<CloseTarget>,
    done: AgentShutdown,
}

pub(crate) struct AgentShutdown(mpsc::Receiver<()>);

impl AgentShutdown {
    pub fn wait(self) -> Result<()> {
        self.0.recv_timeout(Duration::from_secs(15)).map_err(|_| "The local Agent task did not finish stopping. Reopen the Project before retrying erase.")?;
        Ok(())
    }
}

pub(crate) struct Results {
    pub anchor: NoteAnchor,
    pub entries: Vec<AgentOutput>,
}

#[derive(Clone, Copy)]
pub(crate) enum AgentAction {
    SelectSetup(CoordinatorSlot),
    SaveSetup,
    Configure,
    Review,
    Begin,
    Stop,
    Cancel,
    Results,
    Adopt(u128),
}

impl AgentPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Desktop>) -> Self {
        Self {
            slot: CoordinatorSlot::First,
            coordinator: cx
                .new(|cx| InputState::new(window, cx).placeholder("/path/to/coordinator")),
            secondary: cx
                .new(|cx| InputState::new(window, cx).placeholder("/path/to/secondary-agent")),
            worker: cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/worker")),
            instruction: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 5)
                    .placeholder("What should the Agents do?")
            }),
            focus: cx.focus_handle(),
            stage: AgentStage::Closed,
            recent: None,
        }
    }

    pub fn overlay(&self) -> bool {
        matches!(
            &self.stage,
            AgentStage::Configure
                | AgentStage::Preparing
                | AgentStage::Review(_)
                | AgentStage::Results(_)
        )
    }

    pub fn busy(&self) -> bool {
        !matches!(&self.stage, AgentStage::Closed)
    }

    pub fn running_for(&self, anchor: NoteAnchor) -> bool {
        matches!(&self.stage, AgentStage::Running(task) if task.anchor == anchor)
    }

    pub(super) fn defer_close(&mut self, target: CloseTarget) -> bool {
        let AgentStage::Running(task) = &mut self.stage else {
            return false;
        };
        if !matches!(task.close, Some(CloseTarget::Window)) {
            task.close = Some(target);
        }
        task.stop.request();
        true
    }

    pub fn closing(&self) -> bool {
        matches!(&self.stage, AgentStage::Running(task) if task.close.is_some())
    }

    pub fn stop_for_erase(&mut self) -> Option<AgentShutdown> {
        self.recent = None;
        let AgentStage::Running(task) = std::mem::replace(&mut self.stage, AgentStage::Closed)
        else {
            return None;
        };
        task.stop.request();
        Some(task.done)
    }

    pub fn stopping(&self) -> bool {
        matches!(&self.stage, AgentStage::Running(run) if run.stop.requested())
    }
}

impl Desktop {
    pub(super) fn run_agent(
        &mut self,
        action: AgentAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        match action {
            AgentAction::Configure => {
                if self.agent.busy() || !matches!(self.mcp.stage, McpStage::Closed) {
                    return Err("End the current Agent or MCP session first.".into());
                }
                self.persist_editor(cx)?;
                if self.project()?.cache_only {
                    return Err(
                        "Open the current Project against its independent checkpoint first.".into(),
                    );
                }
                self.agent.stage = AgentStage::Configure;
                self.agent
                    .instruction
                    .update(cx, |field, cx| field.set_value("", window, cx));
                self.select_setup(CoordinatorSlot::First, window, cx)?;
                window.focus(&self.agent.coordinator.read(cx).focus_handle(cx), cx);
            }
            AgentAction::SelectSetup(slot) => self.select_setup(slot, window, cx)?,
            AgentAction::SaveSetup => self.save_setup(cx)?,
            AgentAction::Review => return self.prepare_agent(window, cx),
            AgentAction::Begin => return self.begin_agent(window, cx),
            AgentAction::Stop => {
                if let AgentStage::Running(task) = &self.agent.stage {
                    task.stop.request();
                    self.notice("Stopping the local Agent task…", false);
                }
            }
            AgentAction::Cancel => {
                if matches!(
                    self.agent.stage,
                    AgentStage::Configure | AgentStage::Review(_) | AgentStage::Results(_)
                ) {
                    self.agent.stage = AgentStage::Closed;
                    self.focus_note(window, cx);
                }
            }
            AgentAction::Results => return self.open_agent_results(window, cx),
            AgentAction::Adopt(receipt) => return self.adopt_agent_result(receipt, window, cx),
        }
        Ok(())
    }

    fn prepare_agent(&mut self, window: &Window, cx: &mut Context<Self>) -> Result<()> {
        if !matches!(self.agent.stage, AgentStage::Configure) {
            return Err("Choose the local Agent programs first.".into());
        }
        let instruction = self.agent.instruction.read(cx).value().to_string();
        let paths = [
            &self.agent.coordinator,
            &self.agent.secondary,
            &self.agent.worker,
        ]
        .map(|field| field.read(cx).value().to_string());
        let workspace = self.project()?;
        let anchor = current_anchor(workspace)?;
        let store = Arc::clone(&workspace.store);
        self.agent.stage = AgentStage::Preparing;
        self.opening = true;
        let work = cx.background_spawn(async move {
            Approval::prepare(
                &store,
                anchor,
                paths.each_ref().map(String::as_str),
                &instruction,
            )
        });
        cx.spawn_in(window, async move |owner, cx| {
            let outcome = work.await;
            owner.update_in(cx, |view, window, cx| {
                view.opening = false;
                if !matches!(view.agent.stage, AgentStage::Preparing) {
                    return;
                }
                match outcome {
                    Ok(preview) => {
                        view.agent.stage = AgentStage::Review(Box::new(preview));
                        window.focus(&view.agent.focus, cx);
                    }
                    Err(error) => {
                        view.agent.stage = AgentStage::Configure;
                        view.notice(error.to_string(), true);
                        window.focus(&view.agent.coordinator.read(cx).focus_handle(cx), cx);
                    }
                }
                cx.notify();
            })
        })
        .detach();
        Ok(())
    }

    fn begin_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let workspace = self.project()?;
        let store = Arc::clone(&workspace.store);
        let anchor = current_anchor(workspace)?;
        let AgentStage::Review(preview) =
            std::mem::replace(&mut self.agent.stage, AgentStage::Closed)
        else {
            return Err("Review the selected passage and the Agent programs first.".into());
        };
        if preview.anchor != anchor {
            return Err("The selected paragraph changed. Prepare a new task review.".into());
        }
        let task = preview.task();
        let (pipeline, stop) = Pipeline::new();
        let (notify, done) = mpsc::channel();
        self.agent.stage = AgentStage::Running(RunningTask {
            task,
            anchor,
            progress: Vec::new(),
            stop,
            close: None,
            done: AgentShutdown(done),
        });
        self.agent.recent = Some(task);
        self.notice(
            "Starting the isolated Coordinator for the reviewed passage.",
            false,
        );
        window.focus(&self.selected_paragraph, cx);
        self.watch_agent_progress(task, window, cx);
        let work = cx.background_spawn(async move {
            let outcome = pipeline.run(*preview, store);
            match notify.send(()) {
                Ok(()) | Err(mpsc::SendError(())) => outcome,
            }
        });
        cx.spawn_in(window, async move |owner, cx| {
            let outcome = work.await;
            owner.update_in(cx, |view, window, cx| {
                let close = match &view.agent.stage {
                    AgentStage::Running(active) if active.task.id == task.id => active.close,
                    _ => return,
                };
                view.agent.stage = AgentStage::Closed;
                if let Some(target) = close {
                    view.finish_requested_close(target, window, cx);
                    cx.notify();
                    return;
                }
                match outcome {
                    Ok(Finish::Returned) => {
                        view.notice("The local Agent task has results to review.", false)
                    }
                    Ok(Finish::Stopped) => view.notice("The local Agent task has stopped.", false),
                    Err(error) => view.notice(error.to_string(), true),
                }
                cx.notify();
            })
        })
        .detach();
        Ok(())
    }

    fn watch_agent_progress(&self, task: Task, window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |owner, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(750))
                    .await;
                let updated =
                    owner.update_in(cx, |view, _, cx| view.refresh_agent_progress(task, cx));
                if !matches!(updated, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    fn refresh_agent_progress(&mut self, task: Task, cx: &mut Context<Self>) -> bool {
        if !matches!(&self.agent.stage, AgentStage::Running(active) if active.task.id == task.id && active.close.is_none())
        {
            return false;
        }
        let Some(reports) = self.project().ok().and_then(|workspace| {
            let mut project = workspace.store.try_lock().ok()?;
            Some(list_latest_agent_task_results(&mut project, task.id).unwrap_or_default())
        }) else {
            return true;
        };
        let latest = task.latest(reports);
        if let AgentStage::Running(active) = &mut self.agent.stage
            && !active
                .progress
                .iter()
                .map(|entry| entry.receipt_id)
                .eq(latest.iter().map(|entry| entry.receipt_id))
        {
            active.progress = latest;
            cx.notify();
        }
        true
    }

    fn open_agent_results(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        if self.agent.busy() {
            return Err("Finish the current task before opening its results.".into());
        }
        self.persist_editor(cx)?;
        let workspace = self.project()?;
        let anchor = current_anchor(workspace)?;
        let mut entries = workspace.with_store(|store| Ok(list_agent_results(store)?))?;
        entries.retain(|entry| entry.sources.contains(&anchor));
        entries.reverse();
        self.agent.stage = AgentStage::Results(Results { anchor, entries });
        window.focus(&self.agent.focus, cx);
        Ok(())
    }

    fn adopt_agent_result(
        &mut self,
        receipt: u128,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let AgentStage::Results(results) = &self.agent.stage else {
            return Err("Open the Agent result for review first.".into());
        };
        if !results
            .entries
            .iter()
            .any(|entry| entry.receipt_id == receipt)
        {
            return Err("This Agent result is unavailable in the current review.".into());
        }
        let anchor = results.anchor;
        let workspace = self.project()?;
        if current_anchor(workspace)? != anchor {
            return Err("Return to the reviewed paragraph before adopting this result.".into());
        }
        let draft =
            workspace.with_store(|store| Ok(adopt_agent_result(store, receipt, anchor)?))?;
        workspace.select_paragraph(anchor)?;
        workspace.select_draft(draft)?;
        self.agent.stage = AgentStage::Closed;
        self.focus_note(window, cx);
        self.notice(
            "Agent result saved as an attributed draft for your review.",
            false,
        );
        Ok(())
    }
}

fn current_anchor(workspace: &Workspace) -> Result<NoteAnchor> {
    workspace
        .margin
        .as_ref()
        .map(|margin| margin.anchor)
        .ok_or_else(|| "Select a paragraph first.".into())
}
