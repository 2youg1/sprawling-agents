// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::path::Path;

use secrecy::SecretString;

use super::*;
use crate::project_store::{LocalProjectTrust, PendingEnrollment};

fn join(
    owner: &mut ProjectStore,
    path: &Path,
    secret: &SecretString,
) -> Result<ProjectStore, StoreError> {
    let invitation = owner.issue_invitation(PublicationTime(1), PublicationTime(20))?;
    let mut enrollment = PendingEnrollment::prepare(
        &invitation,
        &owner.device().fingerprint(),
        PublicationTime(2),
    )?;
    let admission = owner.accept_enrollment(
        enrollment.request_card(),
        &enrollment.fingerprint(),
        PublicationTime(3),
    )?;
    enrollment.complete(path, secret, &admission, PublicationTime(4))
}

#[test]
fn membership_roster_requires_review_for_new_peer_and_rejects_earlier_signed_generation()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let secret = SecretString::from("synthetic test phrase");
    let owner_path = directory.path().join("owner.db");
    let first_path = directory.path().join("first.db");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("trust"))?;
    let mut owner = ProjectStore::create_with_trust(&owner_path, &secret, &trust)?;
    let mut first = join(&mut owner, &first_path, &secret)?;
    first.establish_trust(&trust)?;
    let second = join(&mut owner, &directory.path().join("second.db"), &secret)?;
    let keys = [owner.device(), first.device(), second.device()];
    assert!(!first.verified_members()?.contains(&second.device()));

    let (mut previous, old_question) = first.prepare_membership_roster(PublicationTime(8))?;
    let old_card = owner.answer_membership_roster(&old_question, PublicationTime(9))?;
    let (mut pending, question) = first.prepare_membership_roster(PublicationTime(10))?;
    let current = owner.answer_membership_roster(&question, PublicationTime(11))?;
    assert!(matches!(
        pending.review(&old_card, PublicationTime(12)),
        Err(RosterError::InvalidCard)
    ));
    let review = pending.review(&current, PublicationTime(12))?;
    assert_eq!(review.owner(), owner.device());
    assert_eq!(review.members(), &keys.into_iter().collect());
    assert!(!first.verified_members()?.contains(&second.device()));
    first.apply_membership_roster(review, PublicationTime(13))?;
    assert_eq!(first.verified_members()?, keys.into_iter().collect());
    assert!(matches!(
        pending.review(&current, PublicationTime(13)),
        Err(RosterError::Expired)
    ));
    let plan = first.create_plan("Reviewed Project members")?;
    let page = first.create_page(plan.id, "Shared page", keys.into_iter().collect())?;

    owner.remove_member(second.device())?;
    let (mut after, question) = first.prepare_membership_roster(PublicationTime(14))?;
    let updated = owner.answer_membership_roster(&question, PublicationTime(15))?;
    first.apply_membership_roster(
        after.review(&updated, PublicationTime(16))?,
        PublicationTime(17),
    )?;
    assert_eq!(
        first.page_readers(page.id)?,
        [owner.device(), first.device()].into_iter().collect()
    );
    let old_review = previous.review(&old_card, PublicationTime(18))?;
    assert!(matches!(
        first.apply_membership_roster(old_review, PublicationTime(19)),
        Err(RosterError::Stale)
    ));
    assert!(!first.verified_members()?.contains(&second.device()));

    let (_, question) = first.prepare_membership_roster(PublicationTime(20))?;
    drop(owner);
    let mut owner_cache = ProjectStore::open(&owner_path, &secret)?;
    assert!(matches!(
        owner_cache.answer_membership_roster(&question, PublicationTime(21)),
        Err(RosterError::Store(StoreError::AuthorityRequired))
    ));
    drop(first);
    let reopened = ProjectStore::open_with_trust(&first_path, &secret, &trust)?;
    assert!(!reopened.verified_members()?.contains(&second.device()));
    Ok(())
}
