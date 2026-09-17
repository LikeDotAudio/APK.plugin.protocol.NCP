# APK:lib:NCP

NMOS IS-12 (NCP) device model: JSON in, JSON out, no sockets.

| | |
|---|---|
| **Recipe** | none — a library, not a container: it is linked into the binaries that use it |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.protocol.NCP.git) — `apkaudio-ncp` (with `tests/`) |
| **Used by** | a member of the plugin workspace; nothing opens a socket for it |
| **Workspace** | `APK:plugins:Build/SRC/Cargo.toml` |

Pure model code, so no `config.ini` and no bus surface. Was `APK:BareMetal/PLUGINS/PLUGIN:protocol:NCP`.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*
