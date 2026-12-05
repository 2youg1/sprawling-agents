// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Address, B3Hash, EventRecord, RunId};

use super::holding::Views;

pub(super) type SkillPins = BTreeMap<(String, B3Hash), Vec<RunId>>;

impl Views {
    pub(super) fn fold_skill_pins(&mut self, record: &EventRecord) {
        let Ok(started) = record.data().read::<kernel::event::record::RunStarted>() else {
            return;
        };
        for pin in started.skills {
            let runs = self.skill_pins.entry((pin.name, pin.hash)).or_default();
            if !runs.contains(&record.run()) {
                runs.push(record.run());
            }
        }
    }
}

pub(super) fn skills_answer(
    city_root: &Path,
    building: &Address,
    pins: &SkillPins,
) -> Option<wire::SkillsAnswer> {
    let home = crate::home::Home::detect().ok()?;
    let store = kernel::layout::CityLayout::new(city_root).cas();
    let cas = storage::Cas::open(&store).ok()?;
    let read = |digest: &B3Hash| cas.get(digest).map_err(storage::StorageError::into_ax);
    let shelves = city::Library::scan(city_root, Some(building), home.path(), &read).ok()?;

    let rules = city::load(city_root, building).ok()?;
    let admitted: Vec<String> = rules.reading_room().to_vec();
    let skills = shelves
        .all()
        .into_iter()
        .map(|holding| wire::SkillLine {
            name: holding.name.clone(),
            section: holding.section.clone(),
            shelf: shelf_of(&holding.shelf),
            disclosure: holding.disclosure.clone(),
            hash: holding.hash,
            admitted: admitted.iter().any(|name| name == &holding.name),
            pinned_by: pinned_by(pins, &holding.name, &holding.hash),
        })
        .collect();
    Some(wire::SkillsAnswer {
        building: building.clone(),
        skills,
        missing: shelves.missing(&admitted),
        external_shelves: city::stated_skill_shelves(city_root).ok()?,
    })
}

fn pinned_by(pins: &SkillPins, name: &str, hash: &B3Hash) -> Vec<RunId> {
    pins.get(&(name.to_owned(), *hash))
        .cloned()
        .unwrap_or_default()
}

pub(super) fn shelf_of(shelf: &city::Shelf) -> wire::SkillShelf {
    match shelf {
        city::Shelf::Library => wire::SkillShelf::Library,
        city::Shelf::Building(addr) => wire::SkillShelf::Building(addr.clone()),
        city::Shelf::External { index, path } => wire::SkillShelf::External {
            index: *index,
            path: path.clone(),
        },
    }
}
