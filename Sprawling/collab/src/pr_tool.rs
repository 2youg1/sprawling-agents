// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use kernel::{
    Address, AxCode, AxError, B3Hash, CostTier, Effect, Locator, Payload, RenderIntent, Temporal,
    Tool, ToolCall, ToolDef, ToolMeta, ToolName, ToolOutcome,
};
use serde_json::{Map, Value};

use crate::fanin::Claim;
use crate::pr::Pr;
use crate::workshop::NodeId;

mod request;

pub use request::{MergedRequest, OpenRequest, RejectedRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrEffect {
    Opened {
        branch: String,
    },

    Merged {
        request: OpenRequest,
        by: String,
    },

    Rejected {
        request: OpenRequest,
        by: String,
        why: String,
    },
}

type Reader = Arc<dyn Fn(&Address) -> kernel::ReadVerdict + Send + Sync>;

pub struct PrDesk {
    who: String,
    room: Address,

    branch: Option<String>,
    node: Option<NodeId>,
    open: Vec<OpenRequest>,
    effects: Vec<PrEffect>,
    needs_project: BTreeSet<String>,
    reader: Option<Reader>,
}

impl std::fmt::Debug for PrDesk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrDesk")
            .field("room", &self.room)
            .finish_non_exhaustive()
    }
}

impl PrDesk {
    #[must_use]
    pub fn new(
        who: String,
        room: Address,
        branch: Option<String>,
        node: Option<NodeId>,
        open: Vec<OpenRequest>,
    ) -> PrDesk {
        PrDesk {
            needs_project: Self::shared_branches(&open),
            reader: None,
            who,
            room,
            branch,
            node,
            open,
            effects: Vec::new(),
        }
    }

    fn shared_branches(open: &[OpenRequest]) -> BTreeSet<String> {
        let mut branches = BTreeSet::new();
        let mut shared = BTreeSet::new();
        for request in open {
            if !branches.insert(&request.branch) {
                shared.insert(request.branch.clone());
            }
        }
        shared
    }

    pub fn bind_reader(&mut self, reader: Reader) {
        self.open
            .retain(|request| reader(&request.project) == kernel::ReadVerdict::Open);
        self.needs_project = Self::shared_branches(&self.open);
        self.reader = Some(reader);
    }

    fn visible(&self, request: &OpenRequest) -> bool {
        self.reader
            .as_ref()
            .is_none_or(|read| read(&request.project) == kernel::ReadVerdict::Open)
    }

    pub fn take_effects(&mut self) -> Vec<PrEffect> {
        std::mem::take(&mut self.effects)
    }

    fn open(&mut self) -> Result<Payload, AxError> {
        let (Some(branch), Some(node)) = (self.branch.clone(), self.node.clone()) else {
            return Err(AxError::failure(
                AxCode::ToolUnavailable,
                "open a pull request",
                "this run has no tree of its own",
            )
            .with_recovery(
                "work in a building whose rules ask for review; a run that writes straight into \
                 the city has nothing to offer for merging",
            ));
        };
        if self
            .open
            .iter()
            .any(|request| request.branch == branch && self.room.is_within(&request.project))
            || self
                .effects
                .iter()
                .any(|effect| matches!(effect, PrEffect::Opened { .. }))
        {
            return Err(
                AxError::failure(AxCode::InvalidArgs, "open a pull request", branch).with_recovery(
                    "this branch already has a request waiting; ask someone to check it",
                ),
            );
        }

        self.effects.push(PrEffect::Opened {
            branch: branch.clone(),
        });
        let mut result = Map::new();
        result.insert("node".to_owned(), Value::String(node.as_str().to_owned()));
        result.insert("branch".to_owned(), Value::String(branch));
        result.insert(
            "waiting_for".to_owned(),
            Value::String("another resident to check it".to_owned()),
        );
        Payload::new(result)
    }

    fn list(&self) -> Result<Payload, AxError> {
        let mut rows = Vec::with_capacity(self.open.len());
        for request in self.open.iter().filter(|r| self.visible(r)) {
            let mut row = Map::new();
            row.insert(
                "node".to_owned(),
                Value::String(request.node.as_str().to_owned()),
            );
            row.insert(
                "project".to_owned(),
                Value::String(request.project.to_string()),
            );
            row.insert("branch".to_owned(), Value::String(request.branch.clone()));
            row.insert("commit".to_owned(), Value::String(request.commit.clone()));
            row.insert(
                "implementer".to_owned(),
                Value::String(request.implementer.clone()),
            );

            row.insert(
                "yours".to_owned(),
                Value::Bool(request.implementer == self.who),
            );
            rows.push(Value::Object(row));
        }
        let mut result = Map::new();
        result.insert("requests".to_owned(), Value::Array(rows));
        Payload::new(result)
    }

    fn check(&mut self, args: &Map<String, Value>) -> Result<Payload, AxError> {
        let branch = text(args, "branch", "check a pull request")?;
        let project = args
            .get("project")
            .map(|_| text(args, "project", "check a pull request").and_then(Address::parse))
            .transpose()?;
        if project.is_none() && self.needs_project.contains(branch) {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "check a pull request",
                format!("more than one project uses branch {branch}"),
            )
            .with_recovery("pass the project and branch from the same entry in pr list"));
        }
        let Some(request) = self
            .open
            .iter()
            .find(|request| {
                request.branch == branch
                    && project
                        .as_ref()
                        .is_none_or(|project| project == &request.project)
                    && self.visible(request)
            })
            .cloned()
        else {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "check a pull request",
                branch.to_owned(),
            )
            .with_recovery(
                "list the requests waiting, then use the project and branch of one request",
            ));
        };
        if self.needs_project.contains(branch) && !self.room.is_within(&request.project) {
            return Err(AxError::failure(
                AxCode::GateDenied,
                "check a pull request",
                branch.to_owned(),
            )
            .with_recovery(
                "ask a resident of the target project to review this shared branch name",
            ));
        }
        if request.implementer == self.who {
            return Err(AxError::failure(
                AxCode::GateDenied,
                "check a pull request",
                branch.to_owned(),
            )
            .with_recovery("you wrote this; ask another resident to run the done check on it"));
        }
        let passed = args.get("passed").and_then(Value::as_bool).ok_or_else(|| {
            AxError::failure(
                AxCode::InvalidArgs,
                "check a pull request",
                "missing boolean argument `passed`",
            )
            .with_recovery("say whether the node's own done check passed, as true or false")
        })?;
        let mut result = Map::new();
        result.insert(
            "project".to_owned(),
            Value::String(request.project.to_string()),
        );
        result.insert("branch".to_owned(), Value::String(branch.to_owned()));
        result.insert(
            "reviewed_commit".to_owned(),
            Value::String(request.commit.clone()),
        );
        result.insert("merged".to_owned(), Value::Bool(false));
        if !passed {
            let why = args
                .get("why")
                .and_then(Value::as_str)
                .unwrap_or("the done check did not pass")
                .to_owned();
            result.insert("status".to_owned(), Value::String("rejected".to_owned()));
            result.insert("why".to_owned(), Value::String(why.clone()));
            let receipt = Payload::new(result)?;
            self.open.retain(|held| held != &request);
            self.effects.push(PrEffect::Rejected {
                request,
                by: self.who.clone(),
                why,
            });
            return Ok(receipt);
        }

        let digest = B3Hash::digest(request.commit.as_bytes());
        let claim = Claim::new(
            request.node.clone(),
            Locator::parse(&format!("file:{}@{}", self.room.as_str(), request.commit))?,
            digest,
            request.implementer.clone(),
        );
        let artifact = claim.verified(true, &self.who)?;
        let pending = Pr::open(
            request.node.clone(),
            request.implementer.clone(),
            request.branch.clone(),
        )?;
        let verified = pending.verified(&artifact)?;
        result.insert(
            "status".to_owned(),
            Value::String("pending_admission".to_owned()),
        );
        result.insert(
            "next".to_owned(),
            Value::String(
                "After this run, check the ledger for a merge, rejection or new review request. \
                 Only a merge record confirms landing."
                    .to_owned(),
            ),
        );
        result.insert(
            "verified_by".to_owned(),
            Value::String(verified.verified_by().to_owned()),
        );
        let receipt = Payload::new(result)?;
        self.open.retain(|held| held != &request);
        self.effects.push(PrEffect::Merged {
            request,
            by: self.who.clone(),
        });
        Ok(receipt)
    }
}

pub struct PrTool {
    meta: ToolMeta,
    desk: Arc<Mutex<PrDesk>>,
}

impl PrTool {
    pub fn definition() -> Result<ToolDef, AxError> {
        let mut properties = Map::new();
        for (field, kind, description) in [
            (
                "action",
                "string",
                "`open` to offer your work, `list` to see what is waiting, `check` to run \
                 someone else's done check. For tested admission, first run the tests with \
                 exec.check set to the commit from list. A positive check submits the review. \
                 Only a later merge record confirms landing.",
            ),
            ("branch", "string", "check only: the branch you looked at"),
            (
                "project",
                "string",
                "check only: for a shared branch name, use your own project from list",
            ),
            (
                "passed",
                "boolean",
                "check only: whether that node's own done check passed",
            ),
            ("why", "string", "check only: why it did not pass"),
        ] {
            let mut spec = Map::new();
            spec.insert("type".to_owned(), Value::String(kind.to_owned()));
            spec.insert(
                "description".to_owned(),
                Value::String(description.to_owned()),
            );
            properties.insert(field.to_owned(), Value::Object(spec));
        }
        let mut params = Map::new();
        params.insert("type".to_owned(), Value::String("object".to_owned()));
        params.insert("properties".to_owned(), Value::Object(properties));
        params.insert(
            "required".to_owned(),
            Value::Array(vec![Value::String("action".to_owned())]),
        );
        Ok(ToolDef {
            name: ToolName::parse("pr")?,
            description: "Offer your work for review, or check someone else's; nothing you wrote \
                          reaches the building until another resident has checked it."
                .to_owned(),
            input_schema: Payload::new(params)?,
        })
    }

    pub fn new(room: Address, desk: Arc<Mutex<PrDesk>>) -> Result<PrTool, AxError> {
        let defined = Self::definition()?;
        Ok(PrTool {
            meta: ToolMeta {
                name: defined.name,
                disclosure: defined.description,
                params: defined.input_schema,
                effect: Effect::Write { domain: room },
                cost_tier: CostTier::Free,
                timeout: None,
                render: RenderIntent::Generic,
                temporal: Temporal::Timeless,
            },
            desk,
        })
    }
}

impl Tool for PrTool {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn invoke(&self, call: &ToolCall) -> Result<ToolOutcome, AxError> {
        if call.name != self.meta.name {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "work a pull request",
                format!("call routed to the wrong tool: {}", call.name.as_str()),
            )
            .with_recovery(format!(
                "call `{}`, the name this tool answers to",
                self.meta.name.as_str()
            )));
        }
        let args = call.args.as_map();
        let mut desk = self.desk.lock().map_err(|_| {
            AxError::failure(
                AxCode::StorageFatal,
                "reach the request register",
                "the register is already in use",
            )
            .with_recovery("restart this city")
        })?;
        let result = match text(args, "action", "read a pull request action")? {
            "open" => desk.open()?,
            "list" => desk.list()?,
            "check" => desk.check(args)?,
            other => {
                return Err(AxError::failure(
                    AxCode::InvalidArgs,
                    "read a pull request action",
                    other.to_owned(),
                )
                .with_recovery("use `open`, `list` or `check`"));
            }
        };
        Ok(ToolOutcome {
            result,
            attachments: Vec::new(),
        })
    }
}

fn text<'a>(args: &'a Map<String, Value>, key: &str, action: &str) -> Result<&'a str, AxError> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| {
        AxError::failure(
            AxCode::InvalidArgs,
            action.to_owned(),
            format!("missing string argument `{key}`"),
        )
        .with_recovery(format!("pass `{key}` as a string"))
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::wildcard_enum_match_arm,
    clippy::let_underscore_must_use,
    clippy::let_underscore_untyped,
    reason = "test code"
)]
mod tests;
