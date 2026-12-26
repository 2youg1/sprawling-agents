// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::event::record::{EvidenceCite, FreezeCause};
use kernel::{Address, EventKind, RunId, Seq, TimeMs};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RunSummary {
    pub run: RunId,
    pub who: String,
    pub frozen: bool,
    pub last_seq: Seq,
    pub last_kind: EventKind,

    pub addr: Option<Address>,

    pub started: Option<TimeMs>,

    pub completion: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<OutcomeStamp>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<Box<RunProof>>,

    pub pr: Option<String>,

    pub ask: Option<String>,

    pub task: Option<String>,

    pub goal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_began: Option<Seq>,

    #[serde(default)]
    pub waiting: Option<Waiting>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OutcomeStamp {
    pub at: TimeMs,
    pub seq: Seq,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<FreezeCause>,
    pub failed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Waiting {
    pub on: Address,
    pub until: TimeMs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RunProof {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<EvidenceCite>,
    pub incomplete: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<RecordedRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<RecordedCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RecordedRange {
    pub first: Seq,
    pub base: kernel::GitOid,
    pub last: Seq,
    pub head: kernel::GitOid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RecordedCheck {
    pub called: Seq,
    pub target: Option<String>,
    pub answered: Option<Seq>,
    pub exit_code: Option<i32>,
    pub changed_after: bool,
}
