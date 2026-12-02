// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fmt;

use aws_lc_rs::rand;
use aws_lc_rs::signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey};

const PROJECT_ID_BYTES: usize = 32;
const VERIFICATION_KEY_BYTES: usize = 32;
const SIGNATURE_BYTES: usize = 64;
const PUBLISH_INTENT_DOMAIN: &[u8] = b"kasanagi:publish-intent:v1\0";
const AGENT_CAPABILITY_DOMAIN: &[u8] = b"kasanagi:agent-capability:v1\0";
const DEVICE_FINGERPRINT_DOMAIN: &[u8] = b"kasanagi:device-fingerprint:v1\0";
const ENROLLMENT_DOMAIN: &[u8] = b"kasanagi:enrollment:v1\0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityError {
    ProjectIdGeneration,
    DeviceKeyGeneration,
    PublishSigning,
    CapabilitySigning,
    EnrollmentSigning,
    MlsSigning,
}

impl fmt::Display for IdentityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ProjectIdGeneration => "Project identifier generation failed",
            Self::DeviceKeyGeneration => "Project device key generation failed",
            Self::PublishSigning => "Publication intent signing failed",
            Self::CapabilitySigning => "Agent capability signing failed",
            Self::EnrollmentSigning => "Project membership proof signing failed",
            Self::MlsSigning => "MLS device signing failed",
        })
    }
}

impl std::error::Error for IdentityError {}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectId([u8; PROJECT_ID_BYTES]);

impl ProjectId {
    pub(crate) fn generate() -> Result<Self, IdentityError> {
        let mut id = [0; PROJECT_ID_BYTES];
        rand::fill(&mut id).map_err(|_| IdentityError::ProjectIdGeneration)?;
        Ok(Self(id))
    }

    pub(crate) fn from_stored_bytes(bytes: [u8; PROJECT_ID_BYTES]) -> Self {
        Self(bytes)
    }

    pub(crate) fn as_bytes(&self) -> &[u8; PROJECT_ID_BYTES] {
        &self.0
    }
}

impl fmt::Debug for ProjectId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ProjectId(..)")
    }
}

pub struct ProjectDeviceKey {
    public_key: ProjectPublicKey,
    key: Ed25519KeyPair,
}

impl ProjectDeviceKey {
    pub fn generate(project: ProjectId) -> Result<Self, IdentityError> {
        let key = Ed25519KeyPair::generate().map_err(|_| IdentityError::DeviceKeyGeneration)?;
        Self::with_key(project, key)
    }

    pub(crate) fn from_stored_seed(
        project: ProjectId,
        seed: &[u8; 32],
    ) -> Result<Self, IdentityError> {
        let key = Ed25519KeyPair::from_seed_unchecked(seed)
            .map_err(|_| IdentityError::DeviceKeyGeneration)?;
        Self::with_key(project, key)
    }

    fn with_key(project: ProjectId, key: Ed25519KeyPair) -> Result<Self, IdentityError> {
        let bytes = key
            .public_key()
            .as_ref()
            .try_into()
            .map_err(|_| IdentityError::DeviceKeyGeneration)?;
        Ok(Self {
            public_key: ProjectPublicKey { project, bytes },
            key,
        })
    }

    #[must_use]
    pub fn public_key(&self) -> ProjectPublicKey {
        self.public_key
    }

    pub(crate) fn sign_publish_intent(
        &self,
        bytes: &[u8],
    ) -> Result<PublishSignature, IdentityError> {
        let signature = self
            .key
            .try_sign(&publish_intent(self.public_key.project, bytes))
            .map_err(|_| IdentityError::PublishSigning)?;
        let bytes = signature
            .as_ref()
            .try_into()
            .map_err(|_| IdentityError::PublishSigning)?;
        Ok(PublishSignature(bytes))
    }

    pub(crate) fn sign_mls(&self, payload: &[u8]) -> Result<Vec<u8>, IdentityError> {
        let signature = self
            .key
            .try_sign(payload)
            .map_err(|_| IdentityError::MlsSigning)?;
        Ok(signature.as_ref().to_vec())
    }

    pub(crate) fn sign_enrollment(&self, bytes: &[u8]) -> Result<Vec<u8>, IdentityError> {
        let framed = [ENROLLMENT_DOMAIN, self.public_key.project.as_bytes(), bytes].concat();
        let signature = self
            .key
            .try_sign(&framed)
            .map_err(|_| IdentityError::EnrollmentSigning)?;
        Ok(signature.as_ref().to_vec())
    }

    pub(crate) fn sign_agent_capability(
        &self,
        bytes: &[u8],
    ) -> Result<[u8; SIGNATURE_BYTES], IdentityError> {
        let payload = [
            AGENT_CAPABILITY_DOMAIN,
            self.public_key.project.as_bytes(),
            bytes,
        ]
        .concat();
        let signature = self
            .key
            .try_sign(&payload)
            .map_err(|_| IdentityError::CapabilitySigning)?;
        signature
            .as_ref()
            .try_into()
            .map_err(|_| IdentityError::CapabilitySigning)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectPublicKey {
    project: ProjectId,
    bytes: [u8; VERIFICATION_KEY_BYTES],
}

impl ProjectPublicKey {
    pub(crate) fn verify_enrollment(&self, bytes: &[u8], signature: &[u8]) -> bool {
        let framed = [ENROLLMENT_DOMAIN, self.project.as_bytes(), bytes].concat();
        UnparsedPublicKey::new(&ED25519, self.bytes)
            .verify(&framed, signature)
            .is_ok()
    }
    pub(crate) fn from_stored_bytes(
        project: ProjectId,
        bytes: [u8; VERIFICATION_KEY_BYTES],
    ) -> Self {
        Self { project, bytes }
    }

    #[must_use]
    pub fn fingerprint(&self) -> String {
        let mut hash = blake3::Hasher::new();
        hash.update(DEVICE_FINGERPRINT_DOMAIN);
        hash.update(&self.project.0);
        hash.update(self.as_bytes());
        hash.finalize().to_hex().to_string()
    }

    pub(crate) fn project(&self) -> ProjectId {
        self.project
    }

    pub(crate) fn as_bytes(&self) -> &[u8; VERIFICATION_KEY_BYTES] {
        &self.bytes
    }

    pub(crate) fn verify_publish_intent(
        &self,
        project: ProjectId,
        bytes: &[u8],
        signature: &PublishSignature,
    ) -> bool {
        self.project() == project
            && UnparsedPublicKey::new(&ED25519, self.bytes)
                .verify(&publish_intent(project, bytes), &signature.0)
                .is_ok()
    }

    pub(crate) fn verify_agent_capability(&self, bytes: &[u8], signature: &[u8]) -> bool {
        let payload = [AGENT_CAPABILITY_DOMAIN, self.project.as_bytes(), bytes].concat();
        UnparsedPublicKey::new(&ED25519, self.bytes)
            .verify(&payload, signature)
            .is_ok()
    }
}

impl fmt::Debug for ProjectPublicKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ProjectPublicKey(..)")
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct PublishSignature([u8; SIGNATURE_BYTES]);

fn publish_intent(project: ProjectId, bytes: &[u8]) -> Vec<u8> {
    [PUBLISH_INTENT_DOMAIN, &project.0, bytes].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_text_preserves_project_and_device_boundaries() -> Result<(), IdentityError> {
        let project = ProjectId::generate()?;
        let other_project = ProjectId::generate()?;
        let original = ProjectDeviceKey::generate(project)?;
        let replacement = ProjectDeviceKey::generate(project)?;
        let elsewhere = ProjectDeviceKey::generate(other_project)?;
        let original_key = original.public_key();
        let replacement_key = replacement.public_key();
        let elsewhere_key = elsewhere.public_key();
        assert_ne!(project, other_project);
        assert!(original_key.as_bytes() != replacement_key.as_bytes());
        assert!(original_key.as_bytes() != elsewhere_key.as_bytes());
        assert!(replacement_key.as_bytes() != elsewhere_key.as_bytes());

        let text = "请闭馆后把借来的雨伞放回架子。".as_bytes();
        let signature = original.sign_publish_intent(text)?;
        let other_signature = elsewhere.sign_publish_intent(text)?;
        assert!(original_key.verify_publish_intent(project, text, &signature));
        assert!(elsewhere_key.verify_publish_intent(other_project, text, &other_signature));
        assert!(signature != other_signature);
        assert!(!replacement_key.verify_publish_intent(project, text, &signature));
        assert!(!elsewhere_key.verify_publish_intent(other_project, text, &signature));
        assert!(!original_key.verify_publish_intent(other_project, text, &signature));
        assert!(!original_key.verify_publish_intent(project, b"changed", &signature));

        let relabeled = ProjectPublicKey {
            project: other_project,
            bytes: *original_key.as_bytes(),
        };
        let fingerprint = original_key.fingerprint();
        assert_eq!(fingerprint, original.public_key().fingerprint());
        assert_ne!(fingerprint, replacement_key.fingerprint());
        assert_ne!(fingerprint, relabeled.fingerprint());
        assert!(!relabeled.verify_publish_intent(other_project, text, &signature));
        Ok(())
    }

    #[test]
    fn signature_binds_versioned_purpose_and_all_bytes() -> Result<(), IdentityError> {
        let project = ProjectId::generate()?;
        let author = ProjectDeviceKey::generate(project)?;
        let text = "为下一次讨论保留这一句。".as_bytes();
        let signature = author.sign_publish_intent(text)?;
        let verifier = UnparsedPublicKey::new(&ED25519, *author.public_key().as_bytes());

        let expected_domain: &[u8] = b"kasanagi:publish-intent:v1\0";
        let expected = [expected_domain, &project.0, text].concat();
        assert!(verifier.verify(&expected, &signature.0).is_ok());

        let different_domain: &[u8] = b"kasanagi:task-delegation:v1\0";
        let different = [different_domain, &project.0, text].concat();
        assert!(verifier.verify(&different, &signature.0).is_err());
        assert!(verifier.verify(text, &signature.0).is_err());
        assert!(!author.public_key().verify_publish_intent(
            project,
            text,
            &PublishSignature([0; SIGNATURE_BYTES]),
        ));
        Ok(())
    }
}
