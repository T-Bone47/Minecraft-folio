# Rust-Native Engineering Portfolio — Baseline Audit & Feasibility Report

**Date:** 2026-12-24  
**Audited Base Commit:** `0ac043a` (`main` — preserved untouched as production rollback)  
**Migration Branch:** `100x/rust-native-portfolio`  
**Canonical Live Portfolio:** `https://asish-engineering-world.vercel.app/`

---

## 1. Existing Codebase Census

Measured directly across the workspace at commit `0ac043a`:

| Area | Files | Code Files (`.ts/.tsx/.js/.mjs/.css`) | Total Lines | Responsibility |
| --- | ---: | ---: | ---: | --- |
| `app/` | 75 | 73 | 7,509 | 68 route handlers, pages, OG cards, `sitemap.ts`, `robots.ts`, `/api/contact`, `/resume/*.txt` |
| `components/` | 177 | 177 | 31,151 | 41 UI & Three.js/R3F 3D subsystem folders (`world`, `vehicles`, `terrain`, `npc`, `hud`, workbenches) |
| `lib/` | 140 | 134 | 24,504 | 23 deterministic engines, terrain model, fixed-step vehicle physics, audio, SEO/content checks |
| `data/` | 14 | 14 | 1,973 | Canonical data registries (`projects.ts` with 9 systems, `facilities.ts` with 7 facilities, `roleResumes.ts`, `chromeEra.ts`) |
| `state/` | 17 | 17 | 2,128 | 17 Zustand stores coordinating 3D world, driving, cockpit, X-Ray, RoleForge, Defense, Digital Twin |
| `workers/` | 1 | 1 | 235 | `sourcecore-python.worker.ts` executing allowlisted Python modules in Pyodide (`v0.28.3`) |
| `styles/` | 3 | 3 | 353 | Frontier Voxel Design System tokens, 8 SVG-patterned materials, tactile mechanical components |
| `scripts/` | 47 | 47 | 4,469 | Resume PDF builder, 32x32 cursor PNG generator, SourceCore capsule builder, 27 Puppeteer QA scripts |
| `tests/` | 43 | 43 | 4,395 | `tsx --test` automated unit/integration suite |
| **Total Core + QA + Tests** | **517** | **509** | **76,717** | Full Next.js 15 + React 19 + Three.js/R3F + TypeScript application |

Public assets in `public/` include:
- 4 generated/curated resume PDFs (`Asish_Oliver_M_Resume.pdf`, `Asish_Oliver_M_Recruiter_Summary.pdf`, `Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf`, `Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf`)
- 5 Chrome Era pixel-art 32x32 cursor PNGs under `public/cursors/`
- Avatar portraits under `public/world/avatar/`
- Site icons & static `og-image.png`

---

## 2. Verified Functional, Test & Performance Baselines

Measured locally on `0ac043a`:
- **TypeScript (`npm run typecheck`)**: PASS (0 errors)
- **ESLint (`npm run lint`)**: PASS (0 warnings, 0 errors)
- **Automated Tests (`npm test`)**: **297 / 297 PASS across 34 suites** (`11.13s`)
- **Asset Verification (`npm run assets:verify`)**: **PASS** (3 generated role/full PDFs + 5 pixel cursor PNGs match generators)
- **Client Bundle Size (`.next/static`)**: **141 files, 3.84 MB total**
- **2D Non-Gameplay Web Vitals (`docs/non-gameplay-performance-results.json`, Chrome 158 headless)**:
  - `/` (`1280px`): LCP `504 ms`, FCP `504 ms`, CLS `0.245`, Long Tasks `66 ms`, Transfer `26,987 B`, Overflow `false`
  - `/recruiter` (`1280px`): LCP `204 ms`, FCP `204 ms`, CLS `0.258`, Transfer `17,201 B`, Overflow `false`
  - `/projects` (`1280px`): LCP `212 ms`, FCP `212 ms`, CLS `0.144`, Long Tasks `0 ms`, Transfer `28,099 B`, Overflow `false`
- **3D Campus (`/world`, Intel UHD Graphics D3D11, `docs/chrome-performance-variance-sample.json`)**:
  - `LOW`: mean frame interval `10.22 ms` (`p95: 20.80 ms`), F3 `95 FPS`, `472 draw calls`, `91,602 triangles`, JS Heap `27.66 MB`
  - `HIGH`: mean frame interval `21.16 ms` (`p95: 41.60 ms`), F3 `45 FPS`, `471 draw calls`, `91,590 triangles`, JS Heap `45.06 MB`
  - `loadToHudMs`: `932 ms`
- **Live Domain Audit (`https://asish-engineering-world.vercel.app/`, `docs/e2e-audit-results.json`)**: **36 / 36 checks PASS** (18 routes x Desktop `1440x900` + Mobile `390x844`).
- **Observed Baseline Defect (`scripts/verify-production.mjs`)**: All 13 core routes return HTTP 200 and 12/12 assets serve cleanly, **but** `scripts/verify-production.mjs` hardcodes `const SYSTEMS = 7` on line 25 while `data/projects.ts` + `lib/siteFacts.ts` now hold **9 canonical systems** (`ea-fc-intelligence` split + `racewise` added). The live site renders `9 SYSTEMS` / `9 Canonical Systems`, matching `tests/copy-counts.test.ts`!

---

## 3. Complete Route & Subsystem Inventory

### Route Groups (`app/` — 68 route/metadata files)
1. **Recruiter & Portfolio Core**: `/`, `/about`, `/contact` (Node.js POST mail relay + mailto fallback), `/profile`, `/recruiter` (supports `?role=ai-ml|software-engineering`), `/summary`, `/projects`, `/projects/[slug]`, `/work`, `/work/[slug]`, `/experience`, `/experience/[slug]`, `/experience/[slug]/evidence`, `/visit`, `/avatar` (3D avatar + WebGL-off portrait fallback), `/resume.txt`, `/resume/[variant]` (`ai-ml.txt`, `software-engineering.txt`), `sitemap.ts`, `robots.ts`, `opengraph-image.tsx` cards.
2. **Interactive Engineering Labs & Workbenches**: `/cli`, `/garage`, `/strategy`, `/telemetry`, `/chaos`, `/dossier`, `/silicon`, `/forge`, `/proofcast`, `/proofcast/[role]`, `/observatory`, `/roleforge`, `/roleforge/defense`, `/roleforge/defense/[track]`, `/roleforge/mission/[id]`, `/roleforge/passport`, `/roleforge/review`, `/roleforge/role/[slug]`, `/multiverse`, `/multiverse/[slug]`, `/multiverse/[slug]/engineering`, `/engineering`, `/engineering/history`, `/engineering/lab`, `/engineering/xray`, `/handoff`, `/handoff/{decisions,feedback,ownership,reviews,tasks,walkthroughs,[project]}`, `/sourcecore`, `/sourcecore/[capsule]`.
3. **Interactive 3D World (`/world`)**: Stepped voxel terrain (16x16 exposure-culled chunks + pond + paths + trees + lanterns), oval track (`R=45m`, half-width `2.5m`), pit wall, 7 campus facilities anchored to `data/facilities.ts`, 1st/3rd-person player + depenetration + sliding collision, articulated voxel engineer & NPC workforce, driveable F1 car (`1/60s` bicycle model) + cockpit + ghost car + 42s drone spline tour, WebGL procedural textures (`chromeSurfaces` + terrain), procedural Web Audio synth (`WorldSoundManager`), F3 diagnostics HUD, and full 2D SVG map fallback (`WorldFallback`) on WebGL unavailability or context loss.

### Backend / External / Worker Boundaries
- `app/api/contact/route.ts`: Validates payload, applies per-IP rate limit, calls Resend REST API when `RESEND_API_KEY` is configured, else returns `503` + structured `mailto:` / email / LinkedIn fallbacks.
- `workers/sourcecore-python.worker.ts`: Downloads Pyodide (`v0.28.3`) in Web Worker and executes pinned stdlib Python capsules (`racemind-undercut`, `livef1-dedup`) compared against `referenceVectors.json`. Because `/sourcecore` explicitly guarantees running Python in a real Python runtime rather than re-implementing in another language, it retains Pyodide WASM execution via minimal worker glue (or RustPython WASM evaluation).
- `lib/livePulse/githubSnapshot.ts`: Uses a build-time static snapshot (`fetchedAt: 2026-11-13T09:00:00Z`), zero runtime GitHub polling.

---

## 4. Environment, Toolchain & `rust-anything` Audit

### Local Host Environment (Windows)
- **Installed**: Node `v26.12.1`, Python `3.15` (`C:\Python315\python.exe`), MSVC Build Tools `link.exe` (`VC\Tools\MSVC\14.51.36231`), `cmake.exe`, `gh.exe`, `winget.exe`, Chrome (`chrome.exe`), Edge (`msedge.exe`), `claude.exe`, `agy.exe`, `100x` CLI `0.1.8`.
- **Not Yet Installed (Required before Cargo builds)**: `rustup`, `rustc`, `cargo`, target `wasm32-unknown-unknown`, `trunk`, `wasm-bindgen-cli`, `wasm-opt`, and `rust-anything` (`cargo install rust-anything` / `npm install -g rust-anything`).

### Evaluation of `erkamyaman/rust-anything`
Based on `erkamyaman/rust-anything` documentation:
- **Strengths**: Implements `analyze -> bridge -> record -> diff -> bench -> gate -> lift` to record TypeScript input/output ground-truth cases (`cases.jsonl`), compile Rust/WASM crates via `wasm-bindgen --kind wasm`, and block integration unless 100% behavioral equivalence holds alongside `cargo clippy` and tests.
- **Boundary**: Designed for pure functions, domain logic, parsers, solvers, and API modules (`lib/*`). **Does not** automatically translate React JSX component trees (`components/*`) or React Three Fiber / Three.js scene graphs (`components/world/*`) into `Leptos` or `Bevy`. Those layers require idiomatic Rust rewrites validated by unit tests and browser Puppeteer E2E QA (`scripts/qa-*.mjs`).

### Recommended Stack & Compatibility Matrix (Validated Versions)
- **Workspace Language**: Rust (Edition 2024)
- **Web UI**: `Leptos` (`v0.8.23` stable) compiled via `Trunk` to `wasm32-unknown-unknown` + static HTML route prerenderer (`frontier-tools`) for zero-JS SEO & `verify-production.mjs` parity.
- **3D Engine (`/world` & `/avatar`)**: `Bevy` (`v0.20.1`) + `wgpu` (WebGL2 fallback enabled alongside WebGPU for headless/Safari/Intel compatibility) + `avian3d` (`v0.8`, pure `glam`-native) OR `bevy_rapier3d` (`v0.37.0`, explicit Rapier constraint) + `glam` + `bevy_easings` / spline interpolation. Compiled as an independent lazy-loaded WASM module mounted ONLY on `/world` and `/avatar` (preventing Bevy WASM bloat from slowing down `/` and `/recruiter`).
- **Serialization & Math**: `serde`, `serde_json`, `glam`, `sha2` (SourceCore SHA-256 verification), deterministic seeded PRNG (`rand_chacha` / pure LCG parity with `lib/frontier/ml.ts`).
- **Vercel Deployment & APIs**: Static `dist/` output uploaded via Vercel (`vercel.json` clean routes + `Cache-Control` headers for `.pdf`/`.wasm`) + Vercel Native Rust Serverless Runtime (`vercel_runtime` v2 in `api/*.rs`) for `/api/contact` and `/resume/*.txt`.
