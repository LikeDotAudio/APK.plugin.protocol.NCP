# Delivery — LIB.NCP

## Build and test

```sh
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test  -p apkaudio-ncp                                   # 4 self-test + 26 protocol tests
cargo build -p apkaudio-ncp --target wasm32-unknown-unknown   # the browser-side build
```

Checked 2026-10-30: 30 passed; the wasm build finishes.

## Where it lands

| Destination | How |
|---|---|
| plugin builder image (`DISCOVERY.Engine/Docker/Dockerfile`) and `node-baremetal:local` build stage | compiled as a workspace member because both images copy `LIBRARY/LIB.NCP/SRC`; no binary links it, so nothing of it ships at run time |
| GitHub | `https://github.com/LikeDotAudio/APK.plugin.protocol.NCP.git`, a submodule of the monorepo; pushed by `.apk.scripts/deploy_all.py` |

No live URL and no bus topic: nothing hosts the model (see the Philosophy page, "A model with no host").

## Not automated

- No CI runs these tests; `.github/workflows/ci.yml` at the root only deploys the web site.
- No wasm artefact is built or published anywhere; the wasm build above is a manual check.
