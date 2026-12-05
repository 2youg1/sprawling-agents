// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn layout() -> CityLayout {
    CityLayout::new(Path::new("/city"))
}

fn addr(raw: &str) -> Address {
    Address::parse(raw).unwrap()
}

#[test]
fn every_kind_of_file_has_a_path_of_its_own_inside_the_city() {
    let city = layout();
    let building = addr("lab");
    let room = addr("lab/refactor");
    let paths = [
        city.ledger(),
        city.snapshot(),
        city.cas(),
        city.library(),
        city.city_config(),
        city.city_filters(),
        city.guide(),
        city.devices(),
        city.playback_exports(),
        city.config(&building),
        city.filters(&building),
        city.building_skills(&building),
        city.archive(&building),
        city.job(&room),
        city.handoff(&room),
        city.urbanite(&room),
    ];
    let distinct: std::collections::BTreeSet<&PathBuf> = paths.iter().collect();
    assert_eq!(distinct.len(), paths.len(), "{paths:?}");
    for path in &paths {
        assert!(
            path.starts_with(city.root()) && path != city.root(),
            "{path:?} is not inside the city"
        );
    }
}
