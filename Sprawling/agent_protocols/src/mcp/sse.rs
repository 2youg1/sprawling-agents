// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{self, Read};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use kernel::{AxCode, AxError, TimeoutMs};

use super::http::{client_for, standing};
use super::reading::answer_unread;
use super::redeeming::{Redeemed, redeem};
use super::{Received, read_one_message};

const ANNOUNCEMENT_PATIENCE: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub(crate) struct SseServer {
    messages: String,
    headers: Arc<Vec<Redeemed>>,
    client: reqwest::blocking::Client,
    events: Arc<Events>,
}

struct Events {
    inbox: Mutex<Option<Receiver<String>>>,
    end: Arc<OnceLock<StreamEnd>>,
}

enum StreamEnd {
    Closed,
    Refused(AxError),
}

impl Drop for Events {
    fn drop(&mut self) {
        self.end.get_or_init(|| StreamEnd::Closed);
    }
}

impl std::fmt::Debug for SseServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SseServer")
            .field("messages", &self.messages)
            .field("headers", &self.headers)
            .finish_non_exhaustive()
    }
}

impl SseServer {
    pub(crate) fn open(
        url: &str,
        headers: &[(String, String)],
        resolve: &gateway::SecretResolver,
    ) -> Result<SseServer, AxError> {
        SseServer::open_within(url, headers, resolve, ANNOUNCEMENT_PATIENCE)
    }

    fn open_within(
        url: &str,
        headers: &[(String, String)],
        resolve: &gateway::SecretResolver,
        announcement: Duration,
    ) -> Result<SseServer, AxError> {
        let headers = Arc::new(redeem(headers, resolve, "reach an mcp server")?);
        let client = client_for(url, Some(announcement))?;

        let mut request = client.get(url).header("accept", "text/event-stream");
        for header in headers.iter() {
            request = request.header(header.name(), header.plaintext());
        }
        let events = Events::start(url, request)?;
        let announced = events.announcement(url, announcement)?;
        let messages = resolved_against(url, &announced)?;
        Ok(SseServer {
            messages,
            headers,
            client,
            events: Arc::new(events),
        })
    }

    pub(crate) fn has_ended(&self) -> bool {
        self.events.end.get().is_some() || self.events.inbox.is_poisoned()
    }

    fn active(&self) -> Result<MutexGuard<'_, Option<Receiver<String>>>, AxError> {
        let held = self.events.inbox.lock().map_err(|_| self.cannot_post())?;
        if self.has_ended() {
            return Err(self.cannot_post());
        }
        Ok(held)
    }

    fn ended(&self) -> kernel::ErrorDraft {
        AxError::failure(
            AxCode::ToolUnavailable,
            "call an mcp server",
            format!("{}: the stream ended", self.messages),
        )
    }

    fn cannot_post(&self) -> AxError {
        self.ended()
            .with_recovery("dispatch again to open a new stream")
    }

    fn post(&self, line: &str, patience: TimeoutMs) -> Result<(), AxError> {
        let mut request = self
            .client
            .post(&self.messages)
            .timeout(Duration::from_millis(patience.0))
            .header("content-type", "application/json")
            .body(line.to_owned());
        for header in self.headers.iter() {
            request = request.header(header.name(), header.plaintext());
        }
        let response = request
            .send()
            .map_err(|err| unreachable(&self.messages, &err))?;
        let status = response.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(());
        }
        Err(refused(&self.messages, status))
    }
}

impl crate::Outbound for SseServer {
    fn call(&mut self, line: &str, patience: TimeoutMs) -> Result<String, AxError> {
        let mut held = self.active()?;
        let events = held.as_ref().ok_or_else(|| self.cannot_post())?;
        self.post(line, patience)?;
        let refusal = match events.recv_timeout(Duration::from_millis(patience.0)) {
            Ok(answer) => return Ok(answer),
            Err(RecvTimeoutError::Timeout) => {
                self.events.end.get_or_init(|| StreamEnd::Closed);
                AxError::failure(
                    AxCode::Timeout,
                    "call an mcp server",
                    format!("{}: no answer within {} ms", self.messages, patience.0),
                )
                .effect_unknown()
                .with_recovery(
                    "the server may have acted; check what it was asked to do before asking \
                     again, then dispatch again to open a new stream",
                )
            }
            Err(RecvTimeoutError::Disconnected) => {
                match self.events.end.get_or_init(|| StreamEnd::Closed) {
                    StreamEnd::Refused(refused) => answer_unread(refused),
                    StreamEnd::Closed => self.ended().effect_unknown().with_recovery(
                        "the stream ended after the server took the message; check what it was \
                         asked to do, then dispatch again to open a new stream",
                    ),
                }
            }
        };
        drop(held.take());
        Err(refusal)
    }

    fn notify(&mut self, line: &str, patience: TimeoutMs) -> Result<(), AxError> {
        let _held = self.active()?;
        self.post(line, patience)
    }
}

impl Events {
    fn start(url: &str, request: reqwest::blocking::RequestBuilder) -> Result<Events, AxError> {
        let (sender, inbox) = std::sync::mpsc::sync_channel(0);
        let end = Arc::new(OnceLock::new());
        let reader_end = Arc::clone(&end);
        let opened_at = url.to_owned();
        std::thread::Builder::new()
            .name("mcp-sse".to_owned())
            .spawn(move || {
                let outcome = read_events(&opened_at, request, &reader_end, &sender);
                reader_end.get_or_init(|| match outcome {
                    Ok(()) => StreamEnd::Closed,
                    Err(refused) => StreamEnd::Refused(refused),
                });
            })
            .map_err(|err| {
                AxError::failure(
                    AxCode::ToolUnavailable,
                    "reach an mcp server",
                    format!("{url}: {err}"),
                )
                .with_recovery("the machine refused a thread to read this server's stream")
            })?;
        Ok(Events {
            inbox: Mutex::new(Some(inbox)),
            end,
        })
    }

    fn announcement(&self, url: &str, patience: Duration) -> Result<String, AxError> {
        let held = self.inbox.lock().map_err(|_| silent(url))?;
        let inbox = held.as_ref().ok_or_else(|| silent(url))?;
        match inbox.recv_timeout(patience) {
            Ok(announced) => Ok(announced),
            Err(RecvTimeoutError::Disconnected) => match self.end.get() {
                Some(StreamEnd::Refused(refused)) => Err(refused.clone()),
                Some(StreamEnd::Closed) | None => Err(silent(url)),
            },
            Err(RecvTimeoutError::Timeout) => Err(silent(url)),
        }
    }
}

fn read_events(
    url: &str,
    request: reqwest::blocking::RequestBuilder,
    end: &OnceLock<StreamEnd>,
    sender: &SyncSender<String>,
) -> Result<(), AxError> {
    let response = opened(url, request)?;
    let mut reader = io::BufReader::new(StreamReader { response, end });
    while let Received::Message(line) = read_one_message(&mut reader, url)? {
        if let Some(data) = line.strip_prefix("data:")
            && sender.send(data.trim().to_owned()).is_err()
        {
            break;
        }
    }
    Ok(())
}

struct StreamReader<'a> {
    response: reqwest::blocking::Response,
    end: &'a OnceLock<StreamEnd>,
}

impl Read for StreamReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        while self.end.get().is_none() {
            match self.response.read(buffer) {
                Err(err)
                    if err
                        .get_ref()
                        .and_then(|cause| cause.downcast_ref::<reqwest::Error>())
                        .is_some_and(reqwest::Error::is_timeout) => {}
                result => return result,
            }
        }
        Ok(0)
    }
}

fn opened(
    url: &str,
    request: reqwest::blocking::RequestBuilder,
) -> Result<reqwest::blocking::Response, AxError> {
    let response = request.send().map_err(|err| unreachable(url, &err))?;
    let status = response.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(response);
    }
    Err(refused(url, status))
}

fn resolved_against(url: &str, announced: &str) -> Result<String, AxError> {
    let announced = announced.trim();
    if announced.starts_with("http://") || announced.starts_with("https://") {
        return Ok(announced.to_owned());
    }
    let base = reqwest::Url::parse(url).map_err(|err| {
        AxError::failure(
            AxCode::ConfigInvalid,
            "reach an mcp server",
            format!("{url}: {err}"),
        )
        .with_recovery("write the stream's address as a whole url")
    })?;
    base.join(announced)
        .map(|joined| joined.to_string())
        .map_err(|err| {
            AxError::failure(
                AxCode::WireMismatch,
                "reach an mcp server",
                format!("{url}: the stream announced an endpoint this city cannot read: {err}"),
            )
            .with_recovery("the far end is not an MCP server, or speaks a revision without one")
        })
}

fn silent(url: &str) -> AxError {
    AxError::failure(
        AxCode::WireMismatch,
        "reach an mcp server",
        format!("{url}: the stream announced no message endpoint"),
    )
    .with_recovery("check the url; a server reached by `transport = \"sse\"` announces one first")
}

fn refused(url: &str, status: u16) -> AxError {
    if status == 401 || status == 403 {
        return standing(
            status,
            AxError::failure(
                AxCode::CredentialMissing,
                "reach an mcp server",
                format!("{url}: the server answered {status}"),
            ),
        )
        .with_recovery(
            "this server wants an account; store its key in the vault and name it in `headers`, \
             or sign in to it",
        );
    }

    standing(
        status,
        AxError::failure(
            AxCode::ToolUnavailable,
            "reach an mcp server",
            format!("{url}: the server answered {status}"),
        ),
    )
    .with_recovery("check the url and the headers this building configured")
}

fn unreachable(url: &str, err: &reqwest::Error) -> AxError {
    let mut detail = err.to_string();
    let mut cause = std::error::Error::source(err);
    while let Some(link) = cause {
        detail.push_str(": ");
        detail.push_str(&link.to_string());
        cause = link.source();
    }
    AxError::failure(
        AxCode::ToolUnavailable,
        "reach an mcp server",
        format!("{url}: {detail}"),
    )
    .with_recovery("the server is not answering; this run continues without it")
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests;
