/-
This Source Code Form is subject to the terms of the Mozilla Public
License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at https://mozilla.org/MPL/2.0/.
Copyright (c) 2026 2youg1 and the sprawling contributors
-/

namespace Kasanagi.Desktop

/-! 人先解锁 Project，再选段落、写边注、存草稿并核对固定读者。审阅在边注区切换，
保留正文的锚点和滚动位置。界面把键盘焦点交给当前的操作区域。领域服务独自决定授权、
签名、消费和持久性。模型中的 `reviewReady` 和 `published` 是已成功的服务结果。 -/

inductive Focus where
  | projectPath | planTitle | paragraph | composer | audience
  deriving DecidableEq

inductive ReaderState where
  | locked
  | reading
  | composing (anchor : Nat)
  | reviewing (anchor : Nat)
  deriving DecidableEq

inductive Event where
  | opened
  | selected (anchor : Nat)
  | reviewReady
  | cancelled
  | published
  | closed

def apply : ReaderState → Event → Option (ReaderState × Focus)
  | .locked, .opened => some (.reading, .planTitle)
  | .reading, .selected anchor | .composing _, .selected anchor =>
      some (.composing anchor, .composer)
  | .composing anchor, .reviewReady => some (.reviewing anchor, .audience)
  | .reviewing anchor, .cancelled => some (.composing anchor, .composer)
  | .reviewing anchor, .published => some (.composing anchor, .paragraph)
  | _, .closed => some (.locked, .projectPath)
  | _, _ => none

theorem cancellation_restores_editor (anchor : Nat) :
    apply (.reviewing anchor) .cancelled = some (.composing anchor, .composer) := rfl

theorem publication_returns_to_original_paragraph (anchor : Nat) :
    apply (.reviewing anchor) .published = some (.composing anchor, .paragraph) := rfl

theorem editing_cannot_display_a_publication (anchor : Nat) :
    apply (.composing anchor) .published = none := rfl

/- D2. 窄窗顺序排列计划、正文与边注时，打开段落边注要让拿到焦点的草稿输入进入视口；
开始审阅显示审阅开头，取消显示原草稿，发表后显示原段落。切换计划、页面与 Project 后，
同样显示已经取得焦点的输入。把焦点只交给逻辑控件会让用户在看不见的地方输入。窄窗沿
同一个滚动容器定位实际排版的后代；宽窗的正文与边注各自滚动，继续保留正文阅读位置。
原生 AT-SPI 验收查看窄窗中的控件坐标、焦点、实际保存与重开后的草稿。 -/

theorem selection_cannot_change_a_pending_review (before after : Nat) :
    apply (.reviewing before) (.selected after) = none := rfl

/- D1. 关闭运行中任务所属的 Project 或窗口时先请求停止。任务释放其数据库持有权后，
界面继续关闭。之后可以立即重新打开该 Project，且等待退出的过程不占用界面线程。 -/
inductive AgentClose where
  | running | stopping | released
  deriving DecidableEq

def AgentClose.request : AgentClose → AgentClose
  | .running | .stopping => .stopping
  | .released => .released

def AgentClose.mayClose (state : AgentClose) : Bool :=
  decide (state = .released)

theorem agent_close_waits_for_release :
    AgentClose.running.request.mayClose = false ∧
      AgentClose.stopping.request.mayClose = false ∧
      AgentClose.released.mayClose = true := by decide

/-! The trusted Project device panel enrolls a distinct duress phrase only
after the person confirms it and presents the current normal passphrase.
The locked screen uses its existing passphrase field. An accepted duress
phrase never returns a Project or presents any protected content. The UI
distinguishes an incomplete filesystem wipe from a completed device cutoff. -/

/-! A joined device prepares a signed teammate request. The admitting Project
maintainer responds through the trusted membership panel. The requesting device
shows the verified maintainer and every current member fingerprint for explicit
confirmation. The roster updates the local Project member registry. Page reader
selection and reader group enrollment remain separate interactions. -/

/- D3. 保存一页的读者只提交 ProjectStore 的读者事务。成功后回到原段落与原草稿，保留
编辑正文和所选草稿的身份，下次发表审阅从库中重新读取当前读者。选择读者时已保存正文，
读者事务不修订段落或草稿。屏幕阅读器能在同一审阅区读取待发表的正文与每位固定读者的指纹。
被否：把保存读者当成重新打开页面，段落打开会选第一份草稿，同一段有多份草稿时会把此刻在编辑的另一份换掉。 -/

/-! A9 starts from a selected Project page. The person chooses an old archive and
relay copy in the desktop, verifies the backup and preserved stream, selects the
entries and current Project readers, then stages local copies. A Project-local
anonymous label names the old source. The selected page and audience are
checked again in the same storage operation as the copy. The publication and
delivery actions are outside this import state. A screen reader can inspect
each preview excerpt before selection and read the staged excerpt and its
local source label on reopen. -/

/-! 人在选中的段落批注区审核一个本地任务。预览列出逐字输入、实际的 Coordinator、二级角色、Worker 和本地审阅设备。
所选程序的副本在可信端持有，授权后只启动标识与当前已签发范围相符的程序。Coordinator 与二级角色各可消耗一次
已预设的下派；启动器收到可信服务的下派事件后领取子会话。所有角色接受相同的隔离运行限制，程序故障、停止或期限
到达时关闭会话与子程序。任务运行时所选段落显示每个角色最近获准的进度或完成报告。结果审阅显示阶段、主体、
准确的来源版本、获准的 Git OID 和直接子回执。选择完成报告会建立带归属的草稿；人的读者审阅和发表独立进行。
从选区发起、结束、查看结果和取消均保留正文锚点和滚动。 -/

/-! Git 进度从选中页打开仓库摘要，使用本地文件夹选择器或手填的确切路径。预览显示
将写入的摘要、目标页和当前读者，取消保持页段和本地仓库绑定原样。确认通过
`Kasanagi.spec.ProjectStore` D34 核对成功后才增加段落并打开对应的批注区。之后由
独立任务审阅授权该摘要与已批准的修订号。仓库路径留在选择控件，Worker 只有授权的
摘要数据。`Kasanagi/probes/desktop/acceptance.py --repository` 覆盖该入口。 -/

end Kasanagi.Desktop
