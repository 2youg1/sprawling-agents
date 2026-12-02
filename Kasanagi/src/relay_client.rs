// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::time::Duration;

use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;
use url::Url;
use wtransport::{ClientConfig, Endpoint, RecvStream, SendStream, tls::Sha256Digest};
use zeroize::Zeroizing;

use crate::group::{GroupError, GroupRef, MAX_WIRE_BYTES, WireEnvelope};
use crate::publication::RequestKey;

const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(15);
const DELIVERY_HEADER: usize = 25;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RelayError {
    #[error("choose an HTTPS origin without a login, path, query or fragment")]
    Origin,
    #[error("enter a mailbox capability of 64 hexadecimal digits")]
    Capability,
    #[error("enter a TLS certificate SHA-256 digest of 64 hexadecimal digits")]
    Certificate,
    #[error("the configured relay or its verified TLS identity is unavailable")]
    Unavailable,
    #[error("the relay refused access to the configured mailbox")]
    Denied,
    #[error("the request key already identifies different ciphertext on the relay")]
    Conflict,
    #[error("the relay returned an invalid or oversized mailbox frame")]
    BadFrame,
}

pub struct MailboxClient {
    endpoint: Url,
    capability: Zeroizing<[u8; 32]>,
    pin: Option<Sha256Digest>,
}

impl MailboxClient {
    pub fn new(
        origin: &str,
        capability: &SecretString,
        cert_sha256_hex: Option<&str>,
    ) -> Result<Self, RelayError> {
        let mut endpoint = Url::parse(origin).map_err(|_| RelayError::Origin)?;
        if endpoint.scheme() != "https"
            || endpoint.host().is_none()
            || !endpoint.username().is_empty()
            || endpoint.password().is_some()
            || endpoint.query().is_some()
            || endpoint.fragment().is_some()
            || endpoint.path() != "/"
        {
            return Err(RelayError::Origin);
        }
        endpoint.set_path("/kasanagi/mailbox/v1");
        let secret = decode_hex(capability.expose_secret())
            .filter(|bytes| bytes.iter().any(|byte| *byte != 0))
            .ok_or(RelayError::Capability)?;
        let pin = cert_sha256_hex
            .map(|hex| {
                decode_hex(hex)
                    .map(Sha256Digest::new)
                    .ok_or(RelayError::Certificate)
            })
            .transpose()?;
        Ok(Self {
            endpoint,
            capability: Zeroizing::new(secret),
            pin,
        })
    }

    pub fn receive_after(
        &self,
        group: GroupRef,
        cursor: u64,
    ) -> Result<Option<(u64, WireEnvelope)>, RelayError> {
        let request = [&[2_u8][..], &cursor.to_be_bytes()].concat();
        let reply = self.exchange(&request)?;
        match reply.as_slice() {
            [3] => Ok(None),
            [2] => Err(RelayError::Denied),
            [0, record @ ..] => {
                let (counter, rest) = record
                    .split_first_chunk::<8>()
                    .ok_or(RelayError::BadFrame)?;
                let (key, ciphertext) =
                    rest.split_first_chunk::<16>().ok_or(RelayError::BadFrame)?;
                let seq = u64::from_be_bytes(*counter);
                if seq <= cursor {
                    return Err(RelayError::BadFrame);
                }
                let envelope = WireEnvelope::from_ciphertext(
                    group,
                    RequestKey(u128::from_be_bytes(*key)),
                    ciphertext.to_vec(),
                )
                .map_err(|_| RelayError::BadFrame)?;
                Ok(Some((seq, envelope)))
            }
            _ => Err(RelayError::BadFrame),
        }
    }

    fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, RelayError> {
        std::thread::scope(|scope| {
            let worker = std::thread::Builder::new()
                .name("project-delivery".into())
                .spawn_scoped(scope, || {
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|_| RelayError::Unavailable)?;
                    runtime.block_on(async {
                        tokio::time::timeout(EXCHANGE_TIMEOUT, self.session(request))
                            .await
                            .map_err(|_| RelayError::Unavailable)?
                    })
                })
                .map_err(|_| RelayError::Unavailable)?;
            worker.join().map_err(|_| RelayError::Unavailable)?
        })
    }

    async fn session(&self, request: &[u8]) -> Result<Vec<u8>, RelayError> {
        let builder = ClientConfig::builder().with_bind_default();
        let config = match self.pin.clone() {
            Some(pin) => builder.with_server_certificate_hashes([pin]),
            None => builder.with_native_certs(),
        }
        .build();
        let endpoint = Endpoint::client(config).map_err(|_| RelayError::Unavailable)?;
        let conn = endpoint
            .connect(self.endpoint.as_str())
            .await
            .map_err(|_| RelayError::Unavailable)?;
        let (mut send, mut recv) = conn
            .open_bi()
            .await
            .map_err(|_| RelayError::Unavailable)?
            .await
            .map_err(|_| RelayError::Unavailable)?;
        send_frame(&mut send, self.capability.as_slice()).await?;
        match recv_frame(&mut recv, 1).await?.as_slice() {
            [0] => {}
            [2] => return Err(RelayError::Denied),
            _ => return Err(RelayError::BadFrame),
        }
        send_frame(&mut send, request).await?;
        recv_frame(&mut recv, MAX_WIRE_BYTES.saturating_add(DELIVERY_HEADER)).await
    }
}

impl MailboxClient {
    pub fn submit(&mut self, envelope: &WireEnvelope) -> Result<(), GroupError> {
        let request = [
            &[1_u8][..],
            &envelope.request().0.to_be_bytes(),
            envelope.ciphertext(),
        ]
        .concat();
        match self.exchange(&request).as_deref() {
            Ok([0]) => Ok(()),
            Ok([1]) => Err(GroupError::RequestConflict),
            _ => Err(GroupError::RelayUnavailable),
        }
    }
}

async fn send_frame(send: &mut SendStream, data: &[u8]) -> Result<(), RelayError> {
    let size = u32::try_from(data.len()).map_err(|_| RelayError::BadFrame)?;
    let [a, b, c, d] = size.to_be_bytes();
    send.write_all(&[0, a, b, c, d])
        .await
        .map_err(|_| RelayError::Unavailable)?;
    send.write_all(data)
        .await
        .map_err(|_| RelayError::Unavailable)
}

async fn recv_frame(recv: &mut RecvStream, limit: usize) -> Result<Vec<u8>, RelayError> {
    let mut header = [0; 5];
    recv.read_exact(&mut header)
        .await
        .map_err(|_| RelayError::Unavailable)?;
    let [0, a, b, c, d] = header else {
        return Err(RelayError::BadFrame);
    };
    let len =
        usize::try_from(u32::from_be_bytes([a, b, c, d])).map_err(|_| RelayError::BadFrame)?;
    if len == 0 || len > limit {
        return Err(RelayError::BadFrame);
    }
    let mut data = vec![0; len];
    recv.read_exact(&mut data)
        .await
        .map_err(|_| RelayError::Unavailable)?;
    Ok(data)
}

fn decode_hex(input: &str) -> Option<[u8; 32]> {
    if input.len() != 64 || !input.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 32];
    for (byte, [a, b]) in bytes.iter_mut().zip(input.as_bytes().as_chunks::<2>().0) {
        let high = char::from(*a).to_digit(16)?;
        let low = char::from(*b).to_digit(16)?;
        *byte = match u8::try_from((high << 4) | low) {
            Ok(value) => value,
            Err(_range) => return None,
        };
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_configuration_rejects_extra_destinations_and_ambiguous_credentials() {
        let capability = SecretString::from("a1".repeat(32));
        for origin in [
            "http://localhost",
            "https://public.example/private",
            "https://user:secret@public.example",
            "https://public.example/?token=private",
            "https://public.example/#secret",
        ] {
            assert!(matches!(
                MailboxClient::new(origin, &capability, None),
                Err(RelayError::Origin)
            ));
        }
        for secret in ["0".repeat(64), "x".repeat(64), "a".repeat(62)] {
            assert!(matches!(
                MailboxClient::new("https://localhost", &SecretString::from(secret), None),
                Err(RelayError::Capability)
            ));
        }
        assert!(matches!(
            MailboxClient::new("https://localhost", &capability, Some("invalid")),
            Err(RelayError::Certificate)
        ));
        let valid = MailboxClient::new("https://localhost:4433", &capability, None);
        assert!(valid.is_ok_and(|client| {
            client.endpoint.as_str() == "https://localhost:4433/kasanagi/mailbox/v1"
        }));
    }
}
