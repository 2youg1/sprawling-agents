// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const GIB: u64 = 1024 * 1024 * 1024;

fn calm() -> ResourceReadings {
    ResourceReadings {
        durable_lag: Duration::from_micros(300),
        commit_floor: Duration::from_micros(200),
        volume: VolumeSpace {
            free_bytes: 400 * GIB,
            total_bytes: 1000 * GIB,
        },
        queued_runs: 0,
        schedule_delay: Duration::from_micros(40),
    }
}

#[test]
fn every_bottleneck_at_once_is_reported_in_declaration_order() {
    let readings = ResourceReadings {
        durable_lag: Duration::from_secs(1),
        volume: VolumeSpace {
            free_bytes: 0,
            total_bytes: 0,
        },
        queued_runs: 1,
        schedule_delay: Duration::from_secs(1),
        ..calm()
    };
    let kinds: Vec<_> = assess(&readings)
        .map(|d| std::mem::discriminant(&d))
        .collect();
    let expected: Vec<_> = [
        Degradation::DiskSlow {
            durable_lag: Duration::ZERO,
            commit_floor: Duration::ZERO,
        },
        Degradation::DiskLow {
            free_bytes: 0,
            floor_bytes: 0,
        },
        Degradation::MemoryTight { queued_runs: 0 },
        Degradation::CpuSaturated {
            schedule_delay: Duration::ZERO,
        },
    ]
    .iter()
    .map(std::mem::discriminant)
    .collect();
    assert_eq!(kinds, expected);
}
