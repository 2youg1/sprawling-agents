// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::TransactionBehavior;

use super::{ProjectStore, StoreError};

impl ProjectStore {
    pub fn erase_local(mut self) -> Result<(), StoreError> {
        self.revoke_trust_for_erase()?;
        self.conn
            .execute_batch("PRAGMA secure_delete = ON; PRAGMA foreign_keys = OFF;")?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let tables: Vec<String> = {
            let mut schema = tx.prepare(
                "SELECT name FROM main.sqlite_schema WHERE type = 'table' AND name NOT GLOB 'sqlite_*'",
            )?;
            schema
                .query_map([], |row| row.get(0))?
                .collect::<Result<_, _>>()?
        };
        for table in &tables {
            let quoted = table.replace('"', "\"\"");
            tx.execute(&format!("DROP TABLE main.\"{quoted}\""), [])?;
        }
        tx.commit()?;
        self.conn.execute_batch("VACUUM")?;
        let (busy, pages): (i64, i64) =
            self.conn
                .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?;
        if busy != 0 || pages > 0 {
            return Err(StoreError::Storage);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::SecretString;

    #[test]
    fn wiping_one_unlocked_project_leaves_its_neighbor_readable() -> Result<(), StoreError> {
        let directory = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
        let a = directory.path().join("a.db");
        let b = directory.path().join("b.db");
        let phrase = SecretString::from("a synthetic wipe fixture");
        let first = ProjectStore::create(&a, &phrase)?;
        let second = ProjectStore::create(&b, &phrase)?;
        let key = second.device();
        first.erase_local()?;
        drop(second);
        assert!(ProjectStore::open(&a, &phrase).is_err());
        assert_eq!(ProjectStore::open(&b, &phrase)?.device(), key);
        Ok(())
    }
}
