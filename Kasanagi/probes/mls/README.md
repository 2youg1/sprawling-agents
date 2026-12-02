# OpenMLS reader-group probe

Run from the repository root.

```sh
cargo test --locked --manifest-path Kasanagi/probes/mls/Cargo.toml --target-dir target/kasanagi-mls-probe
```

The tests run OpenMLS 0.10.0-rc.1 and its libcrux provider against synthetic data with independent in-memory storage for each Project device. They use the RFC 9420 X25519, AES-128-GCM, SHA-256 and Ed25519 ciphersuite. They run in a standalone workspace with a lockfile that records dependency checksums. [OpenMLS API](https://docs.rs/openmls/0.10.0-rc.1/openmls/)

Three devices establish a group for all readers and another for two readers. Authorized devices decode serialized ciphertext to the exact expected bytes. The third device gets the restricted ciphertext, Welcome and ratchet tree, then fails to join and read. After removing that device from the first group, the remaining reader decrypts in the new epoch. The removed device is denied with both its prior state and its state after processing the removal. Two of the devices use fresh credentials in a second Project and can still communicate there.

The V05 test reconstructs a removed device’s complete historical MLS state from an in-memory archive, its authenticated Welcome and two genuine signed Commits. It verifies that the device can still read ciphertext previously obtained within its rights. The test reads the current group ID, epoch and epoch authenticator directly from a separate member device that verified the removal Commit. It checks that device’s identity against a pinned group member public key held outside the archive. A matching checkpoint admits a current member’s send. An absent, differently scoped or untrusted checkpoint, or a restored epoch that differs from the current one, blocks both sending and requesting a new key before either operation runs.

The recovery test uses a direct in-process connection to the trusted device. Checkpoint delivery and authentication over a deployed transport, durable checkpoints, independent MLS implementations, persistent keys, crash recovery and concurrent commits require integration tests.

## Encrypted storage candidate

Enable `--features sqlcipher` on the command above to also run the persistent-provider test. The first build compiles the bundled SQLCipher and OpenSSL sources and needs native C build tools and Perl. The probe writes the standard OpenMLS memory provider's entries through the same rusqlite 0.43.0 transaction as an application draft. A group update and a draft commit or roll back together. The test opens two Projects and an encrypted export with three independently generated keys, checks wrong-key refusals, and searches the captured database, WAL and backup bytes for the synthetic plaintext. The patched dependency embeds SQLCipher 4.20.0 and SQLite 3.54.1. [Provider test](tests/cipher.rs)

The separate SQLite recovery probe interrupts a writer on each side of commit. The two experiments leave target-OS key custody and physical power-loss recovery for the integrated service. [Recovery probe](../storage/recovery.py)
