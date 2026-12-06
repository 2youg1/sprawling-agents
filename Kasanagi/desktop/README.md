# Kasanagi desktop

The native Project reader uses GPUI Kit 0.12.0 and GPUI Pre 0.3.15. Desktop has its own Cargo workspace and lockfile. It calls the same Project store and authorization library as the headless package.

From the repository root:

```sh
cargo run --locked --manifest-path Kasanagi/desktop/Cargo.toml
lake env lean Kasanagi/desktop/Spec.lean
```

Linux builds need the `pkg-config` development files for FreeType, Fontconfig, xkbcommon, and the X11 or Wayland system libraries. Drawing needs a working display and GPU driver or software Vulkan implementation. The application uses the OS theme and supplies a stacked layout for narrow windows.

Open an encrypted Project file, create a new Project at a new path, or join with invitation cards and an independently verified fingerprint. Trusted opening uses the device’s separate current checkpoint. Cached opening lets a person read and draft while shared actions remain held.

After another device joins, a member can choose **Verify Project teammates** and send the request through their verified channel to the Project owner who admitted them. The owner signs the list under **Invitations** → **Respond to roster request**. The member reviews and confirms the full fingerprints before choosing teammates in **Page readers** and enrolling them in a reader group.

Select a Plan and page, then open a paragraph’s margin. A note stays a draft through review or cancellation. The Publish action sends the reviewed note and fixed readers to the local authorization service. For a fresh delivery checkpoint, readers ask the verified group owner. The owner asks a different active reader. Readers can continue using their local cache while the owner is unavailable. Configure a separate mailbox for each reader group. The relay settings stay in memory while you use that page.

After a trusted reopen, **Resume group ownership** can recover a prepared or attached group that still has its founding device as the sole reader at its original epoch. Once the group has shared membership, resuming ownership uses a fresh peer checkpoint.

If the group owner closes the Project before sending the invitation cards, reopen it and choose **Recover pending invitation** in the same page’s **Page delivery**. Enter the verified device fingerprint, check the displayed recipient and copy the Welcome for that device. The membership update goes to existing readers. After accepting the Welcome, the recipient can return to the same page later, match **Page readers** to the group and explicitly attach it. Delivery starts after attachment.

Use **Repository summary** on a page to choose a local Git checkout and review its summary with the current Page readers. **Add reviewed summary** binds the local Project to that checkout and opens the new paragraph’s margin. A later Agent review uses that exact paragraph and its approved commit. The isolated worker receives scoped metadata while the checkout stays on the host.

The isolated local MCP session requires a matching `kusanagi` executable beside `kasanagi-desktop`. Desktop shows the approved client and selected paragraph before launch. On Linux the worker preflight checks the required bubblewrap namespaces before giving access to the private broker. The approved client receives scope-limited selector metadata and an ephemeral broker invitation in its isolated environment.

Choose **Run local Agent task** on the selected paragraph and enter the task for a Coordinator, Secondary Agent and Worker. For a Git task, select the imported repository summary before entering the instruction. The review shows the exact passage, instruction, approved commit, executables, receiving device and deadlines. The launcher keeps private snapshots of the programs it presents for review. The two parent roles can each request their approved child once, then retrieve and forward its authorized report. The margin shows the latest progress while the task runs. **Review Agent results** shows the holder, task, status, source versions, Git commit and any forwarded child receipt. **Use as draft** is available for completed reports and preserves their attribution and source authorization for the subsequent reader review.

Local role executables receive `KASANAGI_TASK` as JSON with `role`, `task`, `instruction`, `source` and `git_oid` (null when the passage has no approved repository snapshot). The source contains the `page_id`, `paragraph_id` and `revision` accepted by `paragraph_get`. Each executable can start `/bin/kusanagi` with its inherited private session and use `tools/list` to discover its granted actions. The launcher accepts Linux ELF executables and grants them isolated local execution.

The erase confirmation identifies the local Project and stops its desktop-owned MCP session before releasing the store for erasure. Received copies and separately held archives follow their own custody and retention.

After upgrading on Windows, reopen each Project with its regular passphrase and choose **Set duress phrase** to re-enroll any phrase set with an earlier build. The current enrollment binds a specific file on its volume and refuses database copies and hard links at that path.

## Linux native acceptance

The acceptance script drives the real desktop over AT-SPI and X11. It uses a disposable Project, a private D-Bus session and synthetic data. It creates a paragraph, cancels an audience review, closes and reopens the Project, then publishes the preserved draft. The test needs `xvfb-run`, `xdotool`, `xclip`, `dbus-run-session` and `gdbus`.

```sh
cargo build --locked --manifest-path Kasanagi/desktop/Cargo.toml --target-dir target/kasanagi-desktop
xvfb-run -a python3 Kasanagi/probes/desktop/acceptance.py target/kasanagi-desktop/debug/kasanagi-desktop
```

Pass `--repository` to exercise review, cancellation, attachment to a paragraph and refusal of a second checkout. This option uses `git` to build a disposable checkout.

Pass `--legacy-fixture <directory>` with the synthetic fixture from `Kasanagi/release/legacy_fixture.py` to check that a screen reader can inspect both preview excerpts and read only the selected copy and its local source after reopening the Project.

Build the [native MCP probe](../probes/mcp/README.md) and place the matching `kusanagi` beside the tested desktop executable. Pass `--agent-role-executable target/debug/kasanagi-mcp-probe` to the desktop acceptance command to exercise both handoffs, receipt review, adoption, human publication and a Coordinator that exits before returning a result.
