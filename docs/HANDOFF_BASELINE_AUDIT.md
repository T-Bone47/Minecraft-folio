# FRONTIER HANDOFF — BASELINE AUDIT

**Audited:** 2026-11-28
**Local branch before this work:** `feat/frontier-sourcecore` at `0089d6400bbb6865fd711a1a97c0a9ec27dc4783`
**Feature branch:** `feat/frontier-handoff-engineering-ownership` (based on `0089d64`, not on `main`)
**Remote `main`:** `d943caf7e3ef61d6ea60541c499bcb5625cc2fc9`
**Working tree at audit start:** clean

The local branch contained one commit (`0089d64`, SourceCore) that is **not pushed**. Handoff was built on that
commit because the brief asks Handoff to integrate with SourceCore where it exists. This is a local-only base: a remote
reviewer will not see `0089d64` until it is pushed.

## 1. Existing capabilities (inspected, not rebuilt)

Route directories under `app/`: `about`, `avatar`, `chaos`, `cli`, `contact`, `dossier`, `engineering`, `experience`,
`forge`, `garage`, `multiverse`, `observatory`, `profile`, `projects`, `proofcast`, `recruiter`, `roleforge`, `silicon`,
`sourcecore`, `strategy`, `telemetry`, `visit`, `work`, `world`.

Reusable systems confirmed present:

| System | Location | Reused by Handoff? |
| --- | --- | --- |
| Multiverse project registry | `lib/multiverse/projectRegistry.ts` | Yes — repository identity and canonical SHAs |
| SourceCore capsule registry | `lib/sourcecore/capsuleRegistry.ts` | Yes — executable/source-only status |
| RoleForge evidence graph | `lib/roleforge/evidenceGraph.ts` | Partially — its full SHAs were the source for the repaired registry; its file paths were **not** reused because several are unverified |
| Navigation and footer | `components/navigation/*` | Yes |
| Voxel design tokens | `styles/`, `mc-*` classes | Yes |
| Dossier | `lib/dossier/dossierData.ts` | Repaired, not reused as evidence |

No existing runtime, player controller or 3D facility was modified.

## 2. Evidence integrity findings

These were verified in the working tree, not inherited from a report.

### 2.1 Fabricated commit references (critical)

`lib/dossier/dossierData.ts` declared commit SHAs such as `8f1a2c4e6b9d0f3`, `9e3b7d1f5a8c2e4`,
`3d5f8a1c9e2b4f7`, `6a2c4e8b0d1f3a5`, `1d0c94e7b8a2c1f`, `598a714e1e04164` and `f7bc950e3d2a1b9`. None is a
40-character Git object name. The existing test accepted any 7–40 hex string, so it passed.

### 2.2 Wrong repositories (critical)

- `https://github.com/T-Bone47/Live-F1-Telemetry` — canonical repository is `live-f1-intelligence`.
- `https://github.com/T-Bone47/VyaparPulse` — canonical repository is `vyaparpulse-ai`.
- `https://github.com/T-Bone47/f1-laptime-sim` — no evidence this repository exists; the featured-project entry was
  removed rather than re-pointed at something plausible.

### 2.3 Unsupported verification labels (critical)

Every dossier metric carried `PRODUCTION_VERIFIED`, `BENCHMARK_PROVED` or `CRYPTOGRAPHIC_AUDIT`. No execution record,
measurement file or audit artefact backed any of them. In particular:

- "P99 latency 11.4 ms", "memory drift 0.00 MB/hr", "R² 0.984", "lookahead traps 0", "CLS = 0.00" had no stored
  measurement.
- "132 / 132 automated tests" was stale: the repository ran **186** tests before this work and **213** after.

### 2.4 Dead source links in the Multiverse evidence manifest (critical)

`lib/multiverse/evidenceManifest.ts` linked file paths that return HTTP 404 at the pinned commits, for example:

| Claimed path | Actual path verified at the pin |
| --- | --- |
| `racemind/strategy/pit_optimizer.py` | `backend/strategy/pit_window.py` |
| `racemind/telemetry/udp_receiver.py` | `backend/telemetry/udp_listener.py` |
| `racemind/models/tyre_thermal.py` | `backend/strategy/tyre.py` |
| `pipeline/canonical_event.py` | `backend/app/ingest/pipeline.py` |
| `analytics/spatial_alignment.py` | `backend/app/analysis/track_geometry.py` |
| `sentinel/governance/evidence_ledger.py` | `sentinel-ai-backend/app/services/evidence_intelligence.py` |
| `vyaparpulse/ledger/double_entry.py` | `teammate-backend/app/main.py` |

All four `sources` blocks also used short SHAs and `tree/main` links that drift. They were rewritten against the pins.

### 2.5 Mission-compiler budget breach (high)

`lib/roleforge/missionCompiler.ts` selected the highest-scoring step even when it alone exceeded the visitor's budget
(`willFit || selectedSteps.length === 0`). `tests/roleforge.test.ts` permitted a 15% overshoot
(`<= BUDGET * 1.15`), so the defect was enshrined by its own test. Both were corrected.

### 2.6 Onboarding documentation vs repository (medium)

RaceMind AI's README instructs `cp .env.example .env`; no `.env.example` exists at the pinned commit in the repository
root or `backend/` (both 404). The root README also says the desktop app is "not yet built" while `apps/desktop/`
contains Electron source and a `dist-electron/` build. The handover reports both mismatches.

### 2.7 Residual, not repaired in this milestone

`lib/livePulse/repositoryRegistry.ts` and `lib/proofcast/storyRegistry.ts` still contain short SHAs (`b8e4f1a`,
`68699c8`, `c9f21b7`, `7d4b1a0`, `4e1a90c`). They were **not** re-audited here and are excluded from Handoff's evidence
chain. `b8e4f1a` does not resolve in RaceMind-AI, so those links should be treated as suspect until reviewed.

## 3. External project revisions

| Project | Repository | Audited commit | Verified evidence |
| --- | --- | --- | --- |
| RaceMind AI | `T-Bone47/RaceMind-AI` | `850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d` | MIT LICENSE; `backend/strategy/{undercut,pit_window,tyre}.py`; `backend/telemetry/*`; `backend/tests/test_strategy_engine.py`; no `.env.example` |
| Sentinel AI | `T-Bone47/Sentinel-AI` | `da9583bf6c731903a77b44c84c7868c701bdccea` | Apache-2.0; `sentinel-ai-backend/app/**`; `docs/EVENT_CONTRACT.md`; `.env.example` present |
| EA FC Intelligence | `T-Bone47/EA_FC_INTELLIGENCE` | `0ab8cfebf00570f78b5829c6a64c873075bb8849` | `backend/tests/test_golden_fixtures_v3_2.py`; `docs/{ARCHITECTURE,KNOWN_LIMITATIONS}.md`; no licence confirmed |
| Engineering Frontier | `T-Bone47/Minecraft-folio` | `d943caf7e3ef61d6ea60541c499bcb5625cc2fc9` | Local build, tests, routes |

Each path listed in the Handoff registry was confirmed to return HTTP 200 at its pinned commit. Test **existence** was
confirmed; no external suite was executed here.

## 4. Existing test and build state

| Check | Before | After |
| --- | --- | --- |
| `npx tsc --noEmit` | pass | pass |
| `npm test` | 186 pass / 0 fail | **213 pass / 0 fail** (31 test files) |
| `npm run build` | pass | pass; `/handoff` and 10 handoff URLs prerendered (11 URLs total) |
| `npm run lint` | not run at baseline | see release readiness |

## 5. Remote CI state

`Release validation` (`.github/workflows/release-validation.yml`) runs on `push`, `pull_request` and manual dispatch,
with `concurrency.cancel-in-progress: true`. The two most recent `main` runs are:

- Run #32 (`d943caf`) — **cancelled**
- Run #31 (`cba46ae`) — **cancelled**

A cancelled run is not a pass. No green `main` run exists in the inspected window. The feature branch was not pushed,
so it has no remote CI result.

## 6. Integration boundaries

- Handoff does **not** alter RoleForge's evidence graph, Multiverse demos, SourceCore capsules, the 3D world or NFT/NPC
  systems.
- Handoff does **not** create a second project identity system: project ids are `racemind`, `sentinel`, `ea-fc` plus
  the portfolio itself.
- Handoff does **not** call GitHub at runtime. Repository metadata is static and revision-pinned; no public visitor can
  create an issue through this feature.
- No 3D collaboration facility was built. The accessible routes are the delivered interface; the 3D station integration
  remains outstanding (see `HANDOFF_RELEASE_READINESS.md`).

## 7. Known defects carried forward

1. Short SHAs remain in Live Pulse and ProofCast registries (section 2.7).
2. RaceMind's README/setup mismatch is an upstream defect; only described, not fixed.
3. EA FC licence status is unresolved.
4. Mission estimates are authored constants, so budget accuracy depends on those constants.
