# Machine gates

Run `cargo xtask gates --list` to list the gates in this checkout. Run `cargo xtask gates <name>...` to check selected invariants. Diagnostics identify the violated rule, its location and a repair. The gate table binds each name to its implementation. [Gate table](../Tools/xtask/src/gates.rs)

The changed-file checks accept an explicit file list, for example `cargo xtask gates length comments unsafe --files Sprawling/kernel/src/lib.rs`. A failure in an affected path blocks the branch. [Branch verification](maintain/verification.md)

A new gate needs an accepted example and a rejected example. When a valid change fails an existing gate, identify the property that distinguishes it before editing the rule.

## Gate machinery

Commit changes to gate machinery apart from the source it judges. Gate machinery covers `Tools/xtask/`, `justfile`, `.github/`, `flake.nix`, root `Cargo.toml`, `deny.toml`, `clippy.toml`, `rust-toolchain.toml`, `lakefile.toml`, `lean-toolchain` and `architecture.toml`.
