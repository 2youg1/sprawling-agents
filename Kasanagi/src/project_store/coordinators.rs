// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use super::{ProjectStore, StoreError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoordinatorSlot {
    First,
    Second,
}

impl CoordinatorSlot {
    fn number(self) -> u8 {
        match self {
            Self::First => 1,
            Self::Second => 2,
        }
    }
}

pub type CoordinatorPrograms = [String; 3];

pub(super) fn has_setups(db: &Connection) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='local_coordinators')",
        [], |row| row.get(0),
    )
}

impl ProjectStore {
    pub fn coordinator_setup(
        &self,
        slot: CoordinatorSlot,
    ) -> Result<Option<CoordinatorPrograms>, StoreError> {
        self.check_local_member()?;
        if !has_setups(&self.conn)? {
            return Ok(None);
        }
        Ok(self
            .conn
            .query_row(
                "SELECT coordinator, designer, worker FROM local_coordinators
            WHERE device=?1 AND slot=?2",
                params![self.device().as_bytes(), slot.number()],
                |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]),
            )
            .optional()?)
    }

    pub fn set_coordinator_setup(
        &mut self,
        slot: CoordinatorSlot,
        programs: &CoordinatorPrograms,
    ) -> Result<(), StoreError> {
        self.check_local_member()?;
        self.require_current_authority()?;
        if programs
            .iter()
            .any(|p| !Path::new(p).is_absolute() || p.len() > 4096 || p.contains(char::is_control))
        {
            return Err(StoreError::InvalidPrograms);
        }
        let device = self.device();
        let tx = self.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS local_coordinators (
            device BLOB NOT NULL, slot INTEGER NOT NULL CHECK(slot IN (1,2)),
            coordinator TEXT NOT NULL, designer TEXT NOT NULL, worker TEXT NOT NULL,
            PRIMARY KEY (device, slot)) STRICT",
        )?;
        tx.execute(
            "INSERT INTO local_coordinators VALUES (?1,?2,?3,?4,?5)
            ON CONFLICT(device,slot) DO UPDATE SET coordinator=excluded.coordinator,
            designer=excluded.designer, worker=excluded.worker",
            params![
                device.as_bytes(),
                slot.number(),
                programs[0],
                programs[1],
                programs[2]
            ],
        )?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_store::BackupNotes;
    use secrecy::SecretString;

    #[test]
    fn setups_belong_to_the_local_device_and_stay_out_of_personal_backups() -> Result<(), StoreError>
    {
        let temp = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
        let phrase = SecretString::from("synthetic local test passphrase");
        let mut store = ProjectStore::create(&temp.path().join("project"), &phrase)?;
        let programs = ["coordinator", "designer", "worker"]
            .map(|name| temp.path().join(name).to_string_lossy().into_owned());
        store.set_coordinator_setup(CoordinatorSlot::First, &programs)?;
        assert_eq!(
            store.coordinator_setup(CoordinatorSlot::First)?,
            Some(programs)
        );
        assert_eq!(store.coordinator_setup(CoordinatorSlot::Second)?, None);
        let backup = temp.path().join("backup");
        store.export_backup(&backup, &phrase, BackupNotes::Include)?;
        let restored =
            ProjectStore::restore_backup(&backup, &temp.path().join("copy"), &phrase, &phrase)?;
        assert_eq!(restored.coordinator_setup(CoordinatorSlot::First)?, None);
        Ok(())
    }
}
