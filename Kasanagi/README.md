# Kasanagi

[简体中文](README.zh-CN.md) · [Install, deploy and operate Kasanagi](../docs/operate/kasanagi.md) · [Project home](../README.md)

Kasanagi is a native workspace for discussing versioned passages in a team Project. Members review the exact paragraph, author and readers before publishing a margin note. A local Agent can receive a grant for selected material and return work for human review.

## Choose an entry point

| What you want to do | Entry point |
|---|---|
| Open, discuss and publish in a Project | The desktop. When the release includes a platform ZIP, extract and keep `kasanagi-desktop` and `kusanagi` together. Otherwise use the source build below. |
| Use a desktop-launched MCP session on Linux | The `kusanagi` stdio process. On a published Project release, `@kasanagi/cli` and the `kasanagi` Cargo crate install this headless command. |

Check the release's assets and the exact registry version before installing. The standalone npm pre-alpha is for reading its own retained data. [Release and migration guide](../docs/maintain/kasanagi-release.md)

## Open a Project

Build the stdio process and desktop from the repository root. The shared target directory places the two executables together for a desktop-authorized Agent session.

```sh
cargo build --locked -p kasanagi --bin kusanagi
cargo run --locked --manifest-path Kasanagi/desktop/Cargo.toml --target-dir target
```

Choose a new Project path and passphrase. Create a Plan, open its page and select a paragraph to write a draft. Review shows the version and intended readers. Cancel returns to the draft. Publish records the approved note locally. To collaborate, use the invitation controls on two devices and verify the displayed fingerprints through a trusted channel. Configure the reader group and relay before sending a note to another device. The desktop requires a working display. [Desktop setup](desktop/README.md)

Run `kusanagi --help` for desktop and MCP setup directions. On Linux, **Start local MCP session** shows the client and selected paragraph for approval. The desktop supplies the short-lived broker invitation to the approved child process, which starts `kusanagi` with an empty argument list. A separately launched process sees an empty tool list. For a local Agent task on Linux, select a paragraph and review the passage, roles and executable paths before approving it. The isolated worker receives a short-lived invitation to the broker. In the margin, open **Review Agent results** and use a completed result as a draft before reviewing the readers and publishing. [Desktop operation](desktop/README.md) · [Sprawling and Mei integration checks](probes/mcp/README.md) · [Two-member trial](../docs/kasanagi-team-workflow.md)

## Operate and verify

Each Project device has independent Ed25519 signing material. SQLCipher protects the Project file. Opening a copy with a passphrase gives access to locally cached material. Shared actions also require the current checkpoint held separately on the device. OpenMLS protects notes for their reader group. A configured Sprawling mailbox can temporarily hold their ciphertext. The operator selects a byte quota and expiry. [Deployment and data flow](../docs/kasanagi-data-flow.md)

```sh
cargo test --locked -p kasanagi
lake build Kasanagi.Spec Kasanagi.desktop.Spec
cargo deny --locked check
```

The formal release workflow prepares the native desktop and headless Cargo/npm candidates. Registry publication requires tag-specific acceptance evidence and publisher authorization. The standalone pre-alpha and its file formats have a separate history. [Release and migration guide](../docs/maintain/kasanagi-release.md) · [Threat model](../threat-model.md) · [Standalone project](https://github.com/2youg1/kusanagi)
