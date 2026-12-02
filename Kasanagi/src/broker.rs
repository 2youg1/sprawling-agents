// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

mod channel;
mod tools;
mod transport;

#[cfg(target_os = "linux")]
pub(crate) use transport::ISOLATED_SOCKET;

use crate::capability::{CapabilityAction, CapabilityError, CapabilitySession, ChildLaunch};
use crate::publication::PublicationTime;
use channel::{Channel, Secret, SendFailure, remaining};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Write as _;
use std::io;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
#[cfg(target_os = "linux")]
use transport::SocketLease;
use transport::{Binding, Destination, Listener, Socket};
use zeroize::Zeroizing;

pub const SESSION_ENV: &str = "KASANAGI_SESSION";
const INVITATION_TTL: Duration = Duration::from_secs(30);
const CONNECTION_TTL: Duration = Duration::from_secs(300);
const ADMISSION_WAIT: Duration = Duration::from_secs(1);
const REQUEST_WAIT: Duration = Duration::from_secs(10);
const ACCEPT_INTERVAL: Duration = Duration::from_millis(25);

pub struct Broker {
    ticket: Ticket,
    #[cfg(target_os = "linux")]
    lease: Option<SocketLease>,
    state: Arc<Lifetime>,
    authority: Arc<Mutex<CapabilitySession>>,
    worker: Option<JoinHandle<()>>,
    activity: Mutex<Option<Receiver<BrokerActivity>>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BrokerActivity {
    Delegated,
    Closed,
}

impl Broker {
    pub fn start(authority: CapabilitySession) -> io::Result<Self> {
        Self::with_binding(authority, Binding::loopback)
    }

    pub fn start_isolated(authority: CapabilitySession) -> io::Result<Self> {
        Self::with_binding(authority, Binding::isolated)
    }

    fn with_binding(
        authority: CapabilitySession,
        bind: impl FnOnce() -> io::Result<Binding>,
    ) -> io::Result<Self> {
        authority
            .tools_with_clock(publication_time)
            .map_err(|reason| {
                io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("{} {}", reason.code(), reason.hint()),
                )
            })?;
        let binding = bind()?;
        let listener = binding.listener;
        let ticket = Ticket {
            destination: binding.destination,
            secret: channel::secret()?,
        };
        let stop = Arc::new(Lifetime::default());
        let state = Arc::clone(&stop);
        let authority = Arc::new(Mutex::new(authority));
        let worker_authority = Arc::clone(&authority);
        let secret = ticket.secret.clone();
        let expires = monotonic_time()
            .checked_add(INVITATION_TTL)
            .ok_or_else(clock_error)?;
        let (announce, activity) = sync_channel(2);
        let worker = thread::Builder::new()
            .name("kasanagi-local-broker".to_owned())
            .spawn(move || {
                let accepted = accept_once(listener, &secret, &state, expires);
                drop(secret);
                if let Some((link, deadline)) = accepted {
                    serve(
                        link,
                        deadline,
                        &worker_authority,
                        &SessionEvents {
                            state: &state,
                            announce: &announce,
                        },
                    );
                }
                clear(&state);
                notify(&announce, BrokerActivity::Closed);
            })?;
        Ok(Self {
            ticket,
            #[cfg(target_os = "linux")]
            lease: binding.lease,
            state: stop,
            authority,
            worker: Some(worker),
            activity: Mutex::new(Some(activity)),
        })
    }

    pub fn invitation(&self) -> Zeroizing<String> {
        self.ticket.encode()
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn isolated_socket(&self) -> Option<&Path> {
        self.lease.as_ref().map(SocketLease::socket)
    }

    pub fn take_child(&self, receipt: &str) -> Result<Option<CapabilitySession>, CapabilityError> {
        let mut authority = self
            .authority
            .lock()
            .map_err(|_| CapabilityError::ServiceUnavailable)?;
        let now = publication_time().ok_or(CapabilityError::ServiceUnavailable)?;
        authority.take_child(receipt, now)
    }

    pub fn take_next_child(&self) -> Result<Option<ChildLaunch>, CapabilityError> {
        self.authority
            .lock()
            .map_err(|_| CapabilityError::ServiceUnavailable)?
            .take_next_child_with_clock(publication_time)
    }

    pub fn take_activity(&mut self) -> Option<Receiver<BrokerActivity>> {
        let Ok(activity) = self.activity.get_mut() else {
            return None;
        };
        activity.take()
    }

    pub fn revoke(&self) -> io::Result<()> {
        self.state.stopped.store(true, Ordering::Release);
        self.wake();
        let active = self
            .state
            .active
            .lock()
            .map_err(|_| io::Error::other("The local broker session is closed"))?;
        match active.as_ref().map(Socket::shutdown) {
            Some(Err(error)) if error.kind() != io::ErrorKind::NotConnected => Err(error),
            None | Some(Ok(()) | Err(_)) => Ok(()),
        }
    }

    pub fn shutdown(mut self) -> io::Result<()> {
        self.revoke()?;
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| io::Error::other("The local broker worker stopped unexpectedly"))?;
        }
        Ok(())
    }

    fn wake(&self) {
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        }
    }
}

impl Drop for Broker {
    fn drop(&mut self) {
        if let Err(_closed) = self.revoke() {
            self.wake();
        }
    }
}

#[derive(Default)]
struct Lifetime {
    stopped: AtomicBool,
    active: Mutex<Option<Socket>>,
}

impl Lifetime {
    fn live(&self) -> bool {
        !self.stopped.load(Ordering::Acquire)
    }
}

fn accept_once(
    listener: Listener,
    secret: &Secret,
    state: &Lifetime,
    expires: Instant,
) -> Option<(Channel, Instant)> {
    while state.live() {
        let Ok(wait) = remaining(expires) else {
            return None;
        };
        match listener.accept() {
            Ok(stream) => {
                let Ok(monitor) = stream.try_clone() else {
                    return None;
                };
                retain(state, monitor)?;
                let deadline = monotonic_time().checked_add(ADMISSION_WAIT)?.min(expires);
                if let Ok(mut client) = Channel::admit(stream, secret, deadline)
                    && state.live()
                    && remaining(expires).is_ok()
                {
                    drop(listener);
                    if client.confirm(deadline).is_err() {
                        return None;
                    }
                    return Some((client, monotonic_time().checked_add(CONNECTION_TTL)?));
                }
                clear(state);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::park_timeout(wait.min(ACCEPT_INTERVAL));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_listener_closed) => return None,
        }
    }
    None
}

fn retain(state: &Lifetime, stream: Socket) -> Option<()> {
    let Ok(mut held) = state.active.lock() else {
        return None;
    };
    if !state.live() {
        return None;
    }
    *held = Some(stream);
    Some(())
}

fn clear(state: &Lifetime) {
    if let Ok(mut held) = state.active.lock() {
        *held = None;
    }
}

struct SessionEvents<'a> {
    state: &'a Lifetime,
    announce: &'a SyncSender<BrokerActivity>,
}

fn notify(channel: &SyncSender<BrokerActivity>, activity: BrokerActivity) {
    match channel.try_send(activity) {
        Ok(()) | Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => {}
    }
}

fn serve(
    mut link: Channel,
    expires: Instant,
    authority: &Mutex<CapabilitySession>,
    events: &SessionEvents<'_>,
) {
    while events.state.live() {
        let Ok(request) = link.receive(expires) else {
            break;
        };
        if !events.state.live() || remaining(expires).is_err() {
            break;
        }
        let delegation = matches!(&request, Operation::Call { name, .. } if name == CapabilityAction::TaskDelegate.name());
        let response = match authority.lock() {
            Ok(mut session) => tools::apply(&mut session, request, || {
                if events.state.live() && remaining(expires).is_ok() {
                    return publication_time();
                }
                None
            }),
            Err(_unavailable) => Outcome::Unavailable,
        };
        if delegation
            && matches!(&response, Outcome::Completed(result) if result.get("replayed") == Some(&Value::Bool(false)))
        {
            notify(events.announce, BrokerActivity::Delegated);
        }
        if !events.state.live() {
            break;
        }
        let sent = match link.send(&response, expires) {
            Err(SendFailure::TooLarge) => link.send(
                &Outcome::Denied {
                    code: "E_BROKER_RESPONSE_TOO_LARGE".to_owned(),
                    hint: "Select a shorter passage or narrow the Project grant and retry."
                        .to_owned(),
                },
                expires,
            ),
            sent => sent,
        };
        if sent.is_err() {
            break;
        }
    }
}

struct Ticket {
    destination: Destination,
    secret: Secret,
}

impl Ticket {
    fn encode(&self) -> Zeroizing<String> {
        let address = match self.destination {
            Destination::Loopback(port) => port.to_string(),
            Destination::Isolated => "ipc".to_owned(),
        };
        let mut value = Zeroizing::new(address);
        value.push(':');
        for byte in self.secret.iter() {
            if write!(&mut *value, "{byte:02x}").is_err() {
                return Zeroizing::new(String::new());
            }
        }
        value
    }

    fn decode(value: &str) -> Option<Self> {
        let (address, encoded) = value.split_once(':')?;
        if address.len() > 5 || encoded.len() != 64 || !encoded.is_ascii() {
            return None;
        }
        let destination = if address == "ipc" {
            Destination::Isolated
        } else {
            let Ok(port) = address.parse::<u16>() else {
                return None;
            };
            if port == 0 {
                return None;
            }
            Destination::Loopback(port)
        };
        let mut secret = Zeroizing::new([0; 32]);
        let (pairs, []) = encoded.as_bytes().as_chunks::<2>() else {
            return None;
        };
        for ([hi, lo], byte) in pairs.iter().zip(secret.iter_mut()) {
            *byte = hex_digit(*hi)?
                .checked_mul(16)?
                .checked_add(hex_digit(*lo)?)?;
        }
        Some(Self {
            destination,
            secret,
        })
    }
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => byte.checked_sub(b'0'),
        b'a'..=b'f' => byte.checked_sub(b'a')?.checked_add(10),
        _ => None,
    }
}

pub(crate) struct Client {
    channel: Channel,
}

impl Client {
    pub(crate) fn from_environment() -> io::Result<Option<Self>> {
        let raw = match std::env::var(SESSION_ENV) {
            Ok(raw) => Zeroizing::new(raw),
            Err(_unavailable) => return Ok(None),
        };
        Self::open(&raw).map(Some)
    }

    pub(crate) fn open(raw: &str) -> io::Result<Self> {
        let ticket = Ticket::decode(raw)
            .ok_or_else(|| io::Error::other("The local broker invitation is invalid"))?;
        let deadline = monotonic_time()
            .checked_add(ADMISSION_WAIT)
            .ok_or_else(clock_error)?;
        let stream = ticket.destination.connect(remaining(deadline)?)?;
        Ok(Self {
            channel: Channel::connect(stream, &ticket.secret, deadline)?,
        })
    }

    pub(crate) fn exchange(&mut self, request: Operation) -> io::Result<Outcome> {
        let deadline = monotonic_time()
            .checked_add(REQUEST_WAIT)
            .ok_or_else(clock_error)?;
        self.channel.send(&request, deadline)?;
        self.channel.receive(deadline)
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "the broker assembly supplies monotonic transport time"
)]
fn monotonic_time() -> Instant {
    Instant::now()
}

#[expect(
    clippy::disallowed_methods,
    reason = "the broker assembly supplies trusted grant time"
)]
pub(crate) fn publication_time() -> Option<PublicationTime> {
    let Ok(elapsed) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return None;
    };
    Some(PublicationTime(elapsed.as_secs()))
}

fn clock_error() -> io::Error {
    io::Error::other("The local broker could not establish a deadline")
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Operation {
    List,
    Call { name: String, arguments: Value },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "outcome", content = "data", rename_all = "snake_case")]
pub(crate) enum Outcome {
    Listed(Vec<Value>),
    Completed(Value),
    InvalidArguments,
    UnknownTool,
    Unavailable,
    Denied { code: String, hint: String },
}
