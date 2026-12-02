# Scoped Sprawling MCP probe

The probe uses Sprawling's production `McpLink` client to start `kusanagi` on standard input and output. The trusted fixture creates two encrypted Projects, grants access to one paragraph, creates a draft and discussion record, delegates a narrower child task, and verifies the returned result with the local Project review service. It also checks that retrying the draft is idempotent, a foreign resource is refused, and revoking the parent removes the child's tools. All fixture data is synthetic.

```sh
cargo build --locked -p kasanagi --bin kusanagi
cargo build --locked --manifest-path Kasanagi/probes/mcp/Cargo.toml --target-dir target
python3 Kasanagi/probes/mcp/isolate.py production \
  target/debug/kasanagi-mcp-probe target/debug/kusanagi
python3 Kasanagi/probes/mcp/isolate.py outside \
  target/debug/kasanagi-mcp-probe target/debug/kusanagi
```

The production lane confirms a private passage import and launches the probe executable using the same worker adapter as the desktop, with a private Unix socket and the scope for that passage. It verifies the allowed draft, refuses another paragraph in the same Project and checks isolation with a host listener, a host-only file and an inherited host file descriptor. It requires `bwrap` and system Python at `/usr/bin/python3`. The `outside` lane runs delegation and review inside separate mount, process and network namespaces with a disposable trust directory. It verifies that the desktop supervisor can claim the signed child once after a committed delegation. The worker makes one deterministic excerpt in both lanes.

The optional Mei run uses the production `mei` binary and places a disposable Messages fixture inside the same namespace. The fixture accepts one request for the approved paragraph and supplies a synthetic answer for review. It requires a supported Python already available under `/usr/bin` and a separately installed `uv` executable.

```sh
cargo build --locked -p sprawling-mei --bin mei
python3 Kasanagi/probes/mcp/isolate.py outside \
  target/debug/kasanagi-mcp-probe target/debug/kusanagi \
  --mei target/debug/mei --uv "$(command -v uv)"
```

The check fails if `bwrap` cannot isolate the process. The result covers this local transport, authority and review path. Production model use requires authentication of the final destination, selection of the approved model and retention policy, and confinement for generated tools such as Mei's Python.

## Codex app-server acceptance

With the same builds and a locally installed native Codex binary, run:

```sh
python3 Kasanagi/probes/mcp/isolate.py outside \
  target/debug/kasanagi-mcp-probe target/debug/kusanagi \
  --codex "$(command -v codex)"
```

The probe starts two real Codex app-server sessions, each in a fresh home and a separate filesystem namespace from the synthetic encrypted Project. Both use an isolated network namespace with only local loopback. The first discovers no tools. The second receives a disposable Project invitation, discovers only `paragraph_get` and `draft_create`, reads the selected private passage, is denied another in the same Project, and retries one write. The trusted side verifies that the Project holds exactly one unpublished draft. This path was exercised with `codex-cli 0.172.0-alpha.2`. It uses direct app-server MCP requests and makes no model inference calls.

To configure the stdio transport in Codex, use a `[mcp_servers.kasanagi]` entry with `command = "kusanagi"` and `env_vars = ["KASANAGI_SESSION"]`. The trusted launcher supplies the ephemeral invitation in the child process environment. [Codex MCP documentation](https://developers.openai.com/codex/mcp)

## Claude Code and Grok Build configuration

These templates follow vendor documentation. The Claude Code and Grok Build executables were unavailable in the acceptance environment.

For Claude Code, pass a disposable JSON file with `--strict-mcp-config --mcp-config FILE` and the following entry. [Claude Code MCP documentation](https://code.claude.com/docs/en/mcp)

```json
{
  "mcpServers": {
    "kasanagi": {
      "type": "stdio",
      "command": "kusanagi",
      "env": { "KASANAGI_SESSION": "${KASANAGI_SESSION}" }
    }
  }
}
```

For Grok Build, add the following to the isolated configuration and use `grok mcp doctor kasanagi --json` to check the connection. [Grok Build MCP reference](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-pager/docs/user-guide/07-mcp-servers.md)

```toml
[mcp_servers.kasanagi]
command = "kusanagi"
env = { KASANAGI_SESSION = "${KASANAGI_SESSION}" }
```

In both cases, the trusted launcher supplies the value for the child session. Use the installed binary on the isolated process's `PATH` or provide its absolute path in `command`.

## Two disposable coding runs

With the Mei build above and Git available under `/usr/bin`, run:

```sh
python3 Kasanagi/probes/mcp/isolate.py outside \
  target/debug/kasanagi-mcp-probe target/debug/kusanagi \
  --mei target/debug/mei --uv "$(command -v uv)" --coding
```

The fixture creates one synthetic inventory repository. The Project owner and
a second device complete signed invitation and enrollment, with distinct
identities and encrypted local databases for the same Project. They review the
same Git base revision and issue separate task chains, each with a Coordinator,
a Secondary Agent and one Worker. Each Worker can read its exact coding brief
and the reviewed revision. The MCP endpoint refuses each device's other private
passages and an unapproved Git object ID. Each device sees only its own results.

To use stock Codex as the first Coordinator, add `--codex "$(command -v codex)"`
to that command. Its real app-server reads the approved brief, calls the signed
delegation tool and forwards the Designer's report through MCP direct-tool
calls. Codex makes no model inference calls. The second task uses Sprawling's
MCP client as Coordinator.

Each headless Mei process gets its own writable clone and a disconnected network
namespace with a scripted Messages provider on loopback. The provider
checks the approved first request exactly. Mei uses its real Python tool to
reproduce the failing regression, edit a tracked file, rerun two tests, and
produce the Git diff. The Secondary Agent and Coordinator each retrieve their
own child's scoped report and return it with the child receipt. The Project
reviewer explicitly adopts the Coordinator's report as an unpublished draft.
The probe applies both patches recovered from the Project's reviewed results in
a third clone and runs all four tests. The source checkout stays clean. No
account, remote repository or paid model is used.

The device-local coding results and the encrypted delivery checks cover
different operations. To also check device-bound Agent credentials and MLS
delivery to approved readers, run:

```sh
cargo test --locked -p kasanagi enrolled_second_device_uses_its_own_active_agent_grant
cargo test --locked -p kasanagi encrypted_managed_reader_sets_survive_reopen
```

This lane exercises the real Project authority, Sprawling MCP transport and Mei
tool loop. The fixture mounts the clone and toolchain and supplies the loopback
provider. The desktop's isolated ELF runner supplies the approved binary and
local Project broker. Desktop authorization of a Mei workspace and a model
destination calls for a separate integration check.
