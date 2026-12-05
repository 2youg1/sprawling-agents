# Contributing

<a name="contributing--preparing-and-submitting-a-change"></a>

## 0 Development tools

If `just` is missing, run `cargo install just --locked --root target/dev-tools` from the repository root and add `target/dev-tools/bin` to your session's PATH. Run `just prereqs` to identify missing tools and use `just --list` to find recipes. Follow the repository's installation rule when using the suggested commands. [Installation rule](../AGENTS.md) · [Development tools](../Tools/README.md)

## 1 Read before you write

Before acting on an issue or PR, search open and closed work. Read the discussion and the recent code history. Use `gh issue view <n> --comments` and `gh pr view <n> --comments`. Read review bodies and inline comments with `gh api repos/{owner}/{repo}/pulls/<n>/reviews --paginate` and the same command with `/comments` in place of `/reviews`. Use `git log -p -n <count> -- <path>` for the code history.

A new core feature qualifies only if a skill is insufficient, no hook plugin should own it, MCP/CLI/ACP cannot provide the required behaviour and guarantees, the need serves most users, and it is neither a theme nor a deployment-specific workflow. Record the scenario, evidence that most users need it, and why the alternatives fall short in the commit body. A proposal can request the smallest missing extension interface before implementation. A defect fix needs the observed and expected outcomes. Any new capability bundled with it still needs to meet the core admission criteria.

## 2 One change

A reviewer should be able to verify each independently shippable change through its public interface.

## 3 Three tiers of verification

Run the affected checks locally. A branch can run `just check-branch` against its base. [Verification and platform coverage](maintain/verification.md)

## 4 Rules and checks

Run `cargo xtask gates --list` for the current gates. Changes to a gate need an example that the rule accepts and one that it rejects.

## 4.1 Continuous integration

The pull request starts CI for a branch in this repository. Fork contributors link a green run for the submitted revision before opening the PR and identify checks that require maintainer resources. [Continuous integration](../.github/workflows/ci.yml)

## 5 Comments and documentation

Put interface decisions beside their declarations in the owning specification. Tell reviewers which scenario changed and how to verify the outcome.

### Languages

| Where | Language |
|---|---|
| Identifiers, events, error codes, rustdoc, commit subjects | English |
| `README.md`, `AGENTS.md`, `ARCHITECTURE.md`, `docs/` | English; the two `*.zh-CN.md` counterparts change with their English pair |
| Crate SPECs and design discussion | Chinese with English concept names; Lean declarations use glossary English |
| An issue or a pull request | Whatever language the author writes best; one not written in Chinese also carries a Chinese version, because the reviewer reads Chinese and a translation shortens the wait |

### Public content and privacy

Before publishing text or attachments, check the actual PR description, commit bodies, issue, review and files. The source gates cannot do that review. Remove credentials, identifying details, private links and working logs. Use repository-relative paths, quote only relevant evidence, crop screenshots to the application and describe sensitive data by shape. Rotate an exposed credential. Use the private reporting channel for security findings. [Security reporting](SECURITY.md)

### Other projects

When borrowing an upstream fact, cite the public source and add the path and reviewed commit to the upstream inventory in the same change. Its watch workflow uses those entries. For code, use a dependency that passes the licence and dependency gates, or implement from the documented facts. Keep copied upstream source out of the repository. [Upstream inventory](third-party.md)

## 6 Commit messages

Use `CS<stage>.<index>: <what>` for the subject and pull request title. Use `Verdict: user-approved` only for an actual user ruling. Run `just commits <base>..<tip>` to check the exact range. [Commit checker](../Tools/xtask/src/commits.rs)

## 7 Tests

Select a test that fails on the previous behaviour and passes at the production entry point. [Testing](maintain/testing.md)

## 8 Environment

Use Bun for the client. Use `just prereqs` to check development tools, or `nix develop` to enter the pinned development shell. If trybuild diagnostics differ only by a source excerpt added by `rust-src`, remove that component with `rustup component remove rust-src` and rerun the failing test before updating a fixture.

## 9 Command surface

Run `just --list` to find a repository command.

## 10 Issue labels and triage

Report bugs and propose enhancements through the issue forms. Comment on an accepted issue to claim it. The maintainer marks work with clear acceptance criteria as `help wanted` and chooses `good first issue` for suitable first contributions. [Issue forms](../.github/ISSUE_TEMPLATE) · [Labels](../.github/labels.yml) · [Triage workflow](../.github/workflows/issue-triage.yml)
