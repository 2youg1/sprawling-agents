// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{Address, AxCode, AxError, RESERVED_PREFIX};

use crate::building::BuildingTemplate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Empty,

    Work {
        adoptable: Vec<Address>,

        loose: usize,
    },

    AlreadyACity,
}

#[must_use]
pub fn survey(entries: &[(String, bool)], has_history: bool) -> Standing {
    if has_history {
        return Standing::AlreadyACity;
    }
    if entries.is_empty() {
        return Standing::Empty;
    }
    let mut adoptable = Vec::new();
    let mut loose: usize = 0;
    for (name, is_dir) in entries {
        match is_dir
            .then(|| crate::building::names_a_building(name))
            .flatten()
        {
            Some(addr) => adoptable.push(addr),
            None => loose = loose.saturating_add(1),
        }
    }
    adoptable.sort_by(|left, right| left.as_str().cmp(right.as_str()));
    Standing::Work { adoptable, loose }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityPlan {
    dirs: Vec<Address>,

    hall: (Address, BuildingTemplate),

    first: Option<(Address, BuildingTemplate)>,
}

impl CityPlan {
    pub fn new(first: Option<(&str, &str)>) -> Result<CityPlan, AxError> {
        let hall_addr = Address::parse(kernel::consts_policy::HALL_BUILDING)?;
        let mut dirs = vec![Address::parse(RESERVED_PREFIX)?, hall_addr.clone()];
        let hall = (hall_addr, BuildingTemplate::Hall);
        let first = match first {
            None => None,
            Some((name, template)) => {
                let addr = Address::parse(name)?;
                if addr.is_reserved() {
                    return Err(AxError::failure(
                        AxCode::InvalidArgs,
                        "raise the first building",
                        name.to_owned(),
                    )
                    .with_recovery(
                        "protected metadata names the city's own directories \
                         (`.sprawling`, `.git`); choose another name",
                    ));
                }
                if addr.as_str().contains('/') {
                    return Err(AxError::failure(
                        AxCode::InvalidArgs,
                        "raise the first building",
                        name.to_owned(),
                    )
                    .with_recovery("name a building, not a room inside one"));
                }
                let template = BuildingTemplate::parse(template)?;
                dirs.push(addr.clone());
                Some((addr, template))
            }
        };
        Ok(CityPlan { dirs, hall, first })
    }

    #[must_use]
    pub fn dirs(&self) -> &[Address] {
        &self.dirs
    }

    #[must_use]
    pub fn hall(&self) -> &(Address, BuildingTemplate) {
        &self.hall
    }

    #[must_use]
    pub fn first(&self) -> Option<&(Address, BuildingTemplate)> {
        self.first.as_ref()
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn one_instruction_plans_a_city_with_somewhere_to_work_in_it() {
        let plan = CityPlan::new(Some(("lab", "minimal"))).unwrap();
        assert_eq!(plan.dirs()[0].as_str(), RESERVED_PREFIX);
        assert_eq!(
            plan.dirs()[1].as_str(),
            kernel::consts_policy::HALL_BUILDING
        );
        assert_eq!(plan.dirs()[2].as_str(), "lab");
        assert_eq!(plan.hall().1, BuildingTemplate::Hall);
        let (first, _) = plan.first().unwrap();
        assert_eq!(first.as_str(), "lab");
    }
}
