# Rust-Native Engineering Portfolio — Feature Parity Matrix

**Comparison:** Legacy baseline `0ac043a` (`main`, Next.js 15 / React 19 / R3F / TypeScript) vs migrated branch `100x/rust-native-portfolio` (Rust Edition 2024 / Leptos 0.8.23 / Bevy 0.20.1 / Rapier3D 0.37.0).

---

## 1. Canonical data and registry counts

| Domain Entity | Legacy `0ac043a` | Rust-Native | Source of Truth |
| --- | ---: | ---: | --- |
| Canonical engineering systems | `9` | `9` | `crates/frontier-data/src/projects.rs` (`PROJECTS.len() == 9`) |
| 3D campus facilities | `7` | `7` | `crates/frontier-data/src/facilities.rs` (`FACILITIES.len() == 7`) |
| Project evidence & exhibits | `9` / `9` | `9` / `9` | `crates/frontier-data` (`validate_content() == []`) |
| Handoff projects / ownership claims | `3` / `0` published (`5` withheld) | `3` / `0` published (`5` withheld) | `crates/frontier-data/src/handoff_data.rs` |
| Silicon logic circuits | `4` | `4` | `crates/frontier-data/src/silicon_data.rs` (truth tables tested) |
| SourceCore pinned capsules / fixtures | `2` / `13` | `2` / `13` | `crates/frontier-data/data/sourcecore/` (`1e-9` tolerance) |
| Role resumes / full resume / summary PDFs | `2` role + `1` full + `1` summary | `2` role + `1` full + `1` summary | `crates/frontier-tools/src/pdf_gen.rs` + `public/*.pdf` |

---

## 2. Deterministic computation engines (`crates/frontier-core/src/`)

All 23 legacy domain engine groups plus supporting runtime/bridge modules compile cleanly in Rust (`33` source modules in `crates/frontier-core/src/`, `lib.rs` included):

| Area | Rust Module(s) | Parity Notes |
| --- | --- | --- |
| Vehicle dynamics & garage aero | `drive.rs`, `garage.rs`, `ghost_lap.rs` | Fixed-step `1/60 s` bicycle kinematics, safe handling of `dt=0`, `dt=1`, `NaN`, `Inf`, angle wrapping, single `WALL_CONTACT_SPEED` per contact. Mutation-verified (`drive-kinematics`). |
| Campus terrain & collision | `terrain.rs`, `world_bridge.rs` | Pad flattening, doorway cutouts, depenetration, anti-tunneling wall slides. Mutation-verified (`terrain-collision`). |
| Telemetry & race strategy | `fast_f1.rs`, `strategy.rs`, `ml.rs`, `pipeline.rs` | FastF1 correlation, seeded Monte Carlo degradation, deterministic PRNG parity (`js_math.rs`). |
| Systems resilience & shell | `chaos.rs`, `cli.rs`, `audio_targets.rs` | Bounded ring-buffer fault injection, Quake CLI parser/commands, bounded Web Audio gain targets (`0.01..=0.45`). |
| Engineering labs & workbenches | `forge.rs`, `silicon.rs`, `sourcecore.rs`, `xray.rs`, `trials.rs`, `defense.rs`, `digital_twin.rs`, `roleforge.rs`, `proofcast.rs`, `multiverse.rs`, `handoff.rs`, `live_pulse.rs`, `frontier_director.rs`, `npc.rs`, `visitor.rs` | Kahn topological cycle check (`forge-dag-cycle`), SHA-256 + allowlist gate (`sourcecore-integrity`), static build-time GitHub snapshot (`live_pulse.rs`). |
| Resume, dossier & contact | `dossier.rs`, `resume_text.rs`, `contact_form.rs`, `contact_rate_limit.rs` | Plain-text mirrors, contact payload validation, rate limiting, `503` fallback builder. |

---

## 3. Route coverage (`68` legacy files -> `52` SPA patterns and prerender files)

Legacy `app/` contained `75` files (`68` route/metadata/OG/layout handlers). In Rust-native `dist/`, those map to:

- **`52` ordered Leptos route patterns** in `crates/frontier-web/src/router.rs` (`static` siblings ordered before `:param` routes):
  - Portfolio & recruiter: `/`, `/about`, `/contact`, `/dossier`, `/experience`, `/experience/:slug`, `/experience/:slug/evidence`, `/profile`, `/projects`, `/projects/:slug`, `/recruiter`, `/summary`, `/visit`, `/work`, `/work/:slug`
  - Labs and workbenches: `/chaos`, `/cli`, `/engineering` (+ `/history`, `/lab`, `/xray`), `/forge`, `/garage`, `/handoff` (+ `/decisions`, `/feedback`, `/ownership`, `/reviews`, `/tasks`, `/walkthroughs`, `/:project`). Also `/multiverse` (+ `/:slug`, `/:slug/engineering`), `/observatory`, `/proofcast` (+ `/:role`), `/roleforge` (+ `/defense`, `/defense/:track`, `/mission/:id`, `/passport`, `/review`, `/role/:slug`), `/silicon`, `/sourcecore` (+ `/:capsule`), `/strategy`, `/telemetry`.
  - 3D islands: `/avatar`, `/world`
- **`39` generated `.html` files** in `dist/` (prerendered core routes, project/experience/sourcecore detail HTML, `404.html`, and query-keyed `_prerender/recruiter-*.html` and `_prerender/dossier-*.html` targets wired via `vercel.json`).
- **Static & serverless outputs:** `/sitemap.xml`, `/robots.txt`, `/resume.txt`, `/resume/ai-ml.txt`, `/resume/software-engineering.txt`, 4 PDF resumes, `/og-image.png` (also aliased to `/recruiter/opengraph-image`), 5 pixel cursors under `/cursors/*.png`, icons, avatar portraits, and `/api/contact` (`api/contact.rs`).
- **Typo redirects:** 10 permanent redirects in `vercel.json` (`/recruite`..`/recruiterr` -> `/recruiter`).

---

## 4. Feature and UX parity checklist

| Feature | Status | Evidence / Honest Limit |
| --- | --- | --- |
| PDFs, text resumes, 5 voxel cursors, OG PNG | Parity | `frontier-tools asset_parity` tests pass. `verify-production.mjs` verifies `12/12` assets. |
| Recruiter `?role=` & Dossier `?track=` SSR ordering | Parity | Query-aware rewrites serve `_prerender/*.html`. `verify-production.mjs` passes `13/13` pages. |
| `/contact` mail relay + `503` honest fallback | Parity | `api/contact.rs` uses `vercel_runtime`. Local `serve-dist.mjs` mocks the honest `503` fallback. |
| `/world` 3D campus, 7 facilities, NPCs, drone tour | Parity | Bevy 0.20.1 + Rapier3D 0.37.0 WebGL2. `ReturnToSpawn` (`-12.0, 4.0`) and `CampusStations` range (`7.5 m`) fixed in Task 10. |
| F1 car driving, cockpit, 4-gate lap, ghost replay | Parity | `qa-cockpit.mjs` (HW GL) completed full 4-gate lap (`1,378` frames / `23.04 s` = `~59.8 FPS`). |
| Procedural Web Audio & mute/volume bounds | Parity | `qa-release-audio.mjs` verified `90` bounded targets (`0.01..=0.45`, includes `0.36`). |
| WebGL2 unavailable / context-loss 2D fallback | Parity | Ambient canvases removed on `/world` and `/avatar`. Post-retirement `qa-controls-release.mjs` (HW GL) passes `11/11`. |
| Accessibility (skip link, focus trap, Escape restore, print) | Parity | `qa-shell-a11y.mjs` passes `16/16`. |
| SourceCore Python execution (`racemind-undercut`, `livef1-dedup`) | Parity (external Pyodide CDN) | Runs CPython `3.13` via Pyodide `v0.28.3` in a minimal Web Worker. Requires CDN access on live run. |

---

## 5. Known honest limits and tradeoffs

1. Bundle size vs Next.js: Entire `dist/` is `20.40 MB` raw (`5.15 MB` brotli) vs `3.84 MB` raw `.next/static` (`5.31x` larger uncompressed). Bevy and Rapier3D ship inside `world-engine/frontier_world_bg.wasm` (`16.04 MB` raw / `3.90 MB` brotli), while `/` skips it (`3.93 MB` raw / `1.08 MB` brotli).
2. Cold-cache main-thread compile: Single `frontier-web` WASM module raises localhost SW-GL LCP (`472–848 ms` vs `180–504 ms`) and long tasks (`189–422 ms` vs `0–66 ms`). Desktop CLS improved on all four tested routes (`0.245 -> 0.000` on `/`).
3. SW-GL 3D rasterization: Software WebGL2 (`SwiftShader`) runs too slowly for 900-frame perf sampling or real-time 30 s driving timeouts. HW GL (`D3D11`, Intel UHD Graphics) sustains `53–57 FPS` (`17.30–20.16 ms` mean, `0` long frames) with `6.71–7.16 MB` JS heap.
4. Minor UI observations: At `667x375` landscape phone viewport, the fixed bottom-right `> CLI SHELL [~]` button overlaps the trailing word of the hero blurb. On initial `/world` spawn before pressing `Return to spawn`, proximity focuses `TEAM OPERATIONS HQ` (`0.3 m`) rather than Garage (`3.7 m`).
5. `/avatar` script heuristic: `scripts/qa-avatar.mjs` times out waiting for Chromium `networkidle2` because Bevy's frame loop runs continuously. HTTP requests finish in `1.08 s`, and `/avatar` passes `domcontentloaded` checks in `qa-task9-world-hud.mjs` and `qa-release-audio.mjs`.
6. External runtime dependency: SourceCore worker fetches Pyodide `v0.28.3` from `cdn.jsdelivr.net` only when a visitor runs a Python capsule.
