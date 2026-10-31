# Architecture — LIB.NCP (retired)

Nothing. `SRC/` was removed on 2026-10-30 (LOOSE-ncp); the repository is a pointer README and this wiki.

- The crate as it last stood — `message.rs` (IS-12 v1.0.1 wire types), `model.rs` (MS-05 object tree), `device.rs` (`NcpDevice::handle`), `self_test.rs`, `tests/protocol.rs` — is at commit `69de5d4`.
- It is not a member of `PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml` and no Dockerfile copies it.
