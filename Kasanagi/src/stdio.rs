// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde::Serialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

use crate::broker::{Client, Operation, Outcome};

const JSON_RPC: &str = "2.0";
const PROTOCOL_VERSION: &str = "2025-06-18";
const MESSAGE_CEILING: usize = 65_536;

pub fn serve(input: impl BufRead, output: impl Write) -> io::Result<()> {
    serve_session(input, output, None)
}

pub fn serve_process() -> io::Result<()> {
    let broker = Client::from_environment().unwrap_or(None);
    serve_session(io::stdin().lock(), io::stdout().lock(), broker)
}

fn serve_session(
    mut input: impl BufRead,
    mut output: impl Write,
    broker: Option<Client>,
) -> io::Result<()> {
    let mut session = Session {
        phase: Phase::Fresh,
        broker,
    };
    let mut frame = Vec::new();
    loop {
        match read_frame(&mut input, &mut frame)? {
            Frame::Message => {
                if let Some(reply) = session.answer(&frame) {
                    reply.write(&mut output)?;
                }
            }
            Frame::OverCeiling => {
                return Reply::error(None, Fault::FrameTooLarge).write(&mut output);
            }
            Frame::EndOfInput => return Ok(()),
        }
    }
}

enum Frame {
    Message,
    OverCeiling,
    EndOfInput,
}

fn read_frame(input: &mut impl BufRead, frame: &mut Vec<u8>) -> io::Result<Frame> {
    frame.clear();
    loop {
        let chunk = match input.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let Some(fragment) = chunk.split_inclusive(|byte| *byte == b'\n').next() else {
            return Ok(Frame::EndOfInput);
        };
        let (bytes, complete) = match fragment {
            [message @ .., b'\n'] => (message, true),
            other => (other, false),
        };
        if bytes.len() > MESSAGE_CEILING.saturating_sub(frame.len()) {
            return Ok(Frame::OverCeiling);
        }
        frame.extend_from_slice(bytes);
        let used = fragment.len();
        input.consume(used);
        if complete {
            return Ok(Frame::Message);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Fresh,
    Initializing,
    Ready,
}

struct Session {
    phase: Phase,
    broker: Option<Client>,
}

impl Session {
    fn answer<'a>(&mut self, frame: &'a [u8]) -> Option<Reply<'a>> {
        match incoming(frame) {
            Ok(Incoming::Request { id, method }) => Some(match self.request(method) {
                Ok(result) => Reply::new(Some(id), Body::Result(result)),
                Err(fault) => Reply::error(Some(id), fault),
            }),
            Ok(Incoming::Notification(method)) => {
                if self.phase == Phase::Initializing
                    && method.name == "notifications/initialized"
                    && object_or_absent(method.params)
                {
                    self.phase = Phase::Ready;
                }
                None
            }
            Ok(Incoming::UnsolicitedReply) => None,
            Err(fault) => Some(Reply::error(None, fault)),
        }
    }

    fn request(&mut self, method: Method<'_>) -> Result<Value, Fault> {
        let params: Fields<'_> = match method.params {
            None => Fields::new(),
            Some(raw) => serde_json::from_str(raw.get()).map_err(|_| Fault::InvalidParams)?,
        };
        match method.name.as_str() {
            "initialize" => self.initialize(&params),
            "ping" => Ok(json!({})),
            "tools/list" => {
                if params.contains_key("cursor") {
                    return Err(Fault::InvalidParams);
                }
                self.ready()?;
                let tools = self.list();
                Ok(json!({ "tools": tools }))
            }
            "tools/call" => {
                let name = string(params.get("name").copied())?;
                let raw = params.get("arguments").copied();
                if !object_or_absent(raw) {
                    return Err(Fault::InvalidParams);
                }
                self.ready()?;
                let arguments = match raw {
                    Some(value) => {
                        serde_json::from_str(value.get()).map_err(|_| Fault::InvalidParams)?
                    }
                    None => json!({}),
                };
                self.call(name, arguments)
            }
            _ => Err(Fault::MethodNotFound),
        }
    }

    fn initialize(&mut self, params: &Fields<'_>) -> Result<Value, Fault> {
        if self.phase != Phase::Fresh {
            return Err(Fault::AlreadyInitialized);
        }
        let client = params.get("clientInfo").ok_or(Fault::InvalidParams)?;
        let client: Fields<'_> =
            serde_json::from_str(client.get()).map_err(|_| Fault::InvalidParams)?;
        if string(params.get("protocolVersion").copied()).is_err()
            || !params.get("capabilities").is_some_and(|raw| is_object(raw))
            || string(client.get("name").copied()).is_err()
            || string(client.get("version").copied()).is_err()
        {
            return Err(Fault::InvalidParams);
        }
        self.phase = Phase::Initializing;
        Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "kusanagi", "version": env!("CARGO_PKG_VERSION") },
        }))
    }

    fn ready(&self) -> Result<(), Fault> {
        match self.phase {
            Phase::Ready => Ok(()),
            Phase::Fresh | Phase::Initializing => Err(Fault::HandshakeRequired),
        }
    }

    fn list(&mut self) -> Vec<Value> {
        match self.exchange(Operation::List) {
            Ok(Outcome::Listed(tools)) => tools,
            Ok(
                Outcome::Completed(_)
                | Outcome::InvalidArguments
                | Outcome::UnknownTool
                | Outcome::Unavailable
                | Outcome::Denied { .. },
            )
            | Err(_) => Vec::new(),
        }
    }

    fn exchange(&mut self, request: Operation) -> Result<Outcome, Fault> {
        let Some(broker) = self.broker.as_mut() else {
            return Ok(Outcome::Unavailable);
        };
        match broker.exchange(request) {
            Ok(reply) => Ok(reply),
            Err(_closed) => {
                self.broker = None;
                Err(Fault::BrokerClosed)
            }
        }
    }

    fn call(&mut self, name: String, arguments: Value) -> Result<Value, Fault> {
        match self.exchange(Operation::Call { name, arguments })? {
            Outcome::Completed(value) => Ok(json!({
                "content": [{"type": "text", "text": value.to_string()}],
                "structuredContent": value,
            })),
            Outcome::Denied { code, hint } => {
                let diagnostic = format!("{code}: {hint}");
                Ok(json!({
                    "content": [{"type": "text", "text": diagnostic}],
                    "isError": true,
                    "structuredContent": {"code": code, "recovery": hint},
                }))
            }
            Outcome::InvalidArguments => Err(Fault::InvalidParams),
            Outcome::UnknownTool => Err(Fault::UnknownTool),
            Outcome::Unavailable | Outcome::Listed(_) => Err(Fault::ToolUnavailable),
        }
    }
}

type Fields<'a> = BTreeMap<String, &'a RawValue>;

struct Method<'a> {
    name: String,
    params: Option<&'a RawValue>,
}

enum Incoming<'a> {
    Request {
        id: &'a RawValue,
        method: Method<'a>,
    },
    Notification(Method<'a>),
    UnsolicitedReply,
}

fn incoming(frame: &[u8]) -> Result<Incoming<'_>, Fault> {
    let raw: &RawValue = serde_json::from_slice(frame).map_err(|_| Fault::ParseError)?;
    let fields: Fields<'_> = serde_json::from_str(raw.get()).map_err(|_| Fault::InvalidRequest)?;
    if !matches!(
        string(fields.get("jsonrpc").copied()).as_deref(),
        Ok(JSON_RPC)
    ) {
        return Err(Fault::InvalidRequest);
    }
    let id = fields.get("id").copied();
    let has_result = fields.contains_key("result");
    let has_error = fields.contains_key("error");
    if has_result || has_error {
        return if has_result != has_error
            && !fields.contains_key("method")
            && id.is_some_and(|raw| valid_id(raw) || (has_error && raw.get() == "null"))
        {
            Ok(Incoming::UnsolicitedReply)
        } else {
            Err(Fault::InvalidRequest)
        };
    }
    let method = Method {
        name: string(fields.get("method").copied()).map_err(|_| Fault::InvalidRequest)?,
        params: fields.get("params").copied(),
    };
    match id {
        Some(id) if valid_id(id) => Ok(Incoming::Request { id, method }),
        Some(_) => Err(Fault::InvalidRequest),
        None => Ok(Incoming::Notification(method)),
    }
}

fn string(value: Option<&RawValue>) -> Result<String, Fault> {
    let value = value.ok_or(Fault::InvalidParams)?;
    serde_json::from_str(value.get()).map_err(|_| Fault::InvalidParams)
}

fn valid_id(id: &RawValue) -> bool {
    let raw = id.get();
    if raw.starts_with('"') {
        return string(Some(id)).is_ok();
    }
    raw.strip_prefix('-')
        .unwrap_or(raw)
        .bytes()
        .all(|byte| byte.is_ascii_digit())
}

fn is_object(value: &RawValue) -> bool {
    value.get().starts_with('{')
}

fn object_or_absent(value: Option<&RawValue>) -> bool {
    value.is_none_or(is_object)
}

#[derive(Serialize)]
struct Reply<'a> {
    jsonrpc: &'static str,
    id: Option<&'a RawValue>,
    #[serde(flatten)]
    body: Body,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Body {
    Result(Value),
    Error(ErrorReport),
}

impl<'a> Reply<'a> {
    fn new(id: Option<&'a RawValue>, body: Body) -> Self {
        Self {
            jsonrpc: JSON_RPC,
            id,
            body,
        }
    }

    fn error(id: Option<&'a RawValue>, fault: Fault) -> Self {
        Self::new(id, Body::Error(fault.report()))
    }

    fn write(self, output: &mut impl Write) -> io::Result<()> {
        serde_json::to_writer(&mut *output, &self)?;
        output.write_all(b"\n")?;
        output.flush()
    }
}

enum Fault {
    ParseError,
    InvalidRequest,
    MethodNotFound,
    InvalidParams,
    AlreadyInitialized,
    HandshakeRequired,
    FrameTooLarge,
    ToolUnavailable,
    UnknownTool,
    BrokerClosed,
}

#[derive(Serialize)]
struct ErrorReport {
    code: i32,
    message: &'static str,
    data: ErrorData,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorData {
    code: &'static str,
    recovery: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_frame_bytes: Option<usize>,
}

impl Fault {
    fn report(self) -> ErrorReport {
        let max_frame_bytes = matches!(self, Self::FrameTooLarge).then_some(MESSAGE_CEILING);
        let (number, code, message, recovery) = match self {
            Self::ParseError => (
                -32700,
                "E_PARSE_ERROR",
                "Parse error",
                "Send one UTF-8 JSON-RPC 2.0 message per line.",
            ),
            Self::InvalidRequest => (
                -32600,
                "E_INVALID_REQUEST",
                "Invalid Request",
                "Send a JSON-RPC 2.0 object with a method and a string or integer request ID.",
            ),
            Self::MethodNotFound => (
                -32601,
                "E_METHOD_NOT_FOUND",
                "Method not found",
                "Use initialize, ping, tools/list or tools/call as a request.",
            ),
            Self::InvalidParams => (
                -32602,
                "E_INVALID_PARAMS",
                "Invalid params",
                "Send params as an object with the fields specified by this MCP method. Only reuse cursors returned by the server.",
            ),
            Self::AlreadyInitialized => (
                -32600,
                "E_ALREADY_INITIALIZED",
                "This connection already negotiated MCP",
                "Send notifications/initialized if pending, or start a new process to negotiate again.",
            ),
            Self::HandshakeRequired => (
                -32002,
                "E_HANDSHAKE_REQUIRED",
                "MCP handshake required",
                "Send initialize and wait for its result, then send notifications/initialized.",
            ),
            Self::FrameTooLarge => (
                -32003,
                "E_FRAME_TOO_LARGE",
                "Message exceeds the stdio frame limit",
                "Start a new kusanagi process and keep each message within the reported byte limit.",
            ),
            Self::ToolUnavailable => (
                -32602,
                "E_GATE_DENIED",
                "Tool unavailable on this connection",
                "Call tools/list and invoke only advertised tools. This connection has no verified Project grant.",
            ),
            Self::UnknownTool => (
                -32602,
                "E_UNKNOWN_TOOL",
                "Unknown Project tool",
                "Call tools/list and invoke only advertised tools.",
            ),
            Self::BrokerClosed => (
                -32004,
                "E_PROJECT_CONNECTION_LOST",
                "Project connection lost during a tool call",
                "Check the Project for the outcome before repeating a write. Obtain a new invitation to continue.",
            ),
        };
        ErrorReport {
            code: number,
            message,
            data: ErrorData {
                code,
                recovery,
                max_frame_bytes,
            },
        }
    }
}

#[cfg(test)]
mod tests;
