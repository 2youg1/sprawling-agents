// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use openmls::prelude::{
    BasicCredential, Ciphersuite, CredentialWithKey, KeyPackage, LeafNodeParameters, MlsGroup,
    MlsGroupCreateConfig, MlsGroupJoinConfig, MlsGroupStateError, MlsMessageBodyIn, MlsMessageIn,
    OpenMlsProvider, ProcessMessageError, ProcessedMessage, ProcessedMessageContent,
    ProtocolMessage, RatchetTreeIn, StagedWelcome, ValidationError, WelcomeError, WireFormat,
    tls_codec::Deserialize,
};
use openmls_libcrux_crypto::Provider;
use openmls_memory_storage::MemoryStorageError;

mod support;
use support::TestSigner;

const RFC_9420_SUITE: u16 = 0x0001;

fn ciphersuite() -> Ciphersuite {
    Ciphersuite::try_from(RFC_9420_SUITE).expect("OpenMLS supports the registered ciphersuite")
}

struct ProjectDevice {
    provider: Provider,
    signer: TestSigner,
    credential: CredentialWithKey,
}

impl ProjectDevice {
    fn new(credential: &[u8]) -> Self {
        let provider = Provider::new().expect("initialize the libcrux provider");
        let signer = TestSigner::new().expect("generate device key");
        let credential = CredentialWithKey {
            credential: BasicCredential::new(credential.to_vec()).into(),
            signature_key: signer.to_public_vec().into(),
        };
        Self {
            provider,
            signer,
            credential,
        }
    }

    fn create_group(&self, added_readers: &[&Self]) -> (MlsGroup, Vec<u8>) {
        let suite = ciphersuite();
        let mut group = MlsGroup::new(
            &self.provider,
            &self.signer,
            &MlsGroupCreateConfig::builder().ciphersuite(suite).build(),
            self.credential.clone(),
        )
        .expect("create reader group");
        let packages: Vec<_> = added_readers
            .iter()
            .map(|reader| {
                KeyPackage::builder()
                    .build(
                        suite,
                        &reader.provider,
                        &reader.signer,
                        reader.credential.clone(),
                    )
                    .expect("create reader key package")
                    .key_package()
                    .clone()
            })
            .collect();
        let (_, welcome, _) = group
            .add_members(&self.provider, &self.signer, &packages)
            .expect("add the designated readers");
        group
            .merge_pending_commit(&self.provider)
            .expect("apply reader commit");
        (group, welcome.to_bytes().expect("encode Welcome"))
    }

    fn stage_join(
        &self,
        welcome_bytes: &[u8],
        ratchet_tree: RatchetTreeIn,
    ) -> Result<StagedWelcome, WelcomeError<MemoryStorageError>> {
        let MlsMessageBodyIn::Welcome(welcome) = MlsMessageIn::tls_deserialize_exact(welcome_bytes)
            .expect("decode serialized Welcome")
            .extract()
        else {
            panic!("reader group must issue a Welcome");
        };
        StagedWelcome::new_from_welcome(
            &self.provider,
            &MlsGroupJoinConfig::default(),
            welcome,
            Some(ratchet_tree),
        )
    }

    fn join(&self, creator_group: &MlsGroup, welcome_bytes: &[u8]) -> MlsGroup {
        self.stage_join(welcome_bytes, creator_group.export_ratchet_tree().into())
            .expect("match reader key package")
            .into_group(&self.provider)
            .expect("join reader group")
    }

    fn send(&self, group: &mut MlsGroup, plaintext: &[u8]) -> Vec<u8> {
        let encoded = group
            .create_message(&self.provider, &self.signer, plaintext)
            .expect("seal the message for current readers")
            .to_bytes()
            .expect("encode MLS ciphertext");
        assert_eq!(protocol(&encoded).wire_format(), WireFormat::PrivateMessage);
        encoded
    }

    fn receive(
        &self,
        group: &mut MlsGroup,
        encoded: &[u8],
    ) -> Result<ProcessedMessage, ProcessMessageError<MemoryStorageError>> {
        group.process_message(&self.provider, protocol(encoded))
    }

    fn remove(&self, group: &mut MlsGroup, removed_group: &MlsGroup) -> Vec<u8> {
        let (message, welcome, _) = group
            .remove_members(
                &self.provider,
                &self.signer,
                &[removed_group.own_leaf_index()],
            )
            .expect("commit reader removal");
        assert!(welcome.is_none());
        group
            .merge_pending_commit(&self.provider)
            .expect("apply the removal commit at sender");
        message.to_bytes().expect("encode removal commit")
    }

    fn apply_commit(&self, group: &mut MlsGroup, encoded: &[u8]) {
        let ProcessedMessageContent::StagedCommitMessage(commit) = self
            .receive(group, encoded)
            .expect("authenticate the membership commit")
            .into_content()
        else {
            panic!("expected a staged membership commit");
        };
        group
            .merge_staged_commit(&self.provider, *commit)
            .expect("apply authenticated membership commit");
    }

    fn update(&self, group: &mut MlsGroup) -> Vec<u8> {
        let update = group
            .self_update(&self.provider, &self.signer, LeafNodeParameters::default())
            .expect("produce a signed epoch update");
        group
            .merge_pending_commit(&self.provider)
            .expect("apply the epoch update at sender");
        update
            .into_commit()
            .to_bytes()
            .expect("encode the signed update")
    }
}

fn protocol(encoded: &[u8]) -> ProtocolMessage {
    MlsMessageIn::tls_deserialize_exact(encoded)
        .expect("decode serialized MLS message")
        .try_into_protocol_message()
        .expect("extract MLS protocol message")
}

fn assert_read(reader: &ProjectDevice, group: &mut MlsGroup, encoded: &[u8], plaintext: &[u8]) {
    let ProcessedMessageContent::ApplicationMessage(message) = reader
        .receive(group, encoded)
        .expect("authorized reader decrypts and validates the message")
        .into_content()
    else {
        panic!("expected application content");
    };
    assert_eq!(message.into_bytes(), plaintext);
}

#[test]
fn reader_sets_and_removal_are_project_scoped() {
    let alice = ProjectDevice::new(b"alpha-01");
    let bob = ProjectDevice::new(b"alpha-02");
    let carol = ProjectDevice::new(b"alpha-03");
    let other_alice = ProjectDevice::new(b"beta-01");
    let other_carol = ProjectDevice::new(b"beta-03");
    assert_ne!(
        alice.credential.signature_key,
        other_alice.credential.signature_key
    );
    assert_ne!(
        carol.credential.signature_key,
        other_carol.credential.signature_key
    );

    let (mut all, all_welcome) = alice.create_group(&[&bob, &carol]);
    let mut bob_all = bob.join(&all, &all_welcome);
    let mut carol_all = carol.join(&all, &all_welcome);
    let (mut limited, limited_welcome) = alice.create_group(&[&bob]);
    let mut bob_limited = bob.join(&limited, &limited_welcome);
    let (mut other, other_welcome) = other_alice.create_group(&[&other_carol]);
    let mut carol_other = other_carol.join(&other, &other_welcome);
    assert_ne!(all.group_id(), limited.group_id());
    assert_ne!(all.group_id(), other.group_id());

    let all_note = b"synthetic note for all three readers";
    let all_ciphertext = alice.send(&mut all, all_note);
    assert_read(&bob, &mut bob_all, &all_ciphertext, all_note);
    assert_read(&carol, &mut carol_all, &all_ciphertext, all_note);

    let limited_note = b"synthetic note for two readers";
    let limited_ciphertext = alice.send(&mut limited, limited_note);
    assert_read(&bob, &mut bob_limited, &limited_ciphertext, limited_note);
    assert!(matches!(
        carol.stage_join(&limited_welcome, limited.export_ratchet_tree().into()),
        Err(WelcomeError::NoMatchingKeyPackage)
    ));
    assert!(matches!(
        carol.receive(&mut carol_all, &limited_ciphertext),
        Err(ProcessMessageError::ValidationError(
            ValidationError::WrongGroupId
        ))
    ));
    assert!(matches!(
        other_carol.receive(&mut carol_other, &limited_ciphertext),
        Err(ProcessMessageError::ValidationError(
            ValidationError::WrongGroupId
        ))
    ));

    let prior_epoch = all.epoch();
    let removal = alice.remove(&mut all, &carol_all);
    bob.apply_commit(&mut bob_all, &removal);
    assert!(all.epoch() > prior_epoch);
    assert_eq!(all.epoch(), bob_all.epoch());
    assert_eq!(carol_all.epoch(), prior_epoch);
    assert_eq!(all.members().count(), 2);

    let next_note = b"synthetic note after removal";
    let next_ciphertext = alice.send(&mut all, next_note);
    assert_read(&bob, &mut bob_all, &next_ciphertext, next_note);
    assert!(matches!(
        carol.receive(&mut carol_all, &next_ciphertext),
        Err(ProcessMessageError::ValidationError(
            ValidationError::WrongEpoch
        ))
    ));
    carol.apply_commit(&mut carol_all, &removal);
    assert!(!carol_all.is_active());
    assert!(matches!(
        carol.receive(&mut carol_all, &next_ciphertext),
        Err(ProcessMessageError::GroupStateError(
            MlsGroupStateError::UseAfterEviction
        ))
    ));

    let other_note = b"synthetic note in the second project";
    let other_ciphertext = other_alice.send(&mut other, other_note);
    assert_read(
        &other_carol,
        &mut carol_other,
        &other_ciphertext,
        other_note,
    );
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RecoveryBlocked {
    MissingCheckpoint,
    WrongGroup,
    WrongWitness,
    StaleRecovery,
}

fn with_current_checkpoint<T>(
    recovered: &mut MlsGroup,
    checkpoint: Option<&MlsGroup>,
    verified_witness_key: &[u8],
    disclose: impl FnOnce(&mut MlsGroup) -> T,
) -> Result<T, RecoveryBlocked> {
    let witness = checkpoint.ok_or(RecoveryBlocked::MissingCheckpoint)?;
    if witness.group_id() != recovered.group_id() {
        return Err(RecoveryBlocked::WrongGroup);
    }
    let witness_owns_leaf = witness.members().any(|member| {
        member.index == witness.own_leaf_index() && member.signature_key == verified_witness_key
    });
    if !witness.is_active()
        || !witness_owns_leaf
        || witness.own_leaf_index() == recovered.own_leaf_index()
    {
        return Err(RecoveryBlocked::WrongWitness);
    }
    if !recovered.is_active()
        || recovered.epoch() != witness.epoch()
        || recovered.epoch_authenticator().as_slice() != witness.epoch_authenticator().as_slice()
    {
        return Err(RecoveryBlocked::StaleRecovery);
    }
    Ok(disclose(recovered))
}

#[test]
fn recovering_a_signed_old_chain_requires_an_independent_current_checkpoint() {
    let alice = ProjectDevice::new(b"recovery-01");
    let bob = ProjectDevice::new(b"recovery-02");
    let carol = ProjectDevice::new(b"recovery-03");
    let (mut all, welcome) = alice.create_group(&[&bob, &carol]);
    let welcome_tree = all.export_ratchet_tree().into();
    let archived_storage = carol
        .provider
        .storage()
        .values
        .read()
        .expect("read recovery snapshot")
        .clone();
    let mut bob_all = bob.join(&all, &welcome);
    let mut carol_all = carol.join(&all, &welcome);
    let verified_witness_key = bob.signer.to_public_vec();

    let first_update = alice.update(&mut all);
    bob.apply_commit(&mut bob_all, &first_update);
    carol.apply_commit(&mut carol_all, &first_update);
    let second_update = bob.update(&mut bob_all);
    alice.apply_commit(&mut all, &second_update);
    carol.apply_commit(&mut carol_all, &second_update);
    let current_note = b"synthetic note from a current member";
    let current_ciphertext = with_current_checkpoint(
        &mut carol_all,
        Some(&bob_all),
        &verified_witness_key,
        |group| carol.send(group, current_note),
    )
    .expect("a current member can publish");
    assert_read(&bob, &mut bob_all, &current_ciphertext, current_note);

    let prior_note = b"synthetic note obtained before removal";
    let prior_ciphertext = alice.send(&mut all, prior_note);
    assert_read(&carol, &mut carol_all, &prior_ciphertext, prior_note);
    let removal = alice.remove(&mut all, &carol_all);
    bob.apply_commit(&mut bob_all, &removal);
    assert_eq!(
        bob_all.epoch_authenticator().as_slice(),
        all.epoch_authenticator().as_slice()
    );

    let recovered_device = ProjectDevice {
        provider: Provider::new().expect("initialize the libcrux provider"),
        ..carol
    };
    *recovered_device
        .provider
        .storage()
        .values
        .write()
        .expect("restore device snapshot") = archived_storage;
    let mut recovered = recovered_device
        .stage_join(&welcome, welcome_tree)
        .expect("authenticate archived Welcome")
        .into_group(&recovered_device.provider)
        .expect("restore the group from the archive");
    recovered_device.apply_commit(&mut recovered, &first_update);
    recovered_device.apply_commit(&mut recovered, &second_update);
    assert_eq!(recovered.epoch(), carol_all.epoch());
    assert_eq!(
        recovered.epoch_authenticator().as_slice(),
        carol_all.epoch_authenticator().as_slice()
    );
    assert_read(
        &recovered_device,
        &mut recovered,
        &prior_ciphertext,
        prior_note,
    );
    assert!(bob_all.epoch() > recovered.epoch());
    assert!(bob_all.epoch_authenticator().as_slice() != recovered.epoch_authenticator().as_slice());

    let new_note = b"synthetic disclosure from the recovered device";
    let (unrelated, _) = bob.create_group(&[&alice]);
    for (current, expected) in [
        (None, RecoveryBlocked::MissingCheckpoint),
        (Some(&unrelated), RecoveryBlocked::WrongGroup),
        (Some(&all), RecoveryBlocked::WrongWitness),
        (Some(&bob_all), RecoveryBlocked::StaleRecovery),
    ] {
        assert_eq!(
            with_current_checkpoint(&mut recovered, current, &verified_witness_key, |group| {
                recovered_device.send(group, new_note)
            }),
            Err(expected)
        );
        assert_eq!(
            with_current_checkpoint(&mut recovered, current, &verified_witness_key, |_| {
                bob_all
                    .export_secret(
                        bob.provider.crypto(),
                        "kasanagi probe",
                        b"synthetic key request",
                        32,
                    )
                    .expect("the current member can derive a current epoch secret")
            }),
            Err(expected)
        );
    }
}
