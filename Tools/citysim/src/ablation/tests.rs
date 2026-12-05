// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::capabilities::CITY_CAPABILITIES;
use super::{Ablation, Cost};

const CITY_MD: &str = include_str!("../../../../Sprawling/city/templates/City.md");

#[test]
#[ignore = "on demand: evidence for the next edit of City.md, never a gate"]
fn city_md_ablation_run() {
    let ablation = Ablation::new(CITY_MD, CITY_CAPABILITIES).unwrap();
    println!("City.md ablation: {} passages", ablation.charges().len());
    for charge in ablation.costliest_first() {
        let cost = match &charge.cost {
            Cost::Untouched => "-".to_owned(),
            Cost::Restated { also_said } => format!("restated: {}", also_said.join(", ")),
            Cost::Sole { lost } => format!("{} lost: {}", lost.len(), lost.join(", ")),
        };
        println!(
            "  [{}] {} bytes | {} | {}",
            charge.passage.index,
            charge.passage.removed.get(),
            charge.passage.opening,
            cost
        );
    }
}
