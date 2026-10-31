# 🔍 Architecture audit — LIB.NCP (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
Retired (2026-10-30, LOOSE-ncp). Formerly a pure Rust model of NMOS IS-12 (NCP) / MS-05, JSON in/JSON out, no sockets. Today the repository is a pointer: a 1.4 KB `README.md` plus this wiki; no code, no build, no image. Sampled: every tracked file (12).

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| DISCOVERY.Engine plugin workspace | was a workspace member (`../../LIBRARY/LIB.NCP/SRC`); removed | none (formerly Customer–Supplier with no customer) |
| NODE.BareMetal image | was a `COPY` into the image; removed | none |
| `DISCOVERY.Engine/SRC/members/PLUGIN.NMOS_CONTROL` | README pointer only | successor bounded context (live IS-12 work) |
| CAPTURE.WebScraper spec scrapes | README pointer only | reference material |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | No code, so no references out; the retirement removed the workspace member and the image `COPY` (`README.md`). |
| Boundary Integrity | 3 | Nothing exposed; no payload, no vendor dependency. |
| Duplication Control | 3 | No copies of shared code; the pointer names one live home for IS-12 work. |
| Testing & Contracts | 3 | Nothing left to test; the smoke page checks only that HEAD is pushed, which is all a pointer needs ([SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)). |
| Change management | 3 | Retirement recorded with the last-source commit (`69de5d4`), the revival steps, and the kept GitHub remote (`README.md`). |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good — clean retirement.** `README.md` names the commit holding the last source, how to restore it, the two places (workspace `Cargo.toml`, NODE.BareMetal `Dockerfile`) to re-wire, and the rule that retired it ("a model with no host"). That is a deprecation note a future reader can act on.
2. **Good — the lesson is the contract-first one.** The crate was retired because it had tests but no consumer; the revival instruction is "write the host first". That is consumer-driven thinking, in line with the Testing & Contracts standard.
3. **Note — wiki pages still describe a library.** [ARCHITECTURE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/ARCHITECTURE.md) correctly says "Nothing"; nothing contradicts the retirement.
