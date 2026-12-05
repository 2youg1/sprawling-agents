// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxError, NodeId, RunId, UsdMicros};

use super::holding::Views;

impl Views {
    pub(super) fn cost_of_answer(&self, node: &NodeId) -> Result<wire::CostOfAnswer, AxError> {
        let held = self.claims.get(node).cloned().unwrap_or_default();
        let mut runs: Vec<(RunId, UsdMicros)> = Vec::with_capacity(held.len());
        let mut spent: u64 = 0;
        for run in held {
            let billed = self.billed_to(run)?;
            spent = spent.saturating_add(billed.get());
            runs.push((run, billed));
        }
        Ok(wire::CostOfAnswer {
            node: node.clone(),
            spent: UsdMicros::new(spent),
            runs,
        })
    }

    pub(super) fn run_costs_answer(&self, runs: &[RunId]) -> wire::RunCostsAnswer {
        wire::RunCostsAnswer {
            asked: runs.to_vec(),
            runs: runs
                .iter()
                .take(wire::RUN_COSTS_MAX)
                .filter_map(|run| self.billed_to(*run).ok().map(|billed| (*run, billed)))
                .collect(),
        }
    }

    pub(super) fn billed_to(&self, run: RunId) -> Result<UsdMicros, AxError> {
        match self.attribution.billed_to(&run) {
            Some(billed) => Ok(billed),
            None if self.hot.was_evicted(&run) => self.ledger_ask().recalled_bill(run),
            None => Ok(UsdMicros::default()),
        }
    }
}
