// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use documents::{Encoding, Lifted, Span, Window};
use kernel::{AxError, B3Hash};
use storage::{Cas, StorageError};

use super::super::holding::Views;
use super::super::prepared::{Prepared, unavailable};

impl Views {
    pub(in crate::views) fn range_ask(&self, version: B3Hash, range: Span) -> Prepared {
        Prepared::Range {
            city_root: self.city_root.clone(),
            version,
            range,
        }
    }
}

pub(in crate::views) fn range_answer(
    city_root: &Path,
    version: B3Hash,
    range: Span,
) -> wire::Answer {
    match window_of(city_root, &version, range) {
        Ok(window) => wire::Answer::Range(Box::new(wire::RangeAnswer { version, window })),

        Err(_) => unavailable(format!("Range({version})")),
    }
}

fn window_of(city_root: &Path, version: &B3Hash, wanted: Span) -> Result<Window, AxError> {
    let stored = stored(city_root, version, wanted)?;
    documents::cut(stored.encoding, stored.lifted(), wanted)
}

pub(super) struct Stored {
    pub(super) encoding: Encoding,
    at: u64,
    bytes: Vec<u8>,
    size: u64,
}

impl Stored {
    pub(super) fn lifted(&self) -> Lifted<'_> {
        Lifted {
            at: self.at,
            bytes: &self.bytes,
            size: self.size,
        }
    }
}

pub(super) fn stored(city_root: &Path, version: &B3Hash, wanted: Span) -> Result<Stored, AxError> {
    let store = Cas::open(&kernel::layout::CityLayout::new(city_root).cas())
        .map_err(StorageError::into_ax)?;
    let size = store.size(version).map_err(StorageError::into_ax)?;
    let mark = read(&store, version, Span::new(0, size.min(3))?)?;
    let lift = documents::lift(wanted, size);
    Ok(Stored {
        encoding: Encoding::of_mark(&mark),
        at: lift.start(),
        bytes: read(&store, version, lift)?,
        size,
    })
}

pub(super) fn read(store: &Cas, version: &B3Hash, span: Span) -> Result<Vec<u8>, AxError> {
    if span.is_empty() {
        return Ok(Vec::new());
    }
    let closed = kernel::Range::bytes(span.start(), span.end().saturating_sub(1))?;
    store
        .get_range(version, &closed)
        .map_err(StorageError::into_ax)
}

#[cfg(test)]
mod tests {}
