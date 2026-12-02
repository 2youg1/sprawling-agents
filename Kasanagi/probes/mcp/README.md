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
