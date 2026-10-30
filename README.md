# APK:lib:NCP

NMOS IS-12 (NCP) device model: JSON in, JSON out, no sockets.

| | |
|---|---|
| **Recipe** | none — a library, not a container: it is linked into the binaries that use it |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.protocol.NCP.git) — crate `apkaudio-ncp`, with `tests/protocol.rs` |
| **Used by** | nothing yet — no crate in the tree depends on it. It is a member of the plugin workspace, so it is compiled and tested there; the WebSocket host (server side) and the WASM host (browser side) that PLAN-317.01 describes do not exist |
| **Workspace** | `PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml` (shared `target/` at the repository root) |
| **Family / Category** | LIBRARY — protocol model; no `config.ini`, no bus surface, no port |

Was `APK:BareMetal/PLUGINS/PLUGIN:protocol:NCP`.


**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture and delivery.

## What it does

`NcpDevice::handle(&str) -> String` takes one IS-12 message and returns one; `take_notifications()` returns the `PropertyChanged` notifications the last call produced, as one messageType 2, or `None`.

| File | What is in it |
|---|---|
| `SRC/src/message.rs` | the IS-12 v1.0.1 message shapes (Command 0, CommandResponse 1, Notification 2, Subscription 3, SubscriptionResponse 4, Error 5), each field and range cited to the harvested schemas in `PODS/POD.THIN/Softapps/CAPTURE/CAPTURE.WebScraper/scrapes/specs-amwa-tv-is-12-MD/` |
| `SRC/src/model.rs` | the MS-05 object tree: OID 1 root block, 2 `DeviceManager`, 3 `ClassManager`, 4 `Gain` (`setPoint` −100…+20), 5 `Mute`; Get (1m1) and Set (1m2), constraints, block members, control-class descriptors |
| `SRC/src/device.rs` | `NcpDevice` — dispatch, subscriptions, notifications |
| `SRC/src/self_test.rs` | the self test, module name `ncp` |

The MS-05-02 class IDs, property IDs and `NcMethodStatus` values are **not** in this tree; `model.rs` marks each one as taken from the specification and not checkable here.

## Build and test

```sh
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test -p apkaudio-ncp                                    # 4 self-test + 26 protocol tests
cargo build -p apkaudio-ncp --target wasm32-unknown-unknown   # the browser-side build
```

Checked 2026-10-30: `cargo test -p apkaudio-ncp` — 30 passed; the `wasm32-unknown-unknown` build finishes.

## Philosophy

- **The model and the sockets are different artefacts.** `serde` + `serde_json` and nothing else, so the same crate builds for the server and for `wasm32-unknown-unknown` unchanged; a `std::net` or `tokio` line here is a defect (`SRC/Cargo.toml`, `SRC/src/lib.rs` contract header).
- **Every message gets an answer.** `handle` never panics and never returns an empty string — unparseable JSON, an out-of-range `messageType` or a handle outside the schema becomes an Error message (`SRC/src/device.rs`, `handle`; `SRC/tests/protocol.rs`).
- **Refusal over fabrication — cite or mark.** Every shape and range in `message.rs` names the schema file it came from; what cannot be checked in this tree (MS-05-02 IDs) is marked as such rather than presented as verified (`SRC/src/message.rs`, `SRC/src/model.rs`, `SRC/src/lib.rs`).
- **A pure function owns no clock.** No registry, no mDNS, no time — those belong to the host (`SRC/src/lib.rs`).
- **The self test is a plain function** under the `apkaudio_contracts::self_test` contract, run by `cargo test`; it builds the model and sends a malformed command to prove it is answered. There is no `config.ini`, so no config-section check (`SRC/src/self_test.rs`).

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
