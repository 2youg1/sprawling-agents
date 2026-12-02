// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use aws_lc_rs::{hmac, rand};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::io::{self, Read, Write};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

use super::monotonic_time;
use super::transport::Socket;

const LIMIT: usize = 262_144;
const TAG_LEN: usize = 16;
const CHALLENGE_LEN: usize = 32;
const DOMAIN: &[u8] = b"kasanagi:local-broker:v1\0";
const TO_BROKER: &[u8] = b"client-to-broker\0";
const TO_CLIENT: &[u8] = b"broker-to-client\0";

pub(super) type Secret = Zeroizing<[u8; 32]>;

pub(super) fn secret() -> io::Result<Secret> {
    let mut bytes = Zeroizing::new([0; 32]);
    rand::fill(&mut *bytes).map_err(|_| crypto_error())?;
    Ok(bytes)
}

pub(super) struct Channel {
    stream: Socket,
    send: Cipher,
    receive: Cipher,
}

pub(super) enum SendFailure {
    TooLarge,
    Io(io::Error),
}

impl From<SendFailure> for io::Error {
    fn from(failure: SendFailure) -> Self {
        match failure {
            SendFailure::TooLarge => io::Error::other("The local broker payload exceeds its limit"),
            SendFailure::Io(error) => error,
        }
    }
}

struct Challenges {
    client: [u8; CHALLENGE_LEN],
    server: [u8; CHALLENGE_LEN],
}

enum Side {
    Client,
    Broker,
}

impl Channel {
    pub(super) fn connect(
        mut stream: Socket,
        secret: &Secret,
        deadline: Instant,
    ) -> io::Result<Self> {
        stream.configure()?;
        let client = challenge()?;
        write_before(&mut stream, &client, deadline)?;
        let mut server = [0; CHALLENGE_LEN];
        read_before(&mut stream, &mut server, deadline)?;
        let mut channel = Self::new(stream, secret, Challenges { client, server }, Side::Client)?;
        channel.send_frame(Vec::new(), deadline)?;
        channel.verify_peer(deadline)?;
        Ok(channel)
    }

    pub(super) fn admit(
        mut stream: Socket,
        secret: &Secret,
        deadline: Instant,
    ) -> io::Result<Self> {
        stream.configure()?;
        let mut client = [0; CHALLENGE_LEN];
        read_before(&mut stream, &mut client, deadline)?;
        let server = challenge()?;
        write_before(&mut stream, &server, deadline)?;
        let mut channel = Self::new(stream, secret, Challenges { client, server }, Side::Broker)?;
        channel.verify_peer(deadline)?;
        Ok(channel)
    }

    pub(super) fn confirm(&mut self, deadline: Instant) -> io::Result<()> {
        self.send_frame(Vec::new(), deadline)
    }

    fn new(
        stream: Socket,
        secret: &Secret,
        challenges: Challenges,
        side: Side,
    ) -> io::Result<Self> {
        let (outgoing, incoming) = match side {
            Side::Client => (TO_BROKER, TO_CLIENT),
            Side::Broker => (TO_CLIENT, TO_BROKER),
        };
        Ok(Self {
            stream,
            send: Cipher::new(secret, &challenges, outgoing)?,
            receive: Cipher::new(secret, &challenges, incoming)?,
        })
    }

    pub(super) fn send<T: Serialize>(
        &mut self,
        value: &T,
        deadline: Instant,
    ) -> Result<(), SendFailure> {
        let mut payload = Payload::default();
        serde_json::to_writer(&mut payload, value).map_err(|error| {
            if payload.too_large {
                SendFailure::TooLarge
            } else {
                SendFailure::Io(error.into())
            }
        })?;
        self.send_frame(payload.bytes, deadline)
            .map_err(SendFailure::Io)
    }

    pub(super) fn receive<T: DeserializeOwned>(&mut self, deadline: Instant) -> io::Result<T> {
        Ok(serde_json::from_slice(
            &self.receive_frame(deadline, LIMIT)?,
        )?)
    }

    fn verify_peer(&mut self, deadline: Instant) -> io::Result<()> {
        if self.receive_frame(deadline, 0)?.is_empty() {
            return Ok(());
        }
        Err(crypto_error())
    }

    fn send_frame(&mut self, mut frame: Vec<u8>, deadline: Instant) -> io::Result<()> {
        let nonce = self.send.next_nonce()?;
        self.send
            .key
            .seal_in_place_append_tag(nonce, Aad::empty(), &mut frame)
            .map_err(|_| crypto_error())?;
        let length = u32::try_from(frame.len())
            .map_err(|_| io::Error::other("The local broker frame is too large"))?;
        write_before(&mut self.stream, &length.to_be_bytes(), deadline)?;
        write_before(&mut self.stream, &frame, deadline)
    }

    fn receive_frame(&mut self, deadline: Instant, limit: usize) -> io::Result<Vec<u8>> {
        let mut header = [0_u8; 4];
        read_before(&mut self.stream, &mut header, deadline)?;
        let length = usize::try_from(u32::from_be_bytes(header))
            .map_err(|_| io::Error::other("The local broker frame could not be read"))?;
        if !(TAG_LEN..=limit.saturating_add(TAG_LEN)).contains(&length) {
            return Err(io::Error::other(
                "The local broker frame is outside its limit",
            ));
        }
        let mut frame = vec![0; length];
        read_before(&mut self.stream, &mut frame, deadline)?;
        let nonce = self.receive.next_nonce()?;
        let opened = self
            .receive
            .key
            .open_in_place(nonce, Aad::empty(), &mut frame)
            .map_err(|_| crypto_error())?;
        let length = opened.len();
        frame.truncate(length);
        Ok(frame)
    }
}

#[derive(Default)]
struct Payload {
    bytes: Vec<u8>,
    too_large: bool,
}

impl Write for Payload {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > LIMIT.saturating_sub(self.bytes.len()) {
            self.too_large = true;
            return Err(SendFailure::TooLarge.into());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Cipher {
    key: LessSafeKey,
    next: u64,
}

impl Cipher {
    fn new(secret: &Secret, challenges: &Challenges, direction: &[u8]) -> io::Result<Self> {
        let master = hmac::Key::new(hmac::HMAC_SHA256, &**secret);
        let mut derive = hmac::Context::with_key(&master);
        derive.update(DOMAIN);
        derive.update(direction);
        derive.update(&challenges.client);
        derive.update(&challenges.server);
        let tag = derive.sign();
        let key = UnboundKey::new(&AES_256_GCM, tag.as_ref()).map_err(|_| crypto_error())?;
        Ok(Self {
            key: LessSafeKey::new(key),
            next: 0,
        })
    }

    fn next_nonce(&mut self) -> io::Result<Nonce> {
        let mut bytes = [0; NONCE_LEN];
        let (_, counter) = bytes.split_at_mut(4);
        counter.copy_from_slice(&self.next.to_be_bytes());
        self.next = self.next.checked_add(1).ok_or_else(crypto_error)?;
        Ok(Nonce::assume_unique_for_key(bytes))
    }
}

fn challenge() -> io::Result<[u8; CHALLENGE_LEN]> {
    let mut bytes = [0; CHALLENGE_LEN];
    rand::fill(&mut bytes).map_err(|_| crypto_error())?;
    Ok(bytes)
}

pub(super) fn remaining(deadline: Instant) -> io::Result<Duration> {
    let available = deadline.saturating_duration_since(monotonic_time());
    if available.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "The local broker deadline passed",
        ));
    }
    Ok(available)
}

fn read_before(stream: &mut Socket, mut buffer: &mut [u8], deadline: Instant) -> io::Result<()> {
    while !buffer.is_empty() {
        stream.read_timeout(remaining(deadline)?)?;
        match stream.read(buffer) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
            Ok(length) => {
                buffer = buffer.get_mut(length..).ok_or_else(crypto_error)?;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn write_before(stream: &mut Socket, mut buffer: &[u8], deadline: Instant) -> io::Result<()> {
    while !buffer.is_empty() {
        stream.write_timeout(remaining(deadline)?)?;
        match stream.write(buffer) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero)),
            Ok(length) => {
                buffer = buffer.get(length..).ok_or_else(crypto_error)?;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn crypto_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "The private local broker connection was not verified",
    )
}
