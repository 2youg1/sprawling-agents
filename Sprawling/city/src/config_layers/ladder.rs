// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};

use kernel::layout::CityLayout;
use kernel::{Address, AxCode, AxError, LayeredValue};

use super::ConfigLayer;
use super::refuse::{READ_A_LAYER, too_near};
use crate::building::Building;

macro_rules! rungs {
    ($($rung:ident),+ $(,)?) => {

        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Layer {
            $($rung),+
        }

        impl Layer {

            pub(crate) const ALL: [Layer; [$(Layer::$rung),+].len()] = [$(Layer::$rung),+];
        }
    };
}

rungs!(City, Building, Resident);

impl Layer {
    pub(crate) fn file(self, city_root: &Path, addr: &Address) -> Result<PathBuf, AxError> {
        let layout = CityLayout::new(city_root);
        Ok(match self {
            Layer::City => layout.city_config(),
            Layer::Building => layout.config(Building::of(addr)?.addr()),
            Layer::Resident => layout.config(addr),
        })
    }
}

pub(crate) struct LayerFile {
    path: PathBuf,
    layer: Layer,
}

impl LayerFile {
    pub(crate) fn city(city_root: &Path) -> Self {
        Self {
            path: CityLayout::new(city_root).city_config(),
            layer: Layer::City,
        }
    }

    pub(crate) fn at(city_root: &Path, addr: &Address, requested: Layer) -> Result<Self, AxError> {
        let layer = if requested == Layer::Resident && Building::of(addr)?.addr() == addr {
            Layer::Building
        } else {
            requested
        };
        Ok(Self {
            path: requested.file(city_root, addr)?,
            layer,
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn parse(&self, text: &str) -> Result<ConfigLayer, AxError> {
        let config = ConfigLayer::parse(text)?;
        if let Some(table) = config
            .confined()
            .find(|table| !table.reached_from(self.layer))
        {
            return Err(too_near(table));
        }
        Ok(config)
    }

    pub(crate) fn read(&self) -> Result<ConfigLayer, AxError> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => self.parse(&text).map_err(|err| in_file(&self.path, &err)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(ConfigLayer::default()),
            Err(err) => Err(AxError::failure(
                AxCode::StorageFatal,
                READ_A_LAYER,
                format!("{}: {err}", self.path.display()),
            )
            .with_recovery("fix the file's permissions; a configuration that exists is read")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ladder {
    rungs: Vec<(Layer, ConfigLayer)>,
}

impl Ladder {
    pub(crate) fn read(city_root: &Path, addr: &Address) -> Result<Ladder, AxError> {
        let mut rungs = Vec::with_capacity(Layer::ALL.len());
        for rung in Layer::ALL {
            let file = LayerFile::at(city_root, addr, rung)?;
            if file.layer == rung {
                rungs.push((rung, file.read()?));
            }
        }
        Ok(Ladder { rungs })
    }

    pub(crate) fn resolve<T>(&self, stated: impl Fn(&ConfigLayer) -> Option<T>) -> LayeredValue<T> {
        let tagged = self.tagged(stated);
        LayeredValue {
            city: tagged.city.map(|(held, _)| held),
            building: tagged.building.map(|(held, _)| held),
            resident: tagged.resident.map(|(held, _)| held),
        }
    }

    pub(crate) fn tagged<T>(
        &self,
        stated: impl Fn(&ConfigLayer) -> Option<T>,
    ) -> LayeredValue<(T, Layer)> {
        let mut across = LayeredValue::default();
        for (rung, layer) in &self.rungs {
            let held = stated(layer).map(|value| (value, *rung));
            match rung {
                Layer::City => across.city = held,
                Layer::Building => across.building = held,
                Layer::Resident => across.resident = held,
            }
        }
        across
    }
}

fn in_file(file: &Path, refused: &AxError) -> AxError {
    AxError::failure(
        *refused.code(),
        refused.action(),
        format!("{}: {}", file.display(), refused.subject()),
    )
    .with_nearby(refused.nearby().to_vec())
    .with_recovery(refused.recovery())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests;
