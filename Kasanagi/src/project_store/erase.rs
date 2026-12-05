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
