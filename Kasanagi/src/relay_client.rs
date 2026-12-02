// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::future::Future;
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
const RECEIVE_LIMIT: usize = 8;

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
    #[error("the configured mailbox is full")]
    MailboxFull,
    #[error("the relay returned an invalid or oversized mailbox frame")]
    BadFrame,
}

pub struct MailboxClient {
    endpoint: Url,
    capability: Zeroizing<[u8; 32]>,
    pin: Option<Sha256Digest>,
    scope: blake3::Hash,
}

#[derive(Clone, Copy)]
pub struct MailboxCursor {
    scope: blake3::Hash,
    group: GroupRef,
    after: u64,
}

pub enum MailboxRead {
    Note(MailboxCursor, WireEnvelope),
    Empty {
        cursor: MailboxCursor,
        skipped_other_groups: bool,
    },
    Continue(MailboxCursor),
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
        let secret = Zeroizing::new(
            decode_hex(capability.expose_secret())
                .filter(|bytes| bytes.iter().any(|byte| *byte != 0))
                .ok_or(RelayError::Capability)?,
        );
        let pin = cert_sha256_hex
            .map(|hex| {
                decode_hex(hex)
                    .map(Sha256Digest::new)
                    .ok_or(RelayError::Certificate)
            })
            .transpose()?;
        let mut scope = blake3::Hasher::new_derive_key("Kasanagi local mailbox cursor v1");
        scope.update(endpoint.as_str().as_bytes());
        scope.update(&[0]);
        scope.update(secret.as_slice());
        if let Some(pin) = &pin {
            scope.update(pin.as_ref());
        }
        Ok(Self {
            endpoint,
            capability: secret,
            pin,
            scope: scope.finalize(),
        })
    }

    pub fn receive_after(
        &self,
        group: GroupRef,
        cursor: Option<MailboxCursor>,
    ) -> Result<MailboxRead, RelayError> {
        let position = self.start(group, cursor);
        run_exchange(scan_mailbox(position, |after| async move {
            let request = [&[2_u8][..], &after.to_be_bytes()].concat();
            self.session(&request).await
        }))
    }

    pub fn diagnostic_origin(&self) -> String {
        self.endpoint.origin().ascii_serialization()
    }

    fn start(&self, group: GroupRef, cursor: Option<MailboxCursor>) -> MailboxCursor {
        cursor
            .filter(|cursor| cursor.scope == self.scope && cursor.group == group)
            .unwrap_or(MailboxCursor {
                scope: self.scope,
                group,
                after: 0,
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
        self.submit_checked(envelope).map_err(|error| match error {
            RelayError::Conflict => GroupError::RequestConflict,
            RelayError::Origin
            | RelayError::Capability
            | RelayError::Certificate
            | RelayError::Unavailable
            | RelayError::Denied
            | RelayError::MailboxFull
            | RelayError::BadFrame => GroupError::RelayUnavailable,
        })
    }

    pub fn submit_checked(&self, envelope: &WireEnvelope) -> Result<(), RelayError> {
        let request = [
            &[1_u8][..],
            &envelope.request().0.to_be_bytes(),
            envelope.ciphertext(),
        ]
        .concat();
        match run_exchange(self.session(&request))?.as_slice() {
            [0] => Ok(()),
            [1] => Err(RelayError::Conflict),
            [2] => Err(RelayError::MailboxFull),
            _ => Err(RelayError::BadFrame),
        }
    }
}

fn run_exchange<T: Send>(
    exchange: impl Future<Output = Result<T, RelayError>> + Send,
) -> Result<T, RelayError> {
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new()
            .name("project-delivery".into())
            .spawn_scoped(scope, move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| RelayError::Unavailable)?;
                runtime.block_on(async {
                    tokio::time::timeout(EXCHANGE_TIMEOUT, exchange)
                        .await
                        .map_err(|_| RelayError::Unavailable)?
                })
            })
            .map_err(|_| RelayError::Unavailable)?;
        worker.join().map_err(|_| RelayError::Unavailable)?
    })
}

async fn scan_mailbox<F: Future<Output = Result<Vec<u8>, RelayError>>>(
    mut cursor: MailboxCursor,
    mut read: impl FnMut(u64) -> F,
) -> Result<MailboxRead, RelayError> {
    let initial = cursor.after;
    for _ in 0..RECEIVE_LIMIT {
        let response = read(cursor.after).await?;
        match response.as_slice() {
            [3] => {
                return Ok(MailboxRead::Empty {
                    cursor,
                    skipped_other_groups: cursor.after != initial,
                });
            }
            [2] => return Err(RelayError::Denied),
            [0, record @ ..] => {
                let (counter, rest) = record
                    .split_first_chunk::<8>()
                    .ok_or(RelayError::BadFrame)?;
                let (key, ciphertext) =
                    rest.split_first_chunk::<16>().ok_or(RelayError::BadFrame)?;
                let seq = u64::from_be_bytes(*counter);
                if seq <= cursor.after {
                    return Err(RelayError::BadFrame);
                }
                let envelope = WireEnvelope::from_mailbox(
                    cursor.group,
                    RequestKey(u128::from_be_bytes(*key)),
                    ciphertext.to_vec(),
                )
                .map_err(|_| RelayError::BadFrame)?;
                cursor.after = seq;
                if let Some(envelope) = envelope {
                    return Ok(MailboxRead::Note(cursor, envelope));
                }
            }
            _ => return Err(RelayError::BadFrame),
        }
    }
    Ok(MailboxRead::Continue(cursor))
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
pub(crate) fn assert_mailbox_scan(foreign: &WireEnvelope, eligible: &WireEnvelope) {
    fn delivery(sequence: u64, note: &WireEnvelope) -> Vec<u8> {
        [
            &[0][..],
            &sequence.to_be_bytes(),
            &note.request().0.to_be_bytes(),
            note.ciphertext(),
        ]
        .concat()
    }

    let initial = MailboxCursor {
        scope: blake3::Hash::from_bytes([0; 32]),
        group: eligible.group(),
        after: 0,
    };
    let found = run_exchange(scan_mailbox(initial, |after| async move {
        match after {
            0 => Ok(delivery(1, foreign)),
            1 => Ok(delivery(2, eligible)),
            _ => Err(RelayError::BadFrame),
        }
    }));
    assert!(
        matches!(found, Ok(MailboxRead::Note(cursor, note)) if cursor.after == 2 && note == *eligible)
    );

    let bounded = run_exchange(scan_mailbox(initial, |after| async move {
        Ok(delivery(after.saturating_add(1), foreign))
    }));
    assert!(matches!(bounded, Ok(MailboxRead::Continue(cursor)) if cursor.after == 8));
    let ended = run_exchange(scan_mailbox(initial, |after| async move {
        if after == 0 {
            Ok(delivery(1, foreign))
        } else {
            Ok(vec![3])
        }
    }));
    assert!(
        matches!(ended, Ok(MailboxRead::Empty { cursor, skipped_other_groups: true }) if cursor.after == 1)
    );

    let invalid = run_exchange(scan_mailbox(initial, |after| async move {
        if after == 0 {
            Ok(delivery(1, foreign))
        } else {
            Ok(vec![0, 0, 0])
        }
    }));
    assert!(matches!(invalid, Err(RelayError::BadFrame)));
    let repeated = run_exchange(scan_mailbox(initial, |_after| async move {
        Ok(delivery(1, foreign))
    }));
    assert!(matches!(repeated, Err(RelayError::BadFrame)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ProjectId;

    #[test]
    fn cursors_only_resume_for_the_exact_mailbox_and_reader_group() -> Result<(), RelayError> {
        let secret = SecretString::from("ab".repeat(32));
        let replacement = SecretString::from("bc".repeat(32));
        let origin = "https://localhost:4433";
        let previous = MailboxClient::new(origin, &secret, None)?;
        let group = GroupRef {
            project: ProjectId::from_stored_bytes([4; 32]),
            id: [2; 16],
        };
        let mut cursor = previous.start(group, None);
        cursor.after = 73;
        assert_eq!(previous.start(group, Some(cursor)).after, 73);
        let foreign = GroupRef {
            id: [3; 16],
            ..group
        };
        assert_eq!(previous.start(foreign, Some(cursor)).after, 0);
        for client in [
            MailboxClient::new("https://localhost:4434", &secret, None)?,
            MailboxClient::new(origin, &replacement, None)?,
            MailboxClient::new(origin, &secret, Some(&"7f".repeat(32)))?,
        ] {
            assert_eq!(client.start(group, Some(cursor)).after, 0);
        }
        Ok(())
    }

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
                && client.diagnostic_origin() == "https://localhost:4433"
        }));
    }
}
