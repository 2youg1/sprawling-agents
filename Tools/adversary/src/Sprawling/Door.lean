-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Sprawling.Frame

/-!
# The only place that knows a binary exists.

Everything this adversary learns, it learns by running the program an agent
runs, with the arguments an agent types, and reading the two streams an agent
reads. There is no linking, no FFI, and no shared type: what cannot be reached
through this module cannot be tested here, which is the point.

Release answers carry AUR installation origins as opaque JSON;
this door does not choose an updater or decode installation channels.

ARCHITECTURE section 8 says the wire is the whole API and that a second client
writes against it. `sprawling call` is that second client; this module is a
third one, written outside the repository to attack rather than to use.
-/

namespace Sprawling

open Lean (Json JsonNumber)

/-- A binary that has already been built. -/
structure Door where
  binary : System.FilePath
  /-- The launcher that serves the city in a process group of its own, named
  only where the acceptance walk closes cities in order on Windows
  (Tools/adversary/Spec.lean D8). -/
  launcher : Option System.FilePath := none
deriving Inhabited

/-- Where a city is listening. -/
structure Port where
  number : Nat
deriving BEq, DecidableEq, Inhabited

instance : ToString Port where
  toString p := toString p.number

/-- The deduplication key every state-changing command owns.

Minted here rather than in the model, and never predicted: the shape is the
door's (`idem1-` plus 32 lowercase hex digits) and what this adversary asserts
about it is that distinct actions carry distinct keys, not what any particular
key is. -/
structure IdemKey where
  value : String
deriving BEq, DecidableEq, Inhabited

/-- The `index`-th distinct key, counting from zero.

A function rather than a stream the caller walks, because a total function has
no empty case to answer for: whoever asks for key `n` gets key `n`, and there is
no unreachable branch where an adversary could crash on its own bookkeeping and
report it as the product's.

Deterministic so that a counterexample replays: the same trace mints the same
keys in the same order. -/
def idemKey (index : Nat) : IdemKey :=
  let digits := String.ofList (Nat.toDigits 16 (index + 1))
  ⟨"idem1-" ++ "".pushn '0' (32 - digits.length) ++ digits⟩

/-- Which building template a new building is laid out from.

Two values because the product has two. `confidential` is in the type and not
yet in the model's generator: a building that may not construct outward tools is
a second world, and modelling it without driving it would be a claim this
adversary has not tested. -/
inductive Template where
  | minimal
  | confidential
deriving BEq, DecidableEq, Inhabited

def Template.name : Template → String
  | .minimal => "minimal"
  | .confidential => "confidential"

instance : ToString Template where
  toString t := t.name

/-- Which request shape an endpoint answers in.

Two values because `kernel::DialectKind` has two, and they travel under that
type's own spelling rather than under the settings page's: what this adversary
puts on the wire has to be what the wire reads. -/
inductive Dialect where
  /-- Anthropic messages. -/
  | messages
  /-- OpenAI-compatible chat completions. -/
  | chat
deriving BEq, DecidableEq, Inhabited

def Dialect.name : Dialect → String
  | .messages => "anthropic"
  | .chat => "open_ai"

instance : ToString Dialect where
  toString d := d.name

/-- What a halt or a release applies to. -/
inductive Scope where
  | city
  | building (addr : String)
deriving BEq, DecidableEq, Inhabited

instance : ToString Scope where
  toString
    | .city => "City"
    | .building addr => s!"Building {addr}"

/-- One thing to ask the city to do. -/
inductive Verb where
  | cityView
  | endpointView
  /-- One building's own layer, including the sandbox limits it states. -/
  | buildingView (addr : String)
  /-- One file of the city, read as the person who opens it reads it.

  The reserved subtree is readable through this verb on purpose, which is what
  lets a check compare a configuration file with the answer folded from it. -/
  | document (path : String)
  /-- Write what one building's runs may reach into that building's own layer.

  Only `container.cpu_millis` travels as a varying number, because it is the one
  figure in `SandboxLimits` that a person types a number into after fuel retired:
  everything else this frame carries is sent at a fixed value so that two writes
  differ in one fact. -/
  | configureBuilding (addr : String) (cpuMillis : Nat) (idem : IdemKey)
  /-- Everything this person settled about their own reading of the city,
  answered whole.

  The file it is folded from is the person's rather than the city's, so this
  is the one query whose answer says nothing about the directory the city
  lives in. -/
  | preferences
  /-- Settle how the pages look, one named fact at a time, which is all the
  wire takes.

  Only the sans-serif stack travels as a value worth telling two writes
  apart by; every other field of the appearance is sent at a fixed posture,
  for the reason `configureBuilding` sends only a budget. A stack is free
  text a person types, which is what makes it the field a sequence of writes
  can be read back through without parsing the file. -/
  | putAppearance (sansStack : String) (idem : IdemKey)
  | createBuilding (addr : String) (template : Template) (idem : IdemKey)
  | dispatch (addr : String) (session : String) (idem : IdemKey)
  | halt (scope : Scope) (idem : IdemKey)
  | release (scope : Scope) (idem : IdemKey)
  /-- Ask for a building's work as one batch — a verb the wire spells and
  the city does not perform. -/
  | batchByBuilding (addr : String) (idem : IdemKey)
  /-- Ask a base URL what it serves, and attach nothing. -/
  | probeEndpoint (name : String) (baseUrl : String) (dialect : Dialect) (idem : IdemKey)
  /-- Register a base URL, admitting the model ids named.

  The ids are named rather than left empty because a probe that reached nothing
  refuses an attachment that declared none: the city would have no model id to
  call, and this adversary attaches to endpoints nothing answers on. They travel
  as ticked rows, and the typed ids the wire carries beside them are empty. -/
  | attachEndpoint (name : String) (baseUrl : String) (dialect : Dialect)
      (admit : List String) (idem : IdemKey)
  /-- Point the `main` tag at one model of an attached endpoint.

  `ceiling` absent is a person who left the output ceiling box empty, which is
  the case the whole ladder in `gateway::provider::ceiling` exists to answer. -/
  | selectModel (endpoint : String) (model : String) (ceiling : Option Nat) (idem : IdemKey)

/-- What the door said.

`quiet` is a third outcome and deliberately not a synonym for acceptance. The
door prints what arrives before the city has been silent for a window, so a
command still being served looks exactly like a command that produced nothing.
Collapsing the two is how a refused action gets read as a successful one;
`Tools/adversary/Spec.lean` section 4 records the measurement that found this. -/
inductive Answer where
  | accepted (frames : List Frame)
  | denied (complaint : Complaint)
  | quiet

instance : ToString Answer where
  toString
    | .accepted frames => s!"Accepted {frames.map toString}"
    | .denied complaint => s!"Denied {complaint}"
    | .quiet => "Quiet"

/-- How long the door waits for the city to go silent, for a command that
can end no other way.

The client returns only after this much silence, so the window is paid in full
by every such command — the first draft set it above the product's longest
synchronous path (`PROBE_TIMEOUT_MS`, 15 s) and thereby charged thirty seconds
for a command that answers in one millisecond.

What makes a short window honest is that no verb this adversary drives touches a
slow path: the model never attaches an endpoint, and every command it sends is
answered off local disk over loopback. The slow path's own hazard is asserted by
`Sprawling.Model` having no action that walks it rather than by waiting for one.

Measured rather than guessed: every such command answered inside one millisecond
on an idle machine of the class this was written on, so 250 ms is three orders
of margin and still two hundredths of the first draft's cost. -/
def quietMillis : Nat := 250

/-- The longest the door waits for a call that ends on its own answer.

Paid in full only by a city that says nothing at all, so its length costs a
passing run nothing; it is twenty times the 250 ms that answers on a machine
busy compiling were measured to overrun (`Tools/adversary/Spec.lean` D9). -/
def answerMillis : Nat := 5000

/-- What ends one call: the reply to a query, the one record a command's
acceptance writes, or the city going silent.

Each verb says which, in `Verb.ending`, because only the asker knows what it is
waiting for: a call that ends on silence reads a slow answer as no answer, and
on a busy machine that turned an answering city into a finding
(`Tools/adversary/Spec.lean` D9). -/
inductive Ending where
  | reply
  /-- The record's kind, spelled as `EventKind` serialises it, which is the
  spelling `call --until` reads. -/
  | record (kind : String)
  | silence

/-- Which frame ends the call that carries this verb.

A command is given a record only when its acceptance always writes exactly one
kind: `dispatch` writes as many as the run does, the endpoint verbs answer from
the network, and a preference is the person's and writes nothing to the
city's history. -/
def Verb.ending : Verb → Ending
  | .cityView => .reply
  | .endpointView => .reply
  | .buildingView _ => .reply
  | .document _ => .reply
  | .preferences => .reply
  | .configureBuilding .. => .record "building_configured"
  | .createBuilding .. => .record "building_created"
  | .halt .. => .record "city_halted"
  | .release .. => .record "city_halted"
  | .putAppearance .. => .silence
  | .dispatch .. => .silence
  | .batchByBuilding .. => .silence
  | .probeEndpoint .. => .silence
  | .attachEndpoint .. => .silence
  | .selectModel .. => .silence

/-- The arguments of `call` that say when it stops listening. -/
private def Ending.listening : Ending → Array String
  | .reply => #["--quiet-ms", toString answerMillis]
  | .record kind => #["--quiet-ms", toString answerMillis, "--until", kind]
  | .silence => #["--quiet-ms", toString quietMillis]

/-- The JSON one verb travels as.

Encoded through `Lean.Json` rather than by pasting strings together: a frame
this adversary built by hand and got subtly wrong would be reported as a refusal
by the city, and a refusal that came from a typo here is indistinguishable from
one the product owed. -/
def Verb.frame : Verb → String
  | .cityView => query "city_view"
  | .endpointView => query "endpoint_view"
  | .buildingView addr => asked "building_view" [("addr", .str addr)]
  | .document path => asked "document" [("at", .str path)]
  | .configureBuilding addr cpuMillis idem =>
    command "configure_building"
      [ ("addr", .str addr)
      , ("sandbox", Json.mkObj
          [ ("shell", Json.bool false)
          , ("container", Json.mkObj
              [ ("image", .str ("sha256:" ++ String.ofList (List.replicate 64 'a')))
              , ("user", Json.num (JsonNumber.fromNat 1000))
              , ("cpu_millis", Json.num (JsonNumber.fromNat cpuMillis))
              , ("memory_bytes", Json.num (JsonNumber.fromNat 67108864))
              , ("pids", Json.num (JsonNumber.fromNat 64)) ])
          , ("env_passthrough", Json.arr #[])
          , ("trusted", Json.arr #[]) ])
      , ("mcp", .null)
      , ("desktop", .null)
      , ("idem", .str idem.value) ]
  | .preferences => query "preferences"
  | .putAppearance sansStack idem =>
    command "put_preferences"
      [ ("patch", Json.mkObj
          [ ("appearance", Json.mkObj
              [ ("lighting", .str "system")
                -- `custom` because a stack is read only for the face that
                -- says the person wrote one; any other face makes this
                -- field a value the product is free to drop.
              , ("sans", .str "custom")
              , ("mono", .str "maple")
              , ("sans_stack", .str sansStack)
              , ("mono_stack", .str "")
              , ("body_px", Json.null)
              , ("density", .str "comfortable")
              , ("chroma", .str "full")
              , ("motion", .str "system") ]) ])
      , ("idem", .str idem.value) ]
  | .createBuilding addr template idem =>
    command "create_building"
      [ ("addr", .str addr), ("template", .str template.name), ("rules", .null)
      , ("source", .null), ("idem", .str idem.value) ]
  | .dispatch addr session idem =>
    command "dispatch"
      [ ("addr", .str addr)
      , ("task", .str "say something")
      , ("goal", .str "an answer")
      , ("policy", Json.mkObj
          [ ("mode", .str "work")
          , ("write", .str "full")
          , ("admit", .str "standing")
          , ("landing", .str "ordinary") ])
      , ("idem", .str idem.value)
      , ("session", .str session)
      , ("effort", .null) ]
  | .halt scope idem => command "halt" [("scope", scopeValue scope), ("idem", .str idem.value)]
  | .release scope idem => command "release" [("scope", scopeValue scope), ("idem", .str idem.value)]
  | .batchByBuilding addr idem =>
    command "batch_by_building" [("addr", .str addr), ("idem", .str idem.value)]
  | .probeEndpoint name baseUrl dialect idem =>
    command "probe_endpoint"
      ([("name", .str name)] ++ entered baseUrl dialect ++ [("idem", .str idem.value)])
  | .attachEndpoint name baseUrl dialect admit idem =>
    command "attach_endpoint"
      ([("name", .str name)] ++ entered baseUrl dialect
        ++ [ ("admit", .arr (admit.map Json.str).toArray)
           , ("named", .arr #[])
           , ("idem", .str idem.value) ])
  | .selectModel endpoint model ceiling idem =>
    command "select_model"
      [ ("endpoint", .str endpoint)
      , ("model", .str model)
      , ("tag", .str "main")
      -- Null is how the wire spells "nobody stated a window", which is what a
      -- person who picked a model from a list and typed nothing sends; the
      -- window is a nonzero count whenever it is stated at all.
      , ("context_tokens", Json.null)
      , ("max_output_tokens", tokensOrNull ceiling)
      -- Null is "the person said nothing about what the model accepts": the
      -- catalogue and the preset table answer, as the settings page leaves it.
      , ("input", Json.null)
      , ("idem", .str idem.value) ]
where
  /-- Every question goes out under id 1: this adversary reads an answer by the
  query name it carries, so the id is never read back. -/
  ask (query : Json) : String :=
    (Json.mkObj [("ask", Json.mkObj [("ask_id", Json.num (JsonNumber.fromNat 1)), ("query", query)])]).compress
  query name := ask (.str name)
  /-- A query that carries fields is a tagged object where one that carries
  none is a bare word, which is how serde renders the two kinds of variant. -/
  asked name fields := ask (Json.mkObj [(name, Json.mkObj fields)])

  command name fields := (Json.mkObj [("command", Json.mkObj [(name, Json.mkObj fields)])]).compress
  tokensOrNull : Option Nat → Json
    | some tokens => Json.num (JsonNumber.fromNat tokens)
    | none => Json.null
  /-- The five fields a probe and the attachment behind it must agree on.

  Written once because the product reads them into one value for exactly that
  reason: a probe that carried different fields than the attachment would be
  asking one endpoint and registering another. Every tuning figure is absent,
  which is the form nobody opened the advanced section of. -/
  entered baseUrl dialect :=
    [ ("base_url", Json.str baseUrl)
    , ("dialect", Json.str (Dialect.name dialect))
    , ("secret", Json.null)
    , ("auth_header", Json.null)
    , ("tuning", Json.mkObj
        [ ("accounts", Json.null)
        , ("label", Json.null)
        , ("timeout_ms", Json.null)
        , ("request_max_retries", Json.null)
        , ("stream_idle_timeout_ms", Json.null)
        , ("headers", Json.arr #[])
        , ("overrides", Json.arr #[])
        , ("proxying", Json.null) ]) ]
  /-- A scope is a bare word or a one-field object, which is how serde renders
  an enum whose variants differ in whether they carry anything. -/
  scopeValue : Scope → Json
    | .city => .str "city"
    | .building addr => Json.mkObj [("building", .str addr)]

instance : ToString Verb where
  toString v := v.frame

/-- What running the program produced. -/
private structure Said where
  exitCode : UInt32
  out : String
  err : String

/-- Runs the program and takes both streams.

`IO.Process.output` drains both pipes before it waits, which is the deadlock a
hand-written version has to remember: a pipe left unread keeps the child alive,
so waiting first would hang the pair on any output larger than one buffer. -/
private def capture (binary : System.FilePath) (arguments : Array String)
    (environment : Array (String × Option String) := #[])
    (cwd : Option System.FilePath := none) : IO Said := do
  let out ← IO.Process.output
    { cmd := binary.toString, args := arguments, env := environment, cwd, stdin := .null }
  return { exitCode := out.exitCode, out := out.stdout, err := out.stderr }

/-- Finds the binary, preferring what the caller was told to use.

The justfile builds it and passes the path in `SPRAWLING_BIN`, so there is one
authority for where it is; the fallbacks exist only so that a person poking at
`lake env lean` is not stopped by an environment variable.

Being told a path and not finding one there is a failure, not a skip. Nothing to
drive is a fact about a machine, and skipping is the right answer to it; but a
caller that named a binary has already built it, so an empty answer there means
the name was mangled on the way in — and reporting that as a green run would
report a suite that tested nothing as a suite that passed. -/
def discover : IO (Option Door) := do
  match ← IO.getEnv "SPRAWLING_BIN" with
  | some path =>
    match ← pick [path] with
    | some door => return some door
    | none =>
      throw <| IO.userError <|
        s!"SPRAWLING_BIN names no file: {path}\n" ++
        "  On Windows this is usually a POSIX path a shell expanded; " ++
        "pass one this program can open."
  | none => pick (["debug", "release"].flatMap flavours)
where
  flavours profile :=
    [ s!"target/{profile}/sprawling", s!"target/{profile}/sprawling.exe" ]
  pick : List String → IO (Option Door)
    | [] => return none
    | candidate :: rest => do
      if ← System.FilePath.pathExists candidate then
        return some { binary := candidate }
      else
        pick rest

/-- The installed binary's status text; a failed command is a failed check. -/
def Door.status (door : Door) : IO String := do
  let said ← capture door.binary #["status"]
  if said.exitCode != 0 then
    throw <| IO.userError s!"status failed (exit {said.exitCode}): {said.err}"
  return said.out

private def testHome (home : System.FilePath) : Array (String × Option String) :=
  #[("USERPROFILE", some home.toString), ("HOME", some home.toString)]

private def raisedLedger (output : String) : Option System.FilePath := do
  let heading := "city raised: ledger at "
  let line ← (output.splitOn "\n").find? (·.startsWith heading)
  let rest := (line.drop heading.length).toString
  let separator := " (genesis seq "
  let seq :: tail :: earlier := (rest.splitOn separator).reverse | none
  let path := separator.intercalate (tail :: earlier).reverse
  let seq := seq.trimAscii.toString
  if !path.isEmpty && seq.endsWith ")" && (seq.dropEnd 1).toString.toNat?.isSome then
    some ⟨path⟩
  else
    none

#guard
  (raisedLedger "city raised: ledger at /tmp/check (genesis seq 1)/.sprawling/ledger (genesis seq 0)").map
    System.FilePath.toString == some "/tmp/check (genesis seq 1)/.sprawling/ledger"

/-- Raises a city's private state and returns the directory named by init. -/
def Door.raise (door : Door) (workspace home : System.FilePath) : IO System.FilePath := do
  let said ← capture door.binary #["init", workspace.toString] (testHome home)
  if said.exitCode != 0 then
    throw <| IO.userError s!"a city could not be raised (exit {said.exitCode}): {said.err}"
  let some ledger := raisedLedger said.out
    | throw <| IO.userError "sprawling init did not report the new ledger path"
  let some city := ledger.parent >>= (·.parent)
    | throw <| IO.userError s!"the reported ledger path has no city directory: {ledger}"
  if !(← ledger.isDir) then
    throw <| IO.userError s!"sprawling init reported a ledger directory that does not exist: {ledger}"
  return city

/-- Runs a playback command as a person, with their home and working directory. -/
def Door.playback (door : Door) (home cwd : System.FilePath) (args : Array String) : IO String := do
  let binary ← IO.FS.realPath door.binary
  let said ← capture binary (#["playback"] ++ args) (testHome home) (some cwd)
  if said.exitCode != 0 then
    throw <| IO.userError s!"playback {args} in {cwd} failed (exit {said.exitCode}):\n{said.out}\n{said.err}"
  return said.out

/-- A stream being emptied for as long as the city lives, with its tail kept.

A served city narrates on both of its streams, and an unread pipe stops being a
pipe once the operating system's buffer fills: the city blocks inside `write`
and answers nothing further. That failure arrives as a city which served for a
while and then went silent, which reads exactly like a product defect and is
not one.

The tail rather than the whole: diagnostics are wanted only to explain a
failure, and a city that ran for a thousand actions would otherwise be held in
memory in full. -/
private partial def siphon (stream : IO.FS.Handle) (kept : IO.Ref ByteArray) : IO Unit := do
  let chunk ← stream.read 4096
  if chunk.isEmpty then
    return ()
  kept.modify fun held =>
    let joined := held ++ chunk
    joined.extract (joined.size - min joined.size 8000) joined.size
  siphon stream kept

/-- Keeping a tail can cut a character in half, so the first bytes are dropped
until what is left decodes. At most three are ever dropped, because that is the
longest a UTF-8 sequence's continuation can be. -/
private def decodeTail (bytes : ByteArray) : String :=
  ([0, 1, 2, 3].findSome? fun dropped =>
    String.fromUTF8? (bytes.extract dropped bytes.size)).getD ""

private def drained (stream : IO.FS.Handle) : IO (IO String) := do
  let kept ← IO.mkRef ByteArray.empty
  let _ ← IO.asTask (siphon stream kept) .dedicated
  return do pure (decodeTail (← kept.get))

/-- The pipes a served city is given. -/
def servedStdio : IO.Process.StdioConfig :=
  { stdin := .piped, stdout := .piped, stderr := .piped }

/-- How a served process is asked to close in order (Tools/adversary/Spec.lean D8). -/
inductive Closing where
  /-- `kill -s INT` to the city itself, which only macOS and Linux can send. -/
  | interrupt
  /-- The line `close` to the launcher, which sends Ctrl-Break to the city's
  own process group. -/
  | launcher

/-- A city that is being served, how it is asked to close, and the tail of what
it complained about. -/
structure Serving where
  child : IO.Process.Child servedStdio
  closing : Closing
  said : IO String

/-- The variable that keeps a served city's key file where this process's
`sprawling call` looks for it, when the home override would otherwise move it:
only on Linux, and only when the runtime directory is the home's cache. -/
private def runtimePinned : IO (Array (String × Option String)) := do
  if System.Platform.isWindows || System.Platform.isOSX then
    return #[]
  if (← IO.getEnv "XDG_RUNTIME_DIR").isSome || (← IO.getEnv "XDG_CACHE_HOME").isSome then
    return #[]
  match ← IO.getEnv "HOME" with
  | some own => return #[("XDG_CACHE_HOME", some s!"{own}/.cache")]
  | none => return #[]

/-- Starts serving a city, and hands back the process still running.

The caller owns its death. `--no-console` matters: without it the process reads
stdin, and a test harness has no keyboard to give it.

**`home` is given because this product keeps one layer outside every city.**
What a person settles about their own reading of the city lives in
`<home>/.sprawling/config.toml`, and a served city finds that directory by
reading `USERPROFILE` and then `HOME`. Both are pointed at a throwaway
directory here, so a property about the person's layer writes into the ground
it was raised on rather than into the configuration of whoever is running this
suite. Overriding only one of the two would leave the answer to the platform.

**Moving the home must not move the key file.** Every caller presents a
credential, on loopback too, and this door presents none of its own: `call`
reads the native key the served city wrote for its port, as a program a person
runs on that machine does. So the city and this process must agree on the
per-user runtime directory. `%LOCALAPPDATA%` and `$TMPDIR` are inherited and do
not move; on Linux the city falls back to `$HOME/.cache` when neither
`XDG_RUNTIME_DIR` nor `XDG_CACHE_HOME` is set, and the home override would then
move it away from the one `call` reads, so `runtimePinned` names this process's
own cache directory for it. -/
def Door.serve (door : Door) (city : System.FilePath) (port : Port)
    (home : System.FilePath) : IO Serving := do
  let served := #["serve", city.toString, s!"127.0.0.1:{port}", "--no-console"]
  let (cmd, args, closing) := match door.launcher with
    | some launcher => (launcher.toString, #[door.binary.toString] ++ served, Closing.launcher)
    | none => (door.binary.toString, served, Closing.interrupt)
  let child ← IO.Process.spawn
    { cmd, args
    , env := testHome home ++ (← runtimePinned)
    , stdin := servedStdio.stdin
    , stdout := servedStdio.stdout
    , stderr := servedStdio.stderr }
  let _ ← drained child.stdout
  let said ← drained child.stderr
  return { child, closing, said }

/-- Stops a served city and waits for it to be gone.

Waiting matters on Windows, where a terminated process holds its port for as
long as it is unreaped, and the next ground would then find it busy. -/
def Serving.hangUp (serving : Serving) : IO Unit := do
  try serving.child.kill catch _ => pure ()
  let _ ← serving.child.wait
  return ()

/-- The refusal the client made on its own behalf, printed as text.

Two lines, shaped `E_CODE: cannot ACTION on SUBJECT` and `recovery: ...`. Read
positionally rather than by a regular expression, because what is wanted is the
code and the fact that a way forward was offered, and inventing a parser for the
sentence would make this adversary depend on its wording. -/
private def localRefusal (said : String) : Option Complaint :=
  match said.splitOn "\n" with
  | [] => none
  | headline :: rest =>
    match headline.splitOn ":" with
    | code :: remainder :: more =>
      if code.startsWith "E_" then
        some { code := ⟨code.trimAscii.toString⟩
             , action := ((remainder :: more).intersperse ":" |> String.join).trimAscii.toString
             , subject := ""
             , recovery := recoveryIn rest
             , retry := "no" }
      else none
    | _ => none
where
  recoveryIn lines :=
    match lines.find? (·.startsWith "recovery:") with
    | some line => (line.drop 9).trimAscii.toString
    | none => ""

/-- Sorts what came back into the three things it can mean.

A welcome on its own is silence: the handshake proves the city is there and says
nothing about the command that followed it. So is a log line, for the same
reason and one more — a city narrates its refusals on that channel as well as
answering them on this one, so counting narration as an answer would report a
command the city never took as one it took.

There are two refusal channels and they mean different things. A `refusal` frame
on stdout is the city's judgement. A plain-text `AxError` on stderr is the
client's own: the frame was rejected before a socket was opened, which is how
`put_secret` is refused — its wire carrier is uninhabited, so the value cannot
be decoded at all. Both are refusals to the caller, and collapsing them would
lose the fact that one never reached the city. -/
private def interpret (local' : Option Complaint) (frames : List Frame) : Answer :=
  match refusalOf frames with
  | some complaint => .denied complaint
  | none =>
    match local' with
    | some complaint => .denied complaint
    | none =>
      match frames.filter (fun frame =>
          match frame with
          | .welcomed _ => false
          | .logged _ _ => false
          | _ => true) with
      | [] => .quiet
      | answered => .accepted answered

/-- Who wrote the frame, which decides what a refused command line means.

`sprawling call` exits 2 for its command line, and a frame it cannot read is part
of its command line: the client parses the frame before it opens a socket. A
frame this adversary encoded from a `Verb` is meant to be readable, so a refusal
there is this adversary's own mistake and throws. A frame written by hand to be
refused has earned exactly that refusal, and it is the answer. -/
private inductive Author where
  | encoded
  | byHand

/-- Sends one frame and sorts what came back.

A refusal is an answer. A line that will not parse is not: it means the wire has
changed shape, so this throws rather than reporting a green test against a
program it can no longer read. -/
private def Door.say (door : Door) (port : Port) (frame : String) (ending : Ending)
    (author : Author) : IO Answer := do
  let said ← capture door.binary
    (#["call", frame, "--at", s!"127.0.0.1:{port}"] ++ ending.listening)
  if said.exitCode == 2 then
    match author, localRefusal said.err with
    | .byHand, some complaint => return .denied complaint
    | _, _ => throw <| IO.userError s!"the door refused the invocation: {said.err}"
  let lines := said.out.splitOn "\n" |>.filter (fun line => !line.trimAscii.toString.isEmpty)
  let frames ← lines.mapM fun line =>
    match decodeFrame line with
    | .ok parsed => pure parsed
    | .error reason =>
      throw <| IO.userError <|
        s!"the door answered in a shape this adversary cannot read: {reason}\n" ++
        s!"  asked: {frame}\n" ++
        s!"  said:  {line.take 400}"
  return interpret (localRefusal said.err) frames

/-- Sends a frame written out by hand, for the checks whose point is that the
door refuses to carry it.

It ends on silence because a frame written by hand names no verb to ask what
it waits for; a query among them still returns on its reply, which `call`
decides from the frame itself. -/
def Door.askRaw (door : Door) (port : Port) (frame : String) : IO Answer :=
  door.say port frame .silence .byHand

/-- How many times a command is sent again while the city is still proving the
history it opened from, and how long it waits between two sends.

A served city answers queries at once and refuses commands with
`E_HISTORY_UNPROVEN` until its proof of the Ledger is done; its recovery says to
send the same frame again. The refusal comes before the idempotency key is
judged, so the frame that is finally taken is taken once. Forty sends fifty
milliseconds apart cover two seconds, which is three orders above the proof of
the few lines a ground's city holds. -/
def unprovenRetries : Nat := 40
def unprovenPauseMillis : UInt32 := 50

/-- Asks one question of one city, and sends a command again while the city is
still proving its history, because that refusal asks for exactly this. -/
def Door.ask (door : Door) (port : Port) (verb : Verb) : IO Answer :=
  untilProved unprovenRetries
where
  untilProved : Nat → IO Answer
    | 0 => door.say port verb.frame verb.ending .encoded
    | left + 1 => do
      match ← door.say port verb.frame verb.ending .encoded with
      | .denied complaint =>
        if complaint.code.value == "E_HISTORY_UNPROVEN" then
          IO.sleep unprovenPauseMillis
          untilProved left
        else
          return .denied complaint
      | answer => return answer

/-- Verifies a chain offline, the way `just replay` does.

`Except.error` is the refusal's first line; `Except.ok` is how far the chain
ran. Strictly read-only, which is what makes it safe to point at a ledger a city
is still writing. -/
def Door.verify (door : Door) (ledger : System.FilePath) : IO (Except String Nat) := do
  let said ← capture door.binary #["replay", ledger.toString]
  if said.exitCode == 0 then
    -- "chain verified: 4 line(s), tail seq 3"
    return .ok (tailSeq said.out)
  else
    return .error (firstLine said.err)
where
  firstLine text :=
    match text.splitOn "\n" with
    | line :: _ => line.trimAscii.toString
    | [] => "the door refused without saying why"
  tailSeq text :=
    match (text.trimAscii.toString.splitOn " ").reverse with
    | final :: _ => (final.trimAscii.toString.toNat?).getD 0
    | [] => 0

end Sprawling
