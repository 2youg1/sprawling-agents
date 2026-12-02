# Install, deploy and use Kasanagi

[简体中文](kasanagi.zh-CN.md) · [Kasanagi project](../../Kasanagi/README.md)

Start with a disposable Project. A Project contains Plans, pages and versioned paragraphs. A note is written against one paragraph version and reviewed with its fixed audience. Project membership establishes who a device is. Page readers and the reader group determine what that device can receive.

| What you want to do | Install and deploy | Workflow |
|---|---|---|
| Use Kasanagi as an Agent control surface | Desktop and matching `kusanagi` on the Linux Agent host. Add a mailbox only to send reviewed results to another device. | [Give a local Agent a task and review the result](#1-control-and-converse-with-an-agent) |
| Use Kasanagi for group discussion | Desktop on each device, verified Project invitations, a reader group and a Sprawling mailbox. | [Enroll a teammate and exchange notes](#2-discuss-a-page-with-a-group) |
| Run project management and a software factory | Agent host, a local Git checkout and approved role programs. Keep project execution and Git review on their own paths. | [Turn a plan into reviewed code work](#3-run-project-management-and-a-software-factory) |
| Develop and run an agent company with a team | Deploy the group setup for shared decisions and one approved local Agent setup per team member who runs work. | [Run parallel tasks and review a team delivery](#4-develop-and-run-an-agent-company-with-a-team) |

## Install the desktop and MCP process

If a release includes a Kasanagi desktop ZIP for your platform, verify it and extract the whole archive. Launch `kasanagi-desktop` and keep the matching `kusanagi` beside it. The registry packages `@kasanagi/cli` and `kasanagi` install the headless command. Select an exact released Project version before using either registry. The standalone pre-alpha uses its own data format and migration path. [Release status and migration](../maintain/kasanagi-release.md)

For a registry-only install, verify that the Project version exists and choose one channel. For the 0.19.0 build, once it is published:

```sh
npm view @kasanagi/cli@0.19.0 version
npm install --global @kasanagi/cli@0.19.0
# Or install the same headless entry point from crates.io.
cargo install kasanagi --version 0.19.0 --locked
kusanagi --help
```

For a source evaluation, use the [repository toolchain](../CONTRIBUTING.md#0-development-tools) and the [desktop build and display dependencies](../../Kasanagi/desktop/README.md). From the repository root:

```sh
cargo build --locked -p kasanagi --bin kusanagi
cargo run --locked --manifest-path Kasanagi/desktop/Cargo.toml --target-dir target
```

The local isolated Agent runner uses Linux ELF executables and requires working bubblewrap namespaces. Use the [native MCP probe](../../Kasanagi/probes/mcp/README.md) to check the isolated launcher with synthetic data before configuring your own roles. Run `kusanagi --help` to check the stdio entry point. The Linux desktop starts an approved client with a broker invitation. The client starts `kusanagi` with an empty argument list and sees its authorized tools. A separately launched process sees an empty tool list.

## Open a Project and publish a local note

1. On **Projects**, enter a new **Project file** path and passphrase. Select **Create Project**. Keep the file on this device and open it from the same path on your next visit.
2. Enter a **Plan title**, then **Create plan**. Enter a **Page title**, choose **Create page**, write one paragraph in **New paragraph**, and choose **Add paragraph**.
3. Open the paragraph's margin. Write a note, select **Review readers**, and check the body, paragraph version and **Fixed audience**. Try **Cancel** once and reopen the saved draft. Select **Publish note** when the displayed note and audience match your intent.

This is the local write and review path. Next, decide which devices may read the page and use delivery to reach them.

## Deploy a mailbox for more than one device

1. Install Sprawling on the relay host and start a city. Set up its [HTTP/3 listener](operating.md#choosing-the-route) with a reachable HTTPS name, matching TLS certificate and inbound UDP. Keep the host running for the planned delivery window.
2. Write a private TOML file with a private storage directory and one mailbox per reader group. The capability is a new 32-byte random value encoded as 64 hexadecimal digits. Give it only to the group's devices. Configure quotas and expiry for how long the team needs undelivered notes.
3. Start Sprawling with `KASANAGI_RELAY_CONFIG` set to that file's absolute path. Open the remote door in the city console. On each Kasanagi device open **Page delivery**, then enter the same HTTPS relay origin and mailbox capability. Confirm the certificate through your deployment's trusted channel if you use a pin. [Exact mailbox settings and limits](../kasanagi-data-flow.md#configure-an-optional-mailbox)

A minimal mailbox file looks like this after you supply a real path and capability:

```toml
storage = "/path/to/private/mailboxes"

[mailboxes.first_page]
capability = "<64 hex digits>"
max_bytes = 8388608
ttl_seconds = 86400
```

For a Unix host, set the environment on the serving process, adjusting the paths:

```sh
chmod 600 "/path/to/mailboxes.toml"
KASANAGI_RELAY_CONFIG="/path/to/mailboxes.toml" sprawling up ./cities/relay
```

The mailbox holds ciphertext for fetch until the configured expiry. The Project devices authorize the disclosure and verify received notes. Enter the relay fields again when opening a new delivery view that has no connection details.

## 1 Control and converse with an Agent

1. On the Linux Agent host, open the Project and choose the paragraph containing the instruction. Select **Run local Agent task**. Set absolute paths to the approved Coordinator, Secondary Agent and Worker programs, then enter the task. For example, ask for an excerpt with its source version using the disposable probe.
2. Select **Review task**. Review the selected source, task, executable paths, expiry and the receiving device. Start the task. Follow its progress in the margin or use **Stop Agent task** if you need to withdraw it.
3. Open **Review Agent results**. Read the report, source versions and receipts. Choose **Use as draft** on the completed result, then **Review readers** and **Publish note**. To ask for a follow-up, select the paragraph again and review the new instruction before starting another task.

The launcher controls processes on the device where the desktop runs. To see the reviewed result on another device, use the [group delivery workflow](#2-discuss-a-page-with-a-group). For an interactive remote session with a running Sprawling city, use [RefRain remote access](operating.md#reaching-the-city-from-another-device).

## 2 Discuss a page with a group

1. On the owner's device, use **Invitations** to create an offer card. Send it to the invitee. The invitee opens **Join by invitation** and verifies the owner's fingerprint through a trusted channel they already use. After **Verify and prepare request**, send the request card and confirm the invitee's device fingerprint over the same channel.
2. On the owner, enter the verified invitee fingerprint and request card, then choose **Verify and create admission**. The invitee uses the admission card with **Join Project**, choosing their own Project file and passphrase. Use **Verify Project teammates** to review the owner's signed roster when you need the other member devices in your local reader picker.
3. Have the owner and each invitee create a Plan and a page on their own device for this discussion. Joining establishes Project membership. Access to earlier material needs a separate authorization. On the new page, use **Page readers** to select the verified devices. The owner creates a reader group in **Page delivery**. The invitee creates a device key package there and sends it to the owner. The owner applies it against the verified fingerprint and sends the resulting Welcome to that device. Existing readers receive the separate membership update. On each device apply the appropriate card, match the page readers to the group and choose **Attach group to this page**.
4. Write against a paragraph and **Review readers** before **Publish note**. Choose **Deliver this note** and **Prepare note delivery**. Exchange the requested current checkpoint with the verified peer, paste the response, and select **Verify and continue**. On the recipient use **Prepare to fetch next note** and complete its checkpoint exchange. Open **Received notes** to see the verified paragraph and note. To share the source passage with the first note, select **Include the original paragraph** before reviewing. For a reply, write against a paragraph on your attached page and reference the received note.

A reader requests its checkpoint from the group owner. The owner requests it from another active reader. If that peer is temporarily unavailable, keep the draft or cached copy and complete delivery when they can answer.

## 3 Run project management and a software factory

1. On the Agent host, keep the code in a normal Git repository. In the Project, create a Plan and a page for the work. Open **Repository summary**, choose that checkout, select **Review repository summary**, then **Add reviewed summary**. Check the commit and page readership before attaching it.
2. Put one deliverable and one acceptance condition in the task, such as “fix one failing inventory test and return the diff and test output.” From the imported paragraph use **Run local Agent task**. Review the approved commit and bind the role programs that should coordinate, design and execute the change.
3. Review the Coordinator's report with the forwarded Secondary Agent and Worker receipts. Check the reported commit, diff and tests in a fresh checkout. Adopt the result as a draft for the intended reviewers. Use Git to apply and review the change and the repository's usual PR process to merge it.

For a city that tracks execution and reviewed Git work, [register the project in Sprawling](operating.md#review-and-publish-a-git-project). Start by reproducing the [two disposable coding runs](../../Kasanagi/probes/mcp/README.md#two-disposable-coding-runs) before wiring a live model or production repository. The probe supplies the approved clone and scripted model inside its isolation boundary. Configure and verify those dependencies separately for a real role program.

## 4 Develop and run an agent company with a team

Use one shared Project for decisions and assignment, with separate pages and reader groups when the audience changes. For a first delivery, use two verified member devices and one synthetic repository.

1. Have a human owner enroll both devices and agree on the source commit. Put the agreed requirements and acceptance conditions in a Project page. Each member reviews the version and intended readers on their own device.
2. Split the delivery into two independently checkable briefs. Each member runs their own Coordinator, Secondary Agent and Worker on the reviewed base, with a separate working copy. For longer-running execution, point the corresponding Sprawling project at that Git base and use its plan, rooms and handoffs.
3. Each member checks their own receipts and adopts the report as a draft. Publish the reviewed summary or patch to its approved audience through the group workflow. Have a reviewer apply both proposed changes to a clean checkout and run the combined checks before merging.
4. Record the merged commit and the next decision in the Project. Before the next cycle, review current readers, check that the relevant member device can still answer checkpoint requests, and carry forward the approved handoff.

The [two-member trial](../kasanagi-team-workflow.md) demonstrates this arrangement with Codex and Sprawling as Coordinators and separate Mei Workers. It used a synthetic repository and a scripted local provider. Its desktop and harness integration checks cover different paths.

## Back up, recover and update

Use **Back up Project** to export a separately encrypted copy and hold its passphrase separately. Test restore into a new path with **Restore encrypted backup**. The restored file opens for cached reading and drafting. To resume shared actions, establish current device and reader authority independently of the backup. Keep the old Project and checkpoint until the restored material has been checked. [Project custody and recovery](../kasanagi-data-flow.md#identity-and-reader-scope) · [Import retained pre-alpha history](../maintain/kasanagi-release.md#candidate-checks)
