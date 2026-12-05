// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const RECORD: usize = 32;

const CPU_SET_TYPE: u32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuSet {
    pub group: u16,
    pub logical: u8,
    pub core: u8,
    pub cache: u8,
    pub numa: u8,
    pub class: u8,
    pub flags: Flags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags(pub u8);

impl Flags {
    #[must_use]
    pub fn parked(self) -> bool {
        self.0 & 0x1 != 0
    }

    #[must_use]
    pub fn allocated(self) -> bool {
        self.0 & 0x2 != 0
    }

    #[must_use]
    pub fn allocated_to_this_process(self) -> bool {
        self.0 & 0x4 != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed {
    pub offset: usize,
}

pub fn parse(bytes: &[u8]) -> Result<Vec<CpuSet>, Malformed> {
    let mut sets = Vec::new();
    let mut offset = 0usize;
    while offset < bytes.len() {
        let malformed = Malformed { offset };
        let record = offset
            .checked_add(RECORD)
            .and_then(|end| bytes.get(offset..end))
            .ok_or(malformed)?;
        let size = usize::try_from(u32_at(record, 0).ok_or(malformed)?).map_err(|_| malformed)?;
        let next = offset.checked_add(size).ok_or(malformed)?;
        if size < RECORD || next > bytes.len() {
            return Err(malformed);
        }
        if u32_at(record, 4) == Some(CPU_SET_TYPE) {
            sets.push(read(record).ok_or(malformed)?);
        }
        offset = next;
    }
    Ok(sets)
}

fn read(record: &[u8]) -> Option<CpuSet> {
    let group = u16::from_le_bytes(field::<2>(record, 12)?);
    let byte = |at: usize| record.get(at).copied();
    Some(CpuSet {
        group,
        logical: byte(14)?,
        core: byte(15)?,
        cache: byte(16)?,
        numa: byte(17)?,
        class: byte(18)?,
        flags: Flags(byte(19)?),
    })
}

fn u32_at(record: &[u8], at: usize) -> Option<u32> {
    field::<4>(record, at).map(u32::from_le_bytes)
}

fn field<const N: usize>(record: &[u8], at: usize) -> Option<[u8; N]> {
    let end = at.checked_add(N)?;
    record.get(at..end)?.try_into().ok()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    reason = "test code"
)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {

        #[test]
        fn any_bytes_are_walked_without_reading_past_them(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
            match parse(&bytes) {
                Ok(sets) => prop_assert!(sets.len() * RECORD <= bytes.len()),
                Err(Malformed { offset }) => prop_assert!(offset < bytes.len()),
            }
        }
    }
}
