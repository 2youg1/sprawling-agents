-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

/-!
# mei::agent 的反馈模型

本模型只描述 `Mei/src/agent.rs` 的串行控制面：一个可变 Messages 历史、一次响应、
一波预检、顺序执行与追加。HTTP、Python 异常、进程死亡的外部效果不在模型内；
`Exec` 返回 `none` 表示私有信道或解释器死亡，此时允许此前效果已经发生，但不伪造
完整的 tool-result 消息。模型检查已解码的调用名与 ID 语法，Rust 实现另检查 JSON 封装和参数类型。
-/

namespace Mei.Agent

inductive Role where
  | user | assistant
  deriving DecidableEq, Repr

/-- 一次 python 调用的模型可见结果：文本捕获与零个或多个 base64 图片。 -/
structure Output where
  text : String
  images : List String
  deriving DecidableEq, Repr

def Output.onlyText (text : String) : Output := ⟨text, []⟩

inductive Block where
  | text (body : String)
  | thinking (body signature : String)
  | python (name id code : String)
  | client (name id code : String)
  | server (name : String)
  | result (id : String) (output : Output)
  | toolError (id : String) (message : String)
  deriving DecidableEq, Repr

inductive Content where
  | string (text : String)
  | items (blocks : List Block)
  deriving DecidableEq, Repr

structure Message where
  role : Role
  content : Content
  deriving DecidableEq, Repr

abbrev History := List Message

inductive Stop where
  | endTurn | toolUse | pauseTurn | maxTokens | other
  deriving DecidableEq, Repr

structure Response where
  stop : Stop
  content : Content
  deriving DecidableEq, Repr

structure Call where
  name : String
  id : String
  code : String
  deriving DecidableEq, Repr

/-- `server_tool_use` 不进入客户端工具波；其它客户端块按名称参与整波预检。 -/
def Block.call : Block → Option Call
  | .python name id code => some ⟨name, id, code⟩
  | .client name id code => some ⟨name, id, code⟩
  | .text _ | .thinking _ _ | .server _ | .result _ _ | .toolError _ _ => none

def Content.calls : Content → List Call
  | .string _ => []
  | .items blocks => blocks.filterMap Block.call

def Content.text : Content → String
  | .string text => text
  | .items blocks => blocks.foldr (fun block rest =>
      match block with
      | .text body => body ++ rest
      | _ => rest) ""

def distinctIds : List String → Bool
  | [] => true
  | id :: rest => !rest.contains id && distinctIds rest

def toolIdentifier (value : String) : Bool :=
  !value.isEmpty && value.toList.all (fun c => c.isAlphanum || c == '_' || c == '-')

/-- 可配对的调用须能在 Messages 历史中合法重放，且每个 ID 在该波中唯一。 -/
def pairableWave (calls : List Call) : Bool :=
  !calls.isEmpty &&
    calls.all (fun call => toolIdentifier call.id && toolIdentifier call.name && call.name.utf8ByteSize <= 64) &&
    distinctIds (calls.map Call.id)

/-- 只有可配对且整波使用 `python` 的调用才执行。 -/
def validWave (calls : List Call) : Bool :=
  pairableWave calls && calls.all (fun call => call.name == "python")

abbrev Exec := List Call → Option (List Output)

inductive Outcome where
  | again (history : History) (outputs : List Output)
  | answered (history : History) (text : String)
  | failed (history : History)
  deriving DecidableEq, Repr

def Outcome.history : Outcome → History
  | .again history _ => history
  | .answered history _ => history
  | .failed history => history

/-- 当前迭代的 Python 执行效果；被拒绝的工具波没有 Python 效果。 -/
def Outcome.effects : Outcome → List Output
  | .again _ outputs => outputs
  | .answered _ _ | .failed _ => []

def assistant (content : Content) : Message := ⟨.assistant, content⟩

def userResults (calls : List Call) (outputs : List Output) : Message :=
  ⟨.user, .items ((calls.zip outputs).map (fun pair => .result pair.1.id pair.2) )⟩

def toolWaveError : String :=
  "Mei provides only the python tool. Call python with a string code field. No calls in this batch were executed."

def rejectedResults (calls : List Call) : Message :=
  ⟨.user, .items (calls.map (fun call => .toolError call.id toolWaveError))⟩

def retryNotice : Message := ⟨.user, .string toolWaveError⟩

/-- 人的追加指示渲染为 `user: …`，与城侧 Person steer 同一前缀。 -/
def renderSteer (text : String) : String := "user: " ++ text

/-- 把一段 steer 接到最新一条工具结果文本的末尾；已有尾随换行时不再多插一行。 -/
def Output.appendSteer (output : Output) (text : String) : Output :=
  let suffix := renderSteer text
  let body :=
    if output.text.isEmpty then suffix
    else if output.text.endsWith "\n" then output.text ++ suffix
    else output.text ++ "\n" ++ suffix
  ⟨body, output.images⟩

/-- 整波执行完毕后，把已到达的 steers 按到达序接到最后一条结果上；不回写更早的结果。 -/
def landSteers (outputs : List Output) (steers : List String) : List Output :=
  match outputs.reverse with
  | [] => []
  | last :: earlier => (steers.foldl Output.appendSteer last :: earlier).reverse

/-- 不能配对的工具波不写入 Messages 历史。可配对的工具波先追加 assistant，
整波通过预检后才调用 `exec`，返回后把已到达的 steers 接到最新结果。 -/
def step (exec : Exec) (steers : List String) (history : History) (response : Response) : Outcome :=
  let appended := history ++ [assistant response.content]
  match response.stop with
  | .endTurn => .answered appended response.content.text
  | .pauseTurn => .again appended []
  | .maxTokens | .other => .failed appended
  | .toolUse =>
    let calls := response.content.calls
    if validWave calls then
      match exec calls with
      | none => .failed appended
      | some outputs =>
        if outputs.length != calls.length then .failed appended
        else
          let landed := landSteers outputs steers
          .again (appended ++ [userResults calls landed]) landed
    else if pairableWave calls then .again (appended ++ [rejectedResults calls]) []
    else .again (history ++ [retryNotice]) []

/-- 历史只有追加，没有改写；不可配对的响应只追加纠错通知。 -/
theorem history_is_append_only (exec : Exec) (steers : List String)
    (history : History) (response : Response) :
    ∃ suffix, (step exec steers history response).history = history ++ suffix := by
  cases response with | mk stop content =>
  cases stop <;> simp [step, Outcome.history]
  by_cases valid : validWave content.calls = true
  · simp [valid]
    cases ran : exec content.calls with
    | none => exact ⟨[assistant content], rfl⟩
    | some outputs =>
      by_cases same : outputs.length = content.calls.length
      · exact ⟨[assistant content, userResults content.calls (landSteers outputs steers)], by
          simp [same]⟩
      · exact ⟨[assistant content], by simp [same]⟩
  · by_cases paired : pairableWave content.calls = true
    · exact ⟨[assistant content, rejectedResults content.calls], by simp [valid, paired]⟩
    · exact ⟨[retryNotice], by simp [valid, paired]⟩

/-- 不合法的一波返回纠错反馈；执行闭包不会被调用。 -/
theorem invalid_wave_has_no_effects (exec : Exec) (steers : List String)
    (history : History) (content : Content)
    (invalid : validWave content.calls = false) :
    (step exec steers history ⟨.toolUse, content⟩).effects = [] := by
  simp [step, invalid]
  split <;> rfl

theorem rejected_wave_pairs_errors_in_order (exec : Exec) (steers : List String)
    (history : History) (content : Content)
    (invalid : validWave content.calls = false)
    (paired : pairableWave content.calls = true) :
    step exec steers history ⟨.toolUse, content⟩ =
      .again (history ++ [assistant content, rejectedResults content.calls]) [] := by
  simp [step, invalid, paired]

/-- 合法的一波按 content 顺序产出同 ID、同数量的结果；steers 只改最后一条文本。 -/
theorem valid_wave_preserves_call_order (exec : Exec) (steers : List String)
    (history : History) (content : Content)
    (outputs : List Output)
    (valid : validWave content.calls = true)
    (ran : exec content.calls = some outputs)
    (sameLength : outputs.length = content.calls.length) :
    step exec steers history ⟨.toolUse, content⟩ =
      .again (history ++ [assistant content] ++
        [userResults content.calls (landSteers outputs steers)])
        (landSteers outputs steers) := by
  simp [step, valid, ran, sameLength]

/-- `pause_turn` 只回传 assistant，不添加 user，也不执行客户端工具。 -/
theorem pause_reposts_assistant_only (exec : Exec) (steers : List String)
    (history : History) (content : Content) :
    step exec steers history ⟨.pauseTurn, content⟩ =
      .again (history ++ [assistant content]) [] := by
  simp [step]

/-- `max_tokens` 与其它 stop reason 不执行可能截断的调用。 -/
theorem non_continuing_stops_fail (exec : Exec) (steers : List String)
    (history : History) (content : Content) :
    (step exec steers history ⟨.maxTokens, content⟩).effects = [] ∧
    (step exec steers history ⟨.other, content⟩).effects = [] := by
  simp [step, Outcome.effects]

/-- string content 宽容读作一个 text block；写回历史的仍是原来的 string 值。 -/
example (history : History) (exec : Exec) :
    step exec [] history ⟨.endTurn, .string "answer"⟩ =
      .answered (history ++ [assistant (.string "answer")]) "answer" := by
  simp [step, Content.text]

/-- 直接答复是可达的正常出口。 -/
example : (step (fun _ => some []) [] [] ⟨.endTurn, .items [.text "a", .thinking "t" "s", .text "b"]⟩)
    = .answered [assistant (.items [.text "a", .thinking "t" "s", .text "b"])] "ab" := by
  simp [step, Content.text]

/-- 两个调用严格顺序执行是可达的；thinking 与 signature 原样留在 assistant 历史中。 -/
example :
    let content := Content.items [
      .thinking "reason" "signature",
      .python "python" "a" "x = 40",
      .python "python" "b" "x += 2; print(x)"
    ]
    let calls := content.calls
    step (fun _ => some [Output.onlyText "40", Output.onlyText "42"]) [] [] ⟨.toolUse, content⟩ =
      .again [assistant content, userResults calls [Output.onlyText "40", Output.onlyText "42"]] [Output.onlyText "40", Output.onlyText "42"] := by
  native_decide

/-- 第二个调用不合法时，即使第一个合法，整波也没有 Python 副作用。 -/
example (exec : Exec) :
    (step exec [] [] ⟨.toolUse, .items [
      .python "python" "a" "write_file()",
      .client "shell" "b" "rm_file()"
    ]⟩).effects = [] := by
  apply invalid_wave_has_no_effects
  native_decide

/-- 重复 ID 也在副作用之前拒绝。 -/
example (exec : Exec) :
    (step exec [] [] ⟨.toolUse, .items [
      .python "python" "same" "first()",
      .python "python" "same" "second()"
    ]⟩).effects = [] := by
  simp [step, Content.calls, Block.call, validWave, pairableWave, distinctIds, Outcome.effects]

/-- 解释器死亡不伪造完整的 tool-result 消息。 -/
example :
    (step (fun _ => none) [] [] ⟨.toolUse, .items [.python "python" "a" "exit(7)"]⟩)
    = .failed [assistant (.items [.python "python" "a" "exit(7)"])] := by
  native_decide

example :
    (step (fun _ => some []) [] [] ⟨.toolUse, .items [.client "web.search" "valid-id" "q"]⟩) =
      .again [retryNotice] [] := by
  native_decide

example :
    (step (fun _ => some []) [] [] ⟨.toolUse, .items [.client "shell" "bad id" "q"]⟩) =
      .again [retryNotice] [] := by
  native_decide

/-- 文本与图片在同一调用结果中保序，图片不是另一次工具调用。 -/
example :
    let content := Content.items [.python "python" "image" "show_image('one.png')"]
    let visual := Output.mk "opened" ["base64-png"]
    step (fun _ => some [visual]) [] [] ⟨.toolUse, content⟩ =
      .again [assistant content, userResults content.calls [visual]] [visual] := by
  native_decide

/-- Steer 只改最新一条结果的文本；更早结果与图片块保持原样。 -/
example :
    let content := Content.items [
      .python "python" "a" "print(1)",
      .python "python" "b" "show_image('x.png')"
    ]
    let first := Output.onlyText "1\n"
    let second := Output.mk "opened" ["img"]
    let landed := landSteers [first, second] ["narrow the search"]
    step (fun _ => some [first, second]) ["narrow the search"] [] ⟨.toolUse, content⟩ =
      .again [assistant content, userResults content.calls landed] landed ∧
      landed = [first, Output.mk "opened\nuser: narrow the search" ["img"]] := by
  native_decide

/-- 已有尾随换行时，steer 直接接上而不多插空行。 -/
example :
    Output.appendSteer (Output.onlyText "1\n") "prefer metres" =
      Output.onlyText "1\nuser: prefer metres" := by
  native_decide

end Mei.Agent
