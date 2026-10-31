# Principles — LIB.NCP (retired)

This repository is retired (LOOSE-ncp, 2026-10-30) and holds no code, so it keeps no principles of its own. Ecosystem rules are the monorepo's [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md).

## Why it was retired

- **A model with no host.** No crate depended on `apkaudio-ncp`, and the WebSocket server and browser WASM host PLAN-317.01 described were never written. A library compiled and tested for a consumer that does not exist is weight, not capability, so it left the workspace rather than waiting.
- The principles it kept while it had code (model and sockets as different artefacts; every message gets an answer; refuse, don't clamp; cite or mark) are in this file at commit `69de5d4`.
