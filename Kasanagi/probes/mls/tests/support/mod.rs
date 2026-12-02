// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};
use openmls_traits::{
    signatures::{Signer, SignerError},
    types::SignatureScheme,
};

pub struct TestSigner(Ed25519KeyPair);

impl TestSigner {
    pub fn new() -> Result<Self, &'static str> {
        Ed25519KeyPair::generate()
            .map(Self)
            .map_err(|_| "generate fixture device key")
    }

    pub fn to_public_vec(&self) -> Vec<u8> {
        self.0.public_key().as_ref().to_vec()
    }
}

impl Signer for TestSigner {
    fn sign(&self, bytes: &[u8]) -> Result<Vec<u8>, SignerError> {
        self.0
            .try_sign(bytes)
            .map(|signature| signature.as_ref().to_vec())
            .map_err(|_| SignerError::SigningError)
    }

    fn signature_scheme(&self) -> SignatureScheme {
        SignatureScheme::ED25519
    }
}
