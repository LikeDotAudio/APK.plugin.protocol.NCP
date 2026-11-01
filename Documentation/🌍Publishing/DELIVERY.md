# Delivery — LIB.NCP (retired)

Nothing is built or shipped from this repository since 2026-10-30 (LOOSE-ncp).

| Destination | How |
|---|---|
| plugin workspace / images | none — removed from `DISCOVERY.Engine/SRC/Cargo.toml` members and from the `COPY` list of `NODE.BareMetal/Docker/Dockerfile` |
| GitHub | `https://github.com/LikeDotAudio/APK.plugin.protocol.NCP.git`, a submodule of the monorepo, kept as a pointer; pushed by `.apk.scripts/deploy_all.py` |

## Delivered from the 2026-10-30 audit

- **Retired cleanly; revival recipe made versioned** — the audit found the retirement meets the standard (no action). Its one note — the revival steps re-added a `../../LIBRARY/LIB.NCP/SRC` workspace path and a sibling `COPY` — is addressed: `README.md` now says to revive it standalone (SDK by `sdk-v*` tag, consumed by git tag, reached by the engine through a `members/` link + `[patch]`), host first.
- **Spec source cited by corpus key** — README names the CAPTURE.WebScraper corpus `specs-amwa-tv-is-12` (its key in `scrapes/INDEX.json`) instead of the `scrapes/specs-amwa-tv-is-12-MD/` folder path, so a re-layout of the scrapes cannot strand the citation (handoff from S02-capture).

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — no SDK pin; every manifest says 2.0.0; GitHub release `v2.0.0`.
