# Kasanagi

[简体中文](README.zh-CN.md) · [Project home](../README.md)

Kasanagi is a native workspace for discussing versioned passages in a team Project. Members review the exact paragraph, author and readers before publishing a margin note. A local Agent can receive a grant for selected material and return work for human review.

## Open a Project

Build the stdio process and desktop from the repository root. The shared target directory places the two executables together for a desktop-authorized Agent session.

```sh
cargo build --locked -p kasanagi --bin kusanagi
cargo run --locked --manifest-path Kasanagi/desktop/Cargo.toml --target-dir target
```

Choose a new Project path and passphrase. Create a Plan, open its page and select a paragraph to write a draft. Review shows the version and intended readers. Cancel returns to the draft. Publish records the approved note locally. To collaborate, use the invitation controls on two devices and verify the displayed fingerprints through a trusted channel. Configure the reader group and relay before sending a note to another device. The desktop requires a working display. [Desktop setup](desktop/README.md)

Run `kusanagi --help` for desktop and MCP setup directions. Configure a stdio client to launch `kusanagi` with an empty argument list. It discovers an empty tool list until the desktop authorizes a session. On Linux, an approved native worker runs in a restricted environment and receives a short-lived invitation to the local broker. The desktop retains the encrypted store and signing keys. [Sprawling and Mei integration checks](probes/mcp/README.md)

## Operate and verify

Each Project device has independent Ed25519 signing material. SQLCipher protects the Project file. Opening a copy with a passphrase gives access to locally cached material. Shared actions also require the current checkpoint held separately on the device. OpenMLS protects notes for their reader group. A configured Sprawling mailbox can temporarily hold their ciphertext. The operator selects a byte quota and expiry. [Deployment and data flow](../docs/kasanagi-data-flow.md)

```sh
cargo test --locked -p kasanagi
lake build Kasanagi.Spec Kasanagi.desktop.Spec
cargo deny --locked check
```

The formal release workflow prepares the native desktop and headless Cargo/npm candidates. Registry publication requires tag-specific acceptance evidence and publisher authorization. The standalone pre-alpha and its file formats have a separate history. [Release and migration guide](../docs/maintain/kasanagi-release.md) · [Threat model](../threat-model.md) · [Standalone project](https://github.com/2youg1/kusanagi)
