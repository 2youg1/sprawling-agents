// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::event::record::{EvalCoverage, EvalRun};
use kernel::{AxError, EventKind, Ledger, Model, RunId};

use crate::effect;

use super::{Handover, RunWorker, Site, Stamping};

pub(super) mod probe;

const PROBE_TOKENS: Option<kernel::Ceiling> = kernel::Ceiling::new(256);

const PROBE_FRAME: &str = "Answer each numbered question on its own line, in order, in as few \
     words as the question allows. Start each answer with its number, a period and a space. Write nothing else.";

fn questions_block(probe: &probe::Probe) -> String {
    let mut text = String::from(PROBE_FRAME);
    text.push('\n');
    for (index, question) in probe.questions().iter().enumerate() {
        text.push_str(&format!("{}. {question}\n", index.saturating_add(1)));
    }
    text
}

struct Numbered<'a> {
    number: usize,
    answer: &'a str,
    compact: bool,
}

fn numbered(line: &str) -> Option<Numbered<'_>> {
    let line = line.trim();
    let at = line.find(['.', ')', '．', '）', '、'])?;
    let (prefix, tail) = line.split_at_checked(at)?;
    let mut chars = tail.chars();
    let point = matches!(chars.next()?, '.' | '．');
    let rest = chars.as_str();
    if point && rest.starts_with(char::is_numeric) {
        return None;
    }
    Some(Numbered {
        number: prefix.parse().ok()?,
        answer: rest.trim(),
        compact: point && !rest.is_empty() && !rest.starts_with(char::is_whitespace),
    })
}

fn answers_from(said: &str, count: usize) -> Vec<String> {
    let labels: Vec<_> = said
        .lines()
        .filter_map(numbered)
        .filter(|label| !label.compact || (1..=count).contains(&label.number))
        .collect();
    if labels.is_empty() || matches!(labels.as_slice(), [only] if only.compact) {
        let mut answers: Vec<_> = said
            .lines()
            .take(count)
            .map(|line| line.trim().to_owned())
            .collect();
        answers.resize(count, String::new());
        return answers;
    }
    let mut answers = vec![None; count];
    for Numbered { number, answer, .. } in labels {
        if let Some(slot) = number
            .checked_sub(1)
            .and_then(|index| answers.get_mut(index))
        {
            *slot = Some(if slot.is_some() { "" } else { answer });
        }
    }
    answers
        .into_iter()
        .map(|answer| answer.unwrap_or_default().to_owned())
        .collect()
}

fn text_of(returned: &kernel::ModelReturn) -> Option<String> {
    let blocks = kernel::model::content_from_message(&returned.message).ok()?;
    Some(
        blocks
            .into_iter()
            .filter_map(|block| match block {
                kernel::ContentBlock::Text { text } => Some(text),
                kernel::ContentBlock::Thinking { .. }
                | kernel::ContentBlock::RedactedThinking { .. }
                | kernel::ContentBlock::ToolUse { .. }
                | kernel::ContentBlock::Image(_)
                | kernel::ContentBlock::ToolResult { .. } => None,
            })
            .collect::<Vec<String>>()
            .join("\n"),
    )
}

fn reading(
    probe: &probe::Probe,
    returned: Option<&kernel::ModelReturn>,
) -> Result<probe::Answers, AxError> {
    match returned.and_then(text_of) {
        Some(said) => probe.answered(answers_from(&said, probe.questions().len())),
        None => Ok(probe.unavailable()),
    }
}

impl RunWorker {
    pub(super) fn probe_before(
        &mut self,
        adapter: Option<&mut super::keeping_warm::Door>,
        frozen: &runtime::Run<runtime::run::Frozen>,
        who: &str,
    ) -> Result<probe::Answers, AxError> {
        let probe = probe::handoff_probe()?;
        let plan = frozen.plan();
        let mut messages: Vec<kernel::ChatMessage> = frozen
            .transcript()
            .map(|transcript| {
                transcript
                    .lines()
                    .iter()
                    .filter_map(|line| serde_json::from_str(line).ok())
                    .collect()
            })
            .unwrap_or_default();
        messages.push(kernel::ChatMessage {
            role: kernel::Role::User,
            content: vec![kernel::ContentBlock::Text {
                text: questions_block(&probe),
            }],
        });
        let answered = adapter.and_then(|model| {
            let request = kernel::ModelRequest {
                policy: plan.policy.clone(),
                segments: plan.prefix.segment_hashes(),
                chat: kernel::ChatRequest {
                    model: plan.shape.model.clone(),
                    max_tokens: PROBE_TOKENS,
                    system: plan.prefix.system_blocks().ok()?,
                    messages: std::borrow::Cow::Owned(messages),
                    tools: std::borrow::Cow::Borrowed(&[]),
                    breakpoint: kernel::MessageBreakpoint::Unmarked,
                    shared: kernel::SharedPrefix::Unshared,
                    effort: plan.shape.effort,
                    generation: plan.shape.generation.settings.clone(),
                },
            };
            model.call(&request).ok()
        });
        let before = reading(&probe, answered.as_ref())?;
        if !before.available() {
            self.note(
                runtime::diagnostics::Level::Refuse,
                "crate::worker::probing::probe",
                &format!("{who} could not be asked before handing over"),
            );
        }
        Ok(before)
    }
}

impl Site {
    pub(super) fn probe_after<L: Ledger>(
        &mut self,
        plan: &runtime::RunPlan,
        handed: &Handover,
        lines: &mut Stamping<'_, L>,
    ) -> Result<(), AxError> {
        let Ok(probe) = probe::handoff_probe() else {
            return Ok(());
        };
        let answered = self.adapter.as_mut().and_then(|model| {
            let request = kernel::ModelRequest {
                policy: plan.policy.clone(),
                segments: plan.prefix.segment_hashes(),
                chat: kernel::ChatRequest {
                    model: plan.shape.model.clone(),
                    max_tokens: PROBE_TOKENS,
                    system: plan.prefix.system_blocks().ok()?,
                    messages: std::borrow::Cow::Owned(vec![kernel::ChatMessage {
                        role: kernel::Role::User,
                        content: vec![kernel::ContentBlock::Text {
                            text: questions_block(&probe),
                        }],
                    }]),
                    tools: std::borrow::Cow::Borrowed(&[]),
                    breakpoint: kernel::MessageBreakpoint::Unmarked,
                    shared: kernel::SharedPrefix::Unshared,
                    effort: plan.shape.effort,
                    generation: plan.shape.generation.settings.clone(),
                },
            };
            model.call(&request).ok()
        });
        let after = reading(&probe, answered.as_ref())?;
        let comparison = probe::compare(&handed.before, &after)?;
        lines.record_for(
            plan.run,
            effect::Line {
                who: self.who.clone(),
                addr: plan.addr.clone(),
                kind: EventKind::EvalRun,
                data: kernel::Payload::of(&eval_payload(
                    &probe,
                    handed.predecessor,
                    (&handed.before, &after),
                    &comparison,
                ))?,
            },
        )
    }
}

fn eval_payload(
    probe: &probe::Probe,
    predecessor: RunId,
    readings: (&probe::Answers, &probe::Answers),
    comparison: &probe::Comparison,
) -> EvalRun {
    let (before, after) = readings;
    EvalRun {
        probe: probe.id().name.clone(),
        version: probe.id().version,
        predecessor,
        kept: comparison.kept,
        lost: comparison.lost.clone(),
        before: before.answers().to_vec(),
        after: after.answers().to_vec(),
        coverage: Some(EvalCoverage {
            before_available: before.available(),
            after_available: after.available(),
            missing: comparison.missing.clone(),
        }),
    }
}

#[cfg(test)]
mod tests;
