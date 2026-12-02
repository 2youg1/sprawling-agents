// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::params;

use super::{GroupError, GroupNote, note_wire::decode_note};
use crate::identity::ProjectPublicKey;
use crate::project_store::{PageRef, ProjectStore};
use crate::publication::RequestKey;

impl ProjectStore {
    pub fn cached_page_notes(
        &self,
        page: PageRef,
        limit: u16,
    ) -> Result<Vec<GroupNote>, GroupError> {
        let Some(group) = self.group_for_page(page)? else {
            return Ok(Vec::new());
        };
        let mut statement = self.cache_connection()?.prepare(
            "SELECT n.author, n.request, n.body FROM group_inbox_pages AS p
             JOIN group_inbox AS n USING (group_id, author, request)
             WHERE p.page=?1 AND p.group_id=?2 ORDER BY p.rowid DESC LIMIT ?3",
        )?;
        let mut rows = statement.query(params![
            page.page_id().0.to_be_bytes(),
            group.id,
            limit.min(100)
        ])?;
        let mut notes = Vec::new();
        while let Some(row) = rows.next()? {
            let key = ProjectPublicKey::from_stored_bytes(group.project, row.get(0)?);
            let request = RequestKey(u128::from_be_bytes(row.get(1)?));
            let payload: Vec<u8> = row.get(2)?;
            let (note, _) = decode_note(group.project, key, request, &payload)?;
            notes.push(note);
        }
        notes.reverse();
        Ok(notes)
    }
}
