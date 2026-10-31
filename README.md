# APK:lib:NCP — retired

**Retired 2026-10-30 (LOOSE-ncp, owner's decision).** This repository is kept as a pointer; it holds no code.

`apkaudio-ncp` was a pure Rust model of NMOS IS-12 (NCP) / MS-05: JSON in, JSON out, no sockets. No crate ever depended on it, and the WebSocket and WASM hosts PLAN-317.01 described were never built, so it was compiled and tested for a consumer nobody had written. It has left the plugin workspace (`PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml`) and the `node-baremetal` image no longer copies it.

| | |
|---|---|
| **Last source** | commit `69de5d4` of this repository (`git checkout 69de5d4 -- SRC` brings back the crate, its 26 protocol tests and its self test) |
| **Live IS-12 / NCP work** | `PODS/POD.THICK/DISCOVERY.Engine/SRC/members/PLUGIN.NMOS_CONTROL` (NMOS control on the bus) |
| **Spec sources it cited** | `PODS/POD.THIN/Softapps/CAPTURE/CAPTURE.WebScraper/scrapes/specs-amwa-tv-is-12-MD/` |
| **GitHub** | https://github.com/LikeDotAudio/APK.plugin.protocol.NCP.git — kept, never deleted |

To revive it: restore `SRC/` from that commit, add `"../../LIBRARY/LIB.NCP/SRC"` back to the workspace members and the matching `COPY` line to `PODS/POD.THICK/NODE.BareMetal/Docker/Dockerfile`, and write the host first — a model with no host is what retired it.

**Wiki:** [Documentation/README.md](Documentation/README.md)

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
