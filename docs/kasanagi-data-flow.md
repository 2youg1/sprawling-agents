# Kasanagi Project data flow

A member joins two independent Projects on the same device. One Project has three members and a page that only two may read. The author queues a margin note offline, then learns that one reader was removed. The author needs to see why the draft is held and who would receive it after fresh authorization. A restored device may retain its previously authorized local material, but it needs independently verified current authority before sending or requesting new key material.

The [root threat model](../threat-model.md) owns asset IDs A01–A46, Project boundaries B23–B33 and planned checks V01–V11. This document identifies the product paths, the trust they require, and the tests a reviewer can rerun. GPUI, the local store and broker, reader-group delivery and the opt-in relay are implemented. External model processing in the diagram requires a separately verified destination. [Kasanagi project entry](../Kasanagi/README.md)

## Product boundaries

```mermaid
flowchart LR
    subgraph Local[Trusted Project endpoint]
        User[Member and GPUI identity review]
        Auth[Project authorization service]
        Keys[Project key custody]
        Store[Project store and outbox]
        Source[Source and destination checks]
        User -->|Intent and identity confirmation| Auth
        Auth -->|Device, membership and reader epoch| Keys
        Auth <-->|Revisions, grant use and queue state| Store
        Store -->|Permitted source versions| Source
        Auth -->|Current grant and recipient scope| Source
        Keys -->|Authorized content protection| Source
    end
    MCP[Scoped stdio MCP client] -->|Bound request and capability| Auth
    Current[Verified member device or equivalent authority] -->|Independent current checkpoint| Auth
    Store -->|Eligible Project archive| Backup[Archive custodian]
    Backup -->|One Project archive| Store
    Source -->|Reader-scoped ciphertext| Relay[Configured relay or object store]
    Relay -->|Ciphertext and delivery state| Peer[Authorized recipient endpoint]
    Source -->|Bound task context| Worker[Authorized Agent or worker]
    Worker -->|Result with source versions| Source
    Source -->|Authorized input and actual destination| Model[Configured model or processor]
```

The local Project service owns authorization and orders durable changes. GPUI records human intent and displays verified identity, reader scope and status. A stdio MCP client proves its capability at the same boundary. The service grants authority after it checks authenticated identity, scope and current state. Claimed names, message text, model outputs and tool results are input data. Trusted endpoint components include local identity review, key custody, authorization, source records and the component performing release. Host integrity and the member’s independent identity check are assumptions. [Planned trust boundaries](../threat-model.md#planned-kasanagi-trust-boundaries)

The optional mailbox runs on the city’s existing WebTransport listener. Project endpoints own membership and content protection. The relay retains ciphertext and its necessary delivery metadata and can delay or lose service. An endpoint tracks an offline queued item, a durable transaction and a delivery acknowledgement as distinct states. [Decided controls](../threat-model.md#decided-controls-and-non-goals)

### Identity and reader scope

- Each member device has its own signing key pair for each Project. The Project identifier, member signing keys, historical content keys and local storage keys have separate purposes. Protocols, exports and diagnostics omit directly comparable global identity fields. The member verifies the first Project key over an existing trusted channel. Local notes, claimed names and verified bindings have independent fields. An invitation has an intended scope, expiry and use record. A replacement device needs its own verified binding. Existing drafts retain the author and reader scope with which they were prepared.
- A page and its attachments have authoritative readers. Restricted material uses key material available only to entitled readers. A membership or reader change updates the authorization checkpoint and the applicable key scope for new content. New member access to history is a separate grant. A recipient may retain previously obtained plaintext or keys.
- Cached copies follow existing authorization and device lock policy. A verified member device or equivalent trusted authority supplies the current Project checkpoint independently of the replayable archive. Until that check succeeds, shared writes, new disclosures and requests for new key material stay held. Recovery uses a single Project archive and separately held recovery material.
- A new device pins the inviting Project maintainer during admission. To add peer identities to its local registry, it reviews a fresh, recipient-bound roster signed by that maintainer. A previously accepted roster generation prevents an earlier signed roster from reinstating a removed member. The MLS group owner is separately pinned when the reader group is created or joined. Readers use that owner for an independent current-epoch checkpoint. The owner compares its live group state with a different active reader. An unexpired response attests the state at signing time.

### Intent, storage and release

- The service binds each capability to its Project, holder, parent grant, task, exact resource and version, permitted readers or actual model destination, tool effect and expiry. Derived outputs carry the versions of all sources available to their run. A handoff or write requires both authority to perform the effect and the destination’s right to receive every source. A child grant can narrow its parent. The trusted service orders cancellation, revocation and the duress cutoff against release.
- Reader revisions, payload changes and changes to the actual destination or effect require a fresh capability. An offline draft can be edited or held locally. A queued request is checked again against current authenticated membership, resources and grant before disclosure. The durable design commits authorization, queue and request-consumption state together where they affect one operation. Retrying the same request after a known success yields its recorded outcome. Reusing its key with a different binding fails. An external effect with an unknown outcome stays pending reconciliation before any resend.
- Storage scope covers the database, WAL and journals, indexes, caches, temporary files, notifications, logs, archives and deletion markers. Retention and deletion apply separately to drafts, published history, relay copies, audit records, deletion markers and backups. Local notes require opt-in for a personal encrypted backup. When key custody or protected storage is unavailable, affected writes and releases stop with a reason the caller can act on.

A user passphrase unlocks SQLCipher. The device keeps a separate local generation, nonce and lock for writes. SQLCipher 4.20.0 includes SQLite 3.54.1. The group state and the staged message commit in one database transaction. Restricted pages use OpenMLS 0.10.0-rc.1 and its libcrux provider. This prerelease pin incorporates fixes required by the dependency audit. Native OS credential-store integration, physical power loss and an external protocol review require separate evidence.

## Configure an optional mailbox

On the Sprawling server, create a private storage directory and an owner-readable TOML file. Set `storage` to the absolute directory path. Under a `[mailboxes.NAME]` table set `capability` to a new 32-byte random secret encoded as 64 hex digits, `max_bytes` to the quota and `ttl_seconds` to the retention period. A quota of 8388608 bytes and an expiry of 86400 seconds configure an 8 MiB mailbox for one day. The server accepts up to 64 mailboxes, 16 MiB and seven days per mailbox. On Unix the configuration file must have no group or other access. Give each reader group a separate mailbox credential and share it through an existing trusted channel.

Set `KASANAGI_RELAY_CONFIG` to the TOML path when starting the city's remote door. In GPUI, enter the HTTPS origin, mailbox capability and optionally the SHA-256 digest of a supported TLS certificate. The native client opens the fixed path `/kasanagi/mailbox/v1` after an explicit send or fetch. Mailbox credentials travel inside TLS. A receipt confirms that the relay accepted the ciphertext. The recipient separately verifies and decrypts it on receipt. [Server protocol](../Sprawling/app/spec/Outside/Mailbox.lean) · [Client protocol](../Kasanagi/spec/Relay.lean)

## Asset references

The boundary column follows the root model’s Project rows. A46 is used by Sprawling’s host settings feature. Custody and scope determine who may see each asset, including when sharing through a derived result or external processor. [Asset inventory](../threat-model.md#asset-inventory)

| ID | Asset | Boundary | Planned data flow or applicability |
|---|---|---|---|
| A01 | Person and offline identity | B24, B27, B28 | An identifying detail in a passage reaches its entitled readers or a separately authorized processor. |
| A02 | Social and project relationships | B23, B24 | An invitation or share reveals what the recipient needs for that Project interaction. |
| A03 | Local identity notes | B23, B30, B31 | A note flows from the member to the local store under the verified Project binding. Personal backup is opt-in. |
| A04 | Visible interface and unsent input | B24, B30, B31 | A member’s view and unsent work remain in local presentation and draft scope until an authorized share. |
| A05 | Independent human intent | B23, B24, B26 | The service records the member’s decision and applies withdrawal or cancellation at release. |
| A06 | Principal and device bindings | B23, B25, B29 | A verified device binding reaches the verifier and authorized Project peers. |
| A07 | Private keys and key state | B23, B25, B29, B31, B33 | Endpoint custody holds identity, content and storage keys for separate roles. Peers get permitted key material. |
| A08 | Verification and confirmation material | B23 | The member, counterpart and verifier receive the verification material required by their roles. |
| A09 | Invitations and session admission | B23, B25 | A scoped invite moves from issuer to intended recipient and is checked against expiry and use. |
| A10 | Recovery and replacement credentials | B25, B31, B33 | Authorized recovery parties hold Project recovery material separately from archives. |
| A11 | Authorization and revocation state | B25, B26, B27, B29, B31, B33 | Current membership, reader scope and revocations govern new key access, release and restored work. |
| A12 | Delegation capability and consumption proof | B26, B27, B33 | A signed grant reaches its holder and verifier. The authority records scoped consumption. |
| A13 | Message and working-page content | B24, B28, B29, B30 | Content flows to authorized readers and processing components. The relay handles its encrypted form. |
| A14 | Attachments and original metadata | B24, B27, B29 | Attachment bytes and permitted metadata pass through the separately checked reference and reader scope. |
| A15 | Plans and commitments | B24 | The page service discloses plans and commitments within the page’s authorized scope. |
| A16 | Versions and change history | B24 | Readers and merge components receive relevant revisions, anchors and conflicts. |
| A17 | Attribution and provenance | B24, B26, B28, B32 | Authorized consumers and reviewers receive author, source and transfer evidence. |
| A18 | Project structure and sharing metadata | B24, B25, B29 | Share services, entitled members and relays receive the structure, recipient or routing information needed for their roles. |
| A19 | Agent memory | B28, B31 | Authorized memory storage and retrieval process approved Project fragments and their source rights. |
| A20 | Derived retrieval material | B28, B31 | Indexes, vectors, caches and summaries inherit source rights, retention and Project scope. |
| A21 | People and agent discussions | B26, B28 | Passages reach participants and Agents authorized to read their full sources. |
| A22 | Model input and execution context | B27, B28 | The authorized model receives selected context within the request and source grants. |
| A23 | Agent task and control state | B26 | The originator and authorized coordinator or worker receive scoped task, progress and cancellation state. |
| A24 | Pending output and evidence | B24, B26, B28 | Results and evidence return along the authorized task path to the member’s draft. |
| A25 | Tool admission and parameter scope | B26 | The executor receives the allowed tool, bound parameters and resource scope. |
| A26 | Executor identity and placement | B26 | The scheduler and assigned worker verify the workload binding and execution location. |
| A27 | External effects and receipts | B26, B27 | An effect crosses the checked release boundary. Its outcome returns to the scoped authority. |
| A28 | External processing destination | B27 | The outbound component checks the actual route, endpoint and declared retention under the grant. |
| A29 | Host and service credentials | B26, B27 | A process or credential proxy receives the credentials required at its authorized boundary. |
| A30 | Transport and delivery state | B29 | Endpoints and configured services see the relevant delivery and transport state. |
| A31 | Observable traffic and inferred links | B29, B30, B32 | Observers may infer links from connection metadata and from information available outside the product. |
| A32 | Relay and edge records | B29 | Configured operators handle necessary routing and queued ciphertext state. |
| A33 | Primary storage and working copies | B24, B28, B29, B31 | Endpoints, services and workers hold the Project copies required for their role. |
| A34 | Temporary copies | B30, B31, B33 | Buffers, clipboard data and temporary files follow their device and retention boundary. |
| A35 | Notifications and external presentation | B30 | The OS and enabled presentation services receive the minimum allowed notification fields. |
| A36 | Diagnostics and telemetry | B30, B32 | Scoped diagnostics reach the permitted operator or processor. Optional telemetry requires its own authority. |
| A37 | Offline, retry and synchronization state | B26, B29, B31, B33 | Endpoints and services keep request, queue, retry, commit and acknowledgement state within each Project. |
| A38 | Archives, deletion and recovery state | B25, B28, B31, B33 | Custodians and restorers handle scoped snapshots, deletion markers and retention dates. |
| A39 | Third-party processing copies | B27, B30, B31, B33 | An authorized external processor receives its approved copy under its own retention boundary. |
| A40 | Supply chain and updates | B32 | Maintainers, builders, signers and publishers handle build inputs, signed artifacts and verification evidence. |
| A41 | Infrastructure and administration | B32 | Assigned operators handle DNS, certificates, hosting and support configuration where enabled. |
| A42 | Governance and audit evidence | B26, B32, B33 | The responsible role receives scoped authority, effect, revocation and recovery evidence. |
| A43 | Resource limits and charges | B26, B27, B32 | The applicable payer, provider and operator see the usage and limits needed for their role. |
| A44 | Emergency authority and response evidence | B33 | Designated responders hold emergency authority and evidence for the declared cutoff and recovery scope. |
| A45 | Continuity and trust-root recovery | B25, B31, B32, B33 | Recovery owners hold scoped dependencies, trust roots, restoration order and continuity evidence. |
| A46 | Privileged host settings and restoration records | B22 | Sprawling’s local settings service and the OS-authorized helper handle these records. The planned Project service has no privileged host-settings flow. |

## Observer visibility

| Observer | Relevant view and limit |
|---|---|
| Current, former or collaborating members | Their authorized plaintext, Project verification keys and records already received. Shared files and writing patterns can connect otherwise distinct Project records. |
| Unverified caller or Agent | Submitted input and admitted responses. An Agent sees loaded context and scoped tools. The trusted service checks each protected destination before release. |
| Relay, storage and network operators | Configured services handle operational metadata. Network observers may see endpoints, sizes, directions and timing. Combined views can support correlation even with independent Project identities. |
| Model provider, push service or other processor | The actual processor can see what reaches its authorized path and associated account or usage data. Its custody bounds retention and deletion. Default notifications omit message content. Reading a page has no undeclared third-party destination in the planned design. |
| Same-account process, device thief or old archive holder | Visibility depends on endpoint integrity, the device’s lock state, storage custody and what the archive contains. A restored endpoint separately authenticates current authority. |
| Maintainer, auditor or responder | Data needed for release, scoped audit or recovery. These roles have distinct authorization and evidence paths. |

A provider with connection records can observe addresses, timing and volume. Members of the same group and its mailbox operator can recognize repeated group or mailbox activity. Per-Project keys limit the stable fields shared across Projects. An observer’s ability to link activity through timing, size, shared material, accounts or service cooperation requires separate evidence for that observer. [Observation and collection limits](../threat-model.md#observation-and-collection-limits)

## Evidence boundary

Reusing a verified standalone signing identity across channels presents a recipient-visible correlation risk. Kasanagi scopes identity to the Project and device. The Rust checks use synthetic inputs. The Lean specification models identity, publication authority and stdio with explicit assumptions. Wire-level disclosure, real deployments and physical persistence require separate integration evidence. [Standalone product](https://github.com/2youg1/kusanagi) · [Lean specification](../Kasanagi/Spec.lean)

On Linux the desktop acceptance used two independent device profiles, a private test mailbox on the real Sprawling listener and a pinned test certificate. It exercised invitation, fingerprint verification, reader selection, MLS Welcome, publish review, relay delivery and receipt. Local create/read/draft operations showed local IPC and zero IP connect/send calls in the collected trace. That observation covers the tested configuration. It does not measure cooperating infrastructure operators or a deployed service. GPUI was exercised through X11 and AT-SPI with a Chinese passage, keyboard navigation and a narrow window.

The Linux worker acceptance exercises the same constrained process launcher as the desktop. It checks that the worker can read the selected passage and return a draft while the host file, listener, environment and inherited file descriptors stay outside the worker. The real Mei adapter is exercised with a local synthetic Messages endpoint. An external model requires independent destination and retention controls. [Worker checks](../Kasanagi/probes/mcp/README.md)

Run the local checks from the repository root.

```sh
cargo test --locked -p kasanagi
lake build Kasanagi.Spec
cargo test --locked --manifest-path Kasanagi/probes/mls/Cargo.toml --features sqlcipher --target-dir target/kasanagi-mls-probe
python3 Kasanagi/probes/storage/recovery.py
```

A Linux x86_64 local release measurement used 40 alternating pairs of 512-byte and 64-KiB paragraphs. Each run created a fresh SQLCipher Project on the same VM and measured the public store operations with a single reader. The unlock measurement followed a close with a warm filesystem cache. The independent local checkpoint remained enabled. Times below are nearest-rank p50 / p95 in milliseconds. They exclude rendering, transport and contention between collaborating devices.

| Operation | 512 bytes | 64 KiB |
|---|---:|---:|
| Create Project | 307 / 641 | 326 / 528 |
| Unlock Project | 122 / 282 | 124 / 220 |
| Save draft | 1.5 / 7.7 | 2.6 / 13.1 |
| Preview | 0.09 / 0.32 | 0.29 / 0.76 |
| Confirm and commit | 4.2 / 13.7 | 7.0 / 13.5 |

The OpenMLS probe uses synthetic plaintext and independent libcrux providers. It verifies decryption for two reader groups, refusal after a reader is removed and distinct credentials in a second Project. For V05, it reconstructs a removed device’s old state from an authenticated Welcome and two signed Commits. The device can read ciphertext it legitimately obtained. Sending and requesting a new key both stop if the checkpoint is missing or if the restored group state differs from a separately verified member device’s current MLS epoch and authenticator. The probe gets the checkpoint directly from that device in process. [OpenMLS reader-group probe](../Kasanagi/probes/mls/README.md)

The [SQLCipher provider probe](../Kasanagi/probes/mls/README.md) stores the standard OpenMLS memory provider’s opaque entries and a draft in one SQLCipher transaction. A rollback removes both writes. After a commit, an independently opened connection can recover the group. The test checks that a different Project key cannot open the store, that an exported backup needs its own key, and that the synthetic marker is absent from the captured database, WAL and encrypted backup. The test supplies keys in process memory. Platform custody, temporary files, OS dumps and physical power loss require separate checks.

The [SQLite recovery probe](../Kasanagi/probes/storage/recovery.py) creates plaintext synthetic databases for two Projects in a temporary directory. A separate writer process exits without cleanup while the files contain WAL frames, once before commit and once after commit. On reopening, the database recovers the complete prior state if the writer exited before commit. If the writer exited after commit, it recovers the new member epoch, held outbox item and receipt together. The probe restores one Project into an empty directory and checks that the other Project’s rows stay out. Restoring A’s coherent old snapshot retains its original queued item. A stand-in checkpoint held outside the archive stops that item from becoming eligible for release. The test passed with SQLite 3.53.1 in Python’s standard library. It exercises process interruption and database recovery. Power loss, authenticated checkpoint distribution and at-rest protection require their own evidence.

| Planned check | Required evidence for a deployable build |
|---|---|
| V01, V07 · Identity and data minimization | Device-generated keys with independently scoped bindings, verified enrollment and replacement, and inspection of Project protocol, export, notification and diagnostic outputs. Check the network destinations used during default reading. |
| V02, V03, V09 · Reader and source limits | A recipient decryption check for a restricted page and attachment, authenticated membership transitions, and outbound checks at real runtime and model destinations. |
| V04, V05, V06 · Release and recovery | Reconciliation of retries at the actual effect, failure and restart around a durable transaction, a separately authenticated recovery checkpoint, and single-Project archive restoration. Verify endpoint queue and receipt status when delivery is disrupted. |
| V08 · Traffic and correlation | Observer-specific evidence from an authorized and representative deployment under a declared observation and operational budget. |
| V10, V11 · Endpoint and operational recovery | Target-OS custody and retained-copy evidence, measured recovery and expiry, effective emergency cutoffs and verified signed build and update provenance. |

The deployable milestone requires protected key storage, reader-specific encryption, a durable transaction under power loss and verification through the intended product surfaces. [Planned acceptance](../threat-model.md#planned-acceptance)
