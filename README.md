# APK:lib:NCP — retired

**Retired 2026-10-30 (LOOSE-ncp, owner's decision).** This repository is kept as a pointer; it holds no code.

`apkaudio-ncp` was a pure Rust model of NMOS IS-12 (NCP) / MS-05: JSON in, JSON out, no sockets. No crate ever depended on it, and the WebSocket and WASM hosts PLAN-317.01 described were never built, so it was compiled and tested for a consumer nobody had written. It has left the plugin workspace (`PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml`) and the `node-baremetal` image no longer copies it.

| | |
|---|---|
| **Last source** | commit `69de5d4` of this repository (`git checkout 69de5d4 -- SRC` brings back the crate, its 26 protocol tests and its self test) |
| **Live IS-12 / NCP work** | `PODS/POD.THICK/DISCOVERY.Engine/SRC/members/PLUGIN.NMOS_CONTROL` (NMOS control on the bus) |
| **Spec sources it cited** | the CAPTURE.WebScraper corpus `specs-amwa-tv-is-12` (its key in `scrapes/INDEX.json`, which resolves it to the HTML and Markdown folders) |
| **GitHub** | https://github.com/LikeDotAudio/APK.plugin.protocol.NCP.git — kept, never deleted |

To revive it: write the host first — a model with no host is what retired it. Then restore `SRC/` from that commit and make it standalone the way LIB.MAC_LOOKUP is (no `workspace =`, own `edition`, `apkaudio-contracts` from APK.plugin.SDK by `sdk-v*` tag, see `.apk.scripts/plugin_standalone.py`); the host takes it by git tag, and the engine reaches it through a `SRC/members/LIB.NCP` link plus a `[patch]` entry — not a `../../LIBRARY/LIB.NCP/SRC` member path or a sibling `COPY`.

**Wiki:** [Documentation/README.md](Documentation/README.md)

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->

## Documentation

- [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) (Simplified Technical English, with screenshot)
- [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md)
- [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md)
- [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)
