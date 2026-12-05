// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::{Access, Cpu, Left, Plan, Processor, Topology, plan};

#[derive(Debug, Clone)]
struct Drawn {
    class: u8,
    threads: u32,
    cache: u32,
    barred: Vec<bool>,
}

fn drawn() -> impl Strategy<Value = Drawn> {
    (
        0u8..4,
        1u32..3,
        0u32..3,
        proptest::collection::vec(any::<bool>(), 2),
    )
        .prop_map(|(class, threads, cache, barred)| Drawn {
            class,
            threads,
            cache,
            barred,
        })
}

fn topology() -> impl Strategy<Value = Vec<Cpu>> {
    (proptest::collection::vec(drawn(), 0..10), 0u8..8)
        .prop_map(|(cores, spoil)| {
            let mut cpus = Vec::new();
            for (core, d) in (0u32..).zip(&cores) {
                for thread in 0..d.threads {
                    let index = usize::try_from(thread).unwrap();
                    cpus.push(Cpu {
                        processor: Processor {
                            group: u16::from(core >= 6),
                            number: core * 2 + thread,
                        },
                        class: d.class,
                        core,
                        cache: d.cache,
                        access: if d.barred[index] {
                            Access::Barred
                        } else {
                            Access::Allowed
                        },
                    });
                }
            }
            match (spoil, cpus.first().copied()) {
                (0, Some(first)) => cpus.push(first),
                (1, Some(first)) => cpus.push(Cpu {
                    processor: Processor {
                        group: first.processor.group,
                        number: 999,
                    },
                    class: first.class.wrapping_add(1),
                    ..first
                }),
                _ => {}
            }
            cpus
        })
        .prop_shuffle()
}

fn seats(plan: &Plan) -> &[Processor] {
    match plan {
        Plan::Seats(seats) => seats,
        Plan::LeftToOs(_) => &[],
    }
}

fn usable(cpus: &[Cpu]) -> impl Iterator<Item = &Cpu> {
    cpus.iter().filter(|cpu| cpu.access == Access::Allowed)
}

fn consistent(cpus: &[Cpu]) -> bool {
    let ids: BTreeSet<Processor> = cpus.iter().map(|cpu| cpu.processor).collect();
    ids.len() == cpus.len()
        && cpus.iter().all(|a| {
            cpus.iter().all(|b| {
                (a.processor.group, a.core) != (b.processor.group, b.core) || a.class == b.class
            })
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn the_plan_keeps_every_property_of_the_model(cpus in topology()) {
        let got = plan(&Topology::new(cpus.clone()));
        let seats = seats(&got);
        let classes: BTreeSet<u8> = usable(&cpus).map(|cpu| cpu.class).collect();
        let seated: Vec<&Cpu> = seats
            .iter()
            .map(|seat| cpus.iter().find(|cpu| cpu.processor == *seat).unwrap())
            .collect();

        prop_assert!(seated.iter().all(|cpu| cpu.access == Access::Allowed));

        if !consistent(&cpus) {
            prop_assert_eq!(&got, &Plan::LeftToOs(Left::Inconsistent));
        }

        if classes.len() < 2 {
            prop_assert!(seats.is_empty());
        }

        let cores: BTreeSet<(u16, u32)> =
            seated.iter().map(|cpu| (cpu.processor.group, cpu.core)).collect();
        prop_assert_eq!(cores.len(), seats.len());

        if let Some(slowest) = classes.first() {
            prop_assert!(seated.iter().all(|cpu| cpu.class != *slowest));
        }

        if consistent(&cpus) && classes.len() >= 2 {
            let fastest = *classes.last().unwrap();
            let top: BTreeSet<(u16, u32)> = usable(&cpus)
                .filter(|cpu| cpu.class == fastest)
                .map(|cpu| (cpu.processor.group, cpu.core))
                .collect();
            prop_assert_eq!(seats.len(), top.len());
        }

        prop_assert!(seats.windows(2).all(|pair| pair[0] < pair[1]));
        prop_assert!(!matches!(&got, Plan::Seats(seats) if seats.is_empty()));
    }
}
