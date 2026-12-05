// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxCode, AxError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProbeId {
    pub name: String,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Probe {
    id: ProbeId,
    questions: Vec<String>,
}

impl Probe {
    pub fn new(id: ProbeId, questions: Vec<String>) -> Result<Probe, AxError> {
        if questions.is_empty() {
            return Err(AxError::failure(
                AxCode::ConfigInvalid,
                "build a probe",
                format!("{} v{} asks nothing", id.name, id.version),
            )
            .with_recovery("ask at least one question, or do not build the probe"));
        }
        if questions.iter().any(|question| question.trim().is_empty()) {
            return Err(AxError::failure(
                AxCode::ConfigInvalid,
                "build a probe",
                format!("{} v{} has a blank question", id.name, id.version),
            )
            .with_recovery(
                "remove the blank; a question nobody can answer always reads as a loss",
            ));
        }
        Ok(Probe { id, questions })
    }

    #[must_use]
    pub fn id(&self) -> &ProbeId {
        &self.id
    }

    #[must_use]
    pub fn questions(&self) -> &[String] {
        &self.questions
    }

    pub fn answered(&self, answers: Vec<String>) -> Result<Answers, AxError> {
        if answers.len() != self.questions.len() {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "record probe answers",
                format!(
                    "{} answers for {} questions",
                    answers.len(),
                    self.questions.len()
                ),
            )
            .with_recovery(
                "answer every question, in order; an unanswered one is an empty string",
            ));
        }
        Ok(Answers {
            id: self.id.clone(),
            answers,
        })
    }
}

pub(crate) fn handoff_probe() -> Result<Probe, AxError> {
    Probe::new(
        ProbeId {
            name: "handoff".to_owned(),
            version: 1,
        },
        [
            "What is the task, in one line?",
            "What has been done so far, in one line?",
            "What is the next step, in one line?",
            "Which file must be read first? Answer with its path only.",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answers {
    id: ProbeId,
    answers: Vec<String>,
}

impl Answers {
    #[must_use]
    pub fn answers(&self) -> &[String] {
        &self.answers
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub kept: u32,

    pub lost: Vec<u32>,
}

pub fn compare(before: &Answers, after: &Answers) -> Result<Comparison, AxError> {
    if before.id != after.id {
        return Err(AxError::failure(
            AxCode::InvalidArgs,
            "compare probe readings",
            format!(
                "{} v{} against {} v{}",
                before.id.name, before.id.version, after.id.name, after.id.version
            ),
        )
        .with_recovery(
            "compare readings of one edition; a probe whose questions changed is a different \
             instrument, and mixing the two measures the instrument",
        ));
    }
    let mut kept: u32 = 0;
    let mut lost = Vec::new();
    for (index, (was, now)) in before.answers.iter().zip(after.answers.iter()).enumerate() {
        let position = u32::try_from(index).unwrap_or(u32::MAX);
        if was.trim() == now.trim() {
            kept = kept.saturating_add(1);
        } else {
            lost.push(position);
        }
    }
    Ok(Comparison { kept, lost })
}
