-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# Stdio

An agent starting `kusanagi` with its process pipes can negotiate MCP and discover the
operations available to that connection. A desktop-issued opaque invitation attaches
to the desktop's unlocked Project service across an authenticated loopback channel.
The invitation enters the process through `KASANAGI_SESSION`. The desktop retains the
Project unlock secret, principal, capability, authoritative clock, and database.
An absent, invalid, expired, or consumed invitation leaves the stdio process unbound.

MCP 2025-06-18 [Lifecycle](https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle),
[Transport](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports),
and [Tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools)
govern version negotiation, newline framing, and the discovery and call envelopes.
[JSON-RPC 2.0](https://www.jsonrpc.org/specification) governs request correlation and
error shapes. An unsolicited reply, including a parse-error reply with a null ID,
has no effect. The trust boundary comes from `threat-model.md`.

`Kasanagi/src/stdio.rs` parses each complete UTF-8 JSON object and maps it to this model.
String and integer IDs are carried back verbatim on replies to requests. The model
omits request IDs and caller-supplied payloads because they do not participate in the
security decision. The process classifies its arguments before starting the stdio reader.
`Kasanagi/src/stdio/tests.rs` checks encoding, malformed input, negotiation and framing
through `serve`. `Kasanagi/release/package.py` drives the installed `kusanagi` through
process pipes in the `test-cargo` and `test-npm` packaging checks.
`Kasanagi/probes/mcp/README.md` records the Sprawling client and isolated Mei fixture
checks for a scoped delegate and returned result.
-/

namespace Kasanagi.Stdio

inductive Invocation where
  | stdio | help | rejected
  deriving DecidableEq

/- D7. An empty argument list starts MCP. The sole argument `--help` prints a human-readable
guide to stdout and succeeds without opening a Project or reading stdin. The guide names the
desktop as the place to create or open a Project and the empty argument list as the MCP entry.
All other argument lists exit unsuccessfully and silently. Printing this guide on the empty
argument path would mix human instructions with frames, and accepting Project selectors as
arguments would create a second authority alongside the desktop. -/
def invocation : List String → Invocation
  | [] => .stdio
  | ["--help"] => .help
  | _ => .rejected

theorem empty_arguments_start_stdio : invocation [] = .stdio := rfl

theorem sole_help_is_informational : invocation ["--help"] = .help := rfl

theorem help_with_additional_arguments_is_rejected (extra : String) :
    invocation ["--help", extra] = .rejected := rfl

/- D1. Keep one MCP version, shared in value with the current Sprawling MCP client.
An initialize request proposing any other version receives this supported version, as
required by MCP version negotiation. Advertising a version takes responsibility for
its lifecycle and message semantics. -/
def protocolVersion : String := "2025-06-18"

/- D2. Headless input carries small protocol requests. A 64 KiB line limit bounds memory
use without carrying the 8 MiB allowance of the city's outbound reader, which receives
images. LF terminates a message and is excluded from the count. On overrun the
server sends one error and closes the pipe. Clean EOF and the discard of an incomplete
final frame both succeed silently. -/
def messageCeiling : Nat := 65_536

inductive Phase where
  | fresh
  | initializing
  | ready
  | closed
  deriving DecidableEq, Repr

inductive Call where
  | initialize (validParams : Bool)
  | ping
  | listTools
  | callTool
  | invalidParams
  | unknownMethod
  deriving DecidableEq, Repr

inductive Arrival where
  | request (call : Call)
  | initialized
  | otherNotification
  | unexpectedReply
  | invalidRequest
  | parseError
  | frameTooLarge
  | eof
  deriving DecidableEq, Repr

inductive Failure where
  | parseError
  | invalidRequest
  | methodNotFound
  | invalidParams
  | handshakeRequired
  | frameTooLarge
  | toolUnavailable
  deriving DecidableEq, Repr

def Failure.rpcCode : Failure → Int
  | .parseError => -32700
  | .invalidRequest => -32600
  | .methodNotFound => -32601
  | .invalidParams => -32602
  | .handshakeRequired => -32002
  | .frameTooLarge => -32003
  | .toolUnavailable => -32602

inductive Reply where
  | initialized (version : String)
  | pong
  | tools (names : List String)
  | failure (reason : Failure)
  deriving DecidableEq, Repr

/- D3. Treat the initialize result and its notification as a protocol state change.
Neither changes who the calling process is. Sending initialize without an ID or sending
an initialized notification while fresh leaves the phase unchanged. Repeated initialize
requests cannot reset the phase. The ready tool list contains no names, and a call in
that phase is rejected at the protocol level as an unavailable tool. The state below
models this unbound path. MCP tool results
with `isError` describe failures during execution of available tools. A list call that
supplies a pagination cursor is invalid because this entrance issues no cursor.
The `error.data` code is `E_GATE_DENIED`. The recovery directs the client to discover
the available tools and states that the connection has no verified Project grant.
The refusal does not disclose tool names. -/
def request (phase : Phase) : Call → Phase × Option Reply
  | .initialize validParams =>
    if phase ≠ .fresh then (phase, some (.failure .invalidRequest))
    else if validParams then (.initializing, some (.initialized protocolVersion))
    else (phase, some (.failure .invalidParams))
  | .ping => (phase, some .pong)
  | .listTools => (phase, some (if phase = .ready then .tools [] else .failure .handshakeRequired))
  | .callTool => (phase, some (.failure (if phase = .ready then .toolUnavailable
    else .handshakeRequired)))
  | .invalidParams => (phase, some (.failure .invalidParams))
  | .unknownMethod => (phase, some (.failure .methodNotFound))

def step (phase : Phase) (arrival : Arrival) : Phase × Option Reply :=
  match phase, arrival with
  | .closed, _ => (.closed, none)
  | _, .request call => request phase call
  | .initializing, .initialized => (.ready, none)
  | _, .initialized | _, .otherNotification | _, .unexpectedReply => (phase, none)
  | _, .invalidRequest => (phase, some (.failure .invalidRequest))
  | _, .parseError => (phase, some (.failure .parseError))
  | _, .frameTooLarge => (.closed, some (.failure .frameTooLarge))
  | _, .eof => (.closed, none)

def replies (phase : Phase) : List Arrival → List Reply
  | [] => []
  | arrival :: rest =>
    let (next, reply) := step phase arrival
    reply.toList ++ replies next rest

theorem notifications_are_silent (phase : Phase) :
    (step phase .initialized).2 = none ∧ (step phase .otherNotification).2 = none := by
  cases phase <;> decide

theorem only_initialized_notification_enters_ready (phase : Phase) (arrival : Arrival)
    (beforeReady : phase ≠ .ready) (afterReady : (step phase arrival).1 = .ready) :
    phase = .initializing ∧ arrival = .initialized := by
  cases phase <;> cases arrival <;> simp_all [step]
  all_goals rename_i call; cases call <;> simp_all [request]
  all_goals rename_i valid; cases valid <;> simp_all

theorem no_tool_exposed (phase : Phase) (arrival : Arrival) (names : List String)
    (h : (step phase arrival).2 = some (.tools names)) : names = [] := by
  cases phase <;> cases arrival <;> simp_all [step]
  all_goals rename_i call; cases call <;> simp_all [request]
  all_goals rename_i valid; cases valid <;> simp_all

theorem no_trace_exposes_a_tool (phase : Phase) (trace : List Arrival) (names : List String)
    (found : Reply.tools names ∈ replies phase trace) : names = [] := by
  induction trace generalizing phase with
  | nil => simp [replies] at found
  | cons arrival trace ih =>
    simp only [replies, List.mem_append] at found
    rcases found with first | later
    · exact no_tool_exposed phase arrival names (Option.mem_toList.mp first)
    · exact ih (step phase arrival).1 later

theorem call_rejected_for_every_open_phase (phase : Phase) (openPhase : phase ≠ .closed) :
    (step phase (.request .callTool)).2 = some (.failure (if phase = .ready then
      .toolUnavailable else .handshakeRequired)) := by
  cases phase <;> simp_all [step, request]

theorem closed_connection_is_silent (trace : List Arrival) : replies .closed trace = [] := by
  induction trace with
  | nil => rfl
  | cons arrival trace ih => simpa [replies, step] using ih

theorem overrun_is_terminal (phase : Phase) (trace : List Arrival) :
    replies phase (.frameTooLarge :: trace) = (step phase .frameTooLarge).2.toList := by
  cases phase <;> simp [replies, step, closed_connection_is_silent]

theorem eof_is_silent (phase : Phase) (trace : List Arrival) :
    replies phase (.eof :: trace) = [] := by
  cases phase <;> simp [replies, step, closed_connection_is_silent]

/- D4. Desktop broker invitations bind one connection at a time to the trusted
capability service. An IPv4 loopback listener has an ephemeral endpoint and a
random secret. Authentication uses fresh challenges and independent direction keys.
Encrypted frames have bounded size and a unique sequence nonce under each key.
The invitation waits at most 30 seconds for its first proof. An admitted route lasts
at most 300 seconds. A proof must complete within a one-second deadline. The private
channel accepts at most 256 KiB of JSON per frame, plus its authentication tag.
The capability service admits each tool use against its current Project state.
The stdio client can submit arguments, and the application grants define identity,
resource, tool and destination from trusted state. The broker closes the listener
as soon as the first client proves possession. Expiry uses the broker's own clock.
An expired or revoked route does not revert to authenticated state. The trusted
owner can shut the broker down and join its worker before erasing Project storage.
A connection
lost during a call reports an unknown outcome so the caller can reconcile against
the Project before repeating a write. -/
inductive Route where
  | awaiting
  | attached
  | closed
  deriving DecidableEq, Repr

inductive BrokerEvent where
  | unproved
  | provedInTime
  | expire
  | stop
  deriving DecidableEq, Repr

def Route.advance (held : Route) : BrokerEvent → Route
  | .expire | .stop => .closed
  | .unproved => held
  | .provedInTime => if held = .awaiting then .attached else held

def Route.allows (route : Route) (admittedByProject : Bool) : Bool :=
  (route == .attached) && admittedByProject

theorem terminal_route_stays_terminal (event : BrokerEvent) :
    Route.closed.advance event = .closed := by cases event <;> decide

theorem tool_needs_attachment_and_live_admission (route : Route) (checked : Bool)
    (h : route.allows checked = true) : route = .attached ∧ checked = true := by
  cases route <;> cases checked <;> simp_all [Route.allows]

/- D5. Desktop Agent execution uses the Linux adapter in `Kasanagi/src/worker.rs`.
The adapter first checks that the kernel creates the required namespaces. During
review, GPUI copies the selected native client and matching native MCP executable
into a private directory. Launch mounts those snapshots read-only alongside the
operating system's read-only library directories. Replacing an original executable
after the review cannot change the launched bytes. The process receives an
empty temporary home and working directory, a fresh process and network namespace,
the selected paragraph coordinates, and a private Unix stream endpoint as a single
socket mount. The trusted launcher removes inherited host descriptors before the
namespace setup. The one-use broker invitation still authenticates the peer. On a
platform without verified isolation the desktop refuses Agent execution. Human
Project operations continue. The worker's local tool connection supplies no model
route outside the namespace. -/
def canLaunch (kernelIsolation : Bool) (privateEndpoint : Bool) : Bool :=
  kernelIsolation && privateEndpoint

theorem launch_requires_both_controls (isolation route : Bool)
    (launched : canLaunch isolation route = true) : isolation = true ∧ route = true := by
  cases isolation <;> cases route <;> simp_all [canLaunch]

/- D6. Bound the complete encoded broker message, including its response
envelope and escaping, to 256 KiB. If a legitimate tool response cannot fit,
the broker sends `E_BROKER_RESPONSE_TOO_LARGE` as a tool error. It sends no
partial response and leaves the live session ready for the next request.
Encode against the budget before consuming an authenticated frame number.
The limits on incoming stdio frames and the stored Project text are separate. -/
def brokerMessageCeiling : Nat := 262_144

end Kasanagi.Stdio

/- A scoped parent discovers `child_result_get` with empty arguments. Its reply has a
`report` field, or null before its approved child reports. `result_return` accepts
`body` and `request_key`, with optional `status` (progress or completed, default
completed), a full lowercase `git_oid`, and a lowercase `child_receipt`. The current
Project capability resolves the reporting holder and recipient, confirms the child
lineage and compares all referenced source versions before disclosing a body. -/
