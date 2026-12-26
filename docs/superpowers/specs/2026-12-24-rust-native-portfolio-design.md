# Rust-Native Engineering Portfolio — Architecture & Design Specification

**Date:** 2026-12-24  
**Base Reference Commit:** `0ac043a` (`main` — preserved untouched as rollback and behavioral oracle)  
**Target Migration Branch:** `100x/rust-native-portfolio`  
**Selected Architecture:** Approach A — Split Cargo Workspace (`Leptos` CSR + Static SEO Prerendering + Lazy `Bevy` `/world` WASM Island + `vercel_runtime` APIs)  
**Baseline Audit:** [docs/RUST_MIGRATION_BASELINE.md](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/RUST_MIGRATION_BASELINE.md)

---

## 1. Intent & Engineering Objective

Migrate the entire **ASISH: THE ENGINEERING FRONTIER** portfolio (`517` files, `76,717` lines, `68` route files, `23` computation subsystems, `17` state stores, and the interactive 3D engineering campus `/world`) into an idiomatic, genuine Rust + WebAssembly application while keeping every feature, visual detail, recruiter workflow, and verified dataset intact.

The portfolio serves two distinct audiences equally well:
1. **Technical Recruiters & Engineering Managers**: sub-second 2D pages (`/`, `/recruiter`, `/summary`, `/dossier`, `/work`, `/contact`, role resumes) backed by crawlable HTML, OpenGraph images, verified GitHub links, and printable PDFs.
2. **Senior Engineers**: inspectable mathematical solvers, F1 setup/strategy/telemetry engines, Redstone-to-Silicon gates, Systems Forge DAG execution, X-Ray traces, RoleForge matching, SourceCore execution, and a responsive voxel 3D campus (`/world`).

---

## 2. Goals, Non-Goals & Anti-Goals

### Goals
- Make Rust (Edition 2024) the primary implementation language across UI (`Leptos 0.8`), domain engines (`frontier-core` / `frontier-data`), 3D rendering/physics (`Bevy 0.20` + `wgpu` + `bevy_rapier3d 0.37` + `glam`), asset/SEO tooling (`frontier-tools`), and Vercel backend handlers (`vercel_runtime` v2).
- Prove behavioral parity across core simulation, compiler, matching, and calculation logic using `erkamyaman/rust-anything` (`record -> bridge -> diff -> gate -> lift`) before lifting away TypeScript modules.
- Preserve Chrome Era pixel typography (`Press Start 2P`, `Silkscreen`, monospace), all 8 voxel CSS materials (`styles/voxel-*.css`), all 5 custom 32x32 pixel cursors, WCAG 2.2 AA accessibility rules, and all 9 canonical projects across 7 campus facilities.
- Keep `/` and all 2D recruiter pages lightweight by loading the Bevy/Rapier 3D WASM payload **only** on `/world` and `/avatar`.
- Maintain verifiable production-readiness via headless Chrome Puppeteer QA (`scripts/qa-*.mjs`) and isolated Vercel Preview deployment.

### Non-Goals
- Turning `/sourcecore`'s Pyodide Python execution claim into a fake Rust shim (`/sourcecore` explicitly guarantees running pinned CPython-compatible source in a real Python WASM runtime; Pyodide Web Worker stays explicitly bounded for Python execution while all SourceCore schema, digest verification, conformance checking, and UI run in Rust).
- Deploying automatically to the live production alias (`https://asish-engineering-world.vercel.app/`) without explicit owner approval.
- Inventing synthetic benchmark wins, fictional project stats, or hidden TypeScript business logic disguised as Rust.

### Anti-Goals
- Bundling `Bevy` + `Rapier3D` into `/` or `/recruiter` (which would inflict multi-megabyte 3D graphics initialization on recruiters reading plain text case studies).
- Leaving core domain logic (`lib/*`) or UI (`app/`, `components/`) in React/Next.js after the final lift.
- Disabling failing QA assertions (like `qa-controls-release.mjs` or `qa-release-audio.mjs`) to force green builds.

---

## 3. Architectural Constraints

1. **Data Consistency (`lib/siteFacts.ts`, `tests/copy-counts.test.ts`)**: Currently `data/projects.ts` holds **9** canonical systems (`live-f1-intelligence`, `f1-lap-time-simulator`, `racemind-ai`, `f1-race-manager`, `ea-fc-intelligence`, `football-intelligence-os`, `vyaparpulse`, `saksham`, `racewise`), and `data/facilities.ts` holds **7** campus facilities. Every route and asset must derive counts dynamically from canonical Rust data structs — never hardcoded literals (fixing the existing drift found in `scripts/verify-production.mjs` where `SYSTEMS = 7`).
2. **Browser Compatibility & Software WebGL**: `wgpu` inside `/world` and `/avatar` MUST support WebGL2 fallback (not WebGPU-only), so Intel UHD, mobile browsers, macOS Safari, and `QA_SOFTWARE_GL=1` headless CI Chrome render reliably. Runtime `webglcontextlost` and unavailable WebGL contexts MUST gracefully render the 2D `WorldFallback` SVG campus map and `/avatar` canonical PNG portrait.
3. **Accessibility Parity (`tests/accessibility.test.ts`)**:
   - First focusable element on every page is `<a href="#main-content">` skip link.
   - Primary nav declares `aria-label="Primary navigation"`, `aria-current`, `aria-expanded`, `aria-controls`.
   - Quake CLI overlay (`~` / `` ` ``) implements `role="dialog"`, `aria-modal="true"`, strict `Tab` focus trap when open, and zero empty `Tab` interception.
   - Heading hierarchy (`h1` -> `h2` -> `h3`) never skips levels.
   - Pointer Lock automatically exits (`document.exitPointerLock()`) whenever any modal, map, CLI, inspector, or HUD overlay blocks gameplay, releasing `WASD`/touch locks immediately.
4. **Crawler & Static Verification Parity**: Routes checked by `scripts/verify-production.mjs` (`/`, `/about`, `/work`, `/recruiter`, `/recruiter?role=ai-ml`, `/profile`, `/dossier`, `/observatory`, `/handoff`, `/contact`, `/world`, `/resume.txt`, `/resume/ai-ml.txt`, `/resume/software-engineering.txt`, OG PNGs, PDFs, cursor PNGs) must serve HTTP 200 with full crawlable HTML/metadata/assets.
5. **Security & Privacy**: Zero API keys in client WASM, zero runtime uncached GitHub polling (`/observatory` uses compile-time/static snapshot), zero arbitrary code execution in Systems Forge (`allowlist` block registry only), strict same-origin + honeypot + per-IP rate limiting + HTML escaping on `/api/contact`.

---

## 4. Considered Approaches & Final Selection

### Considered Alternatives
- **Approach A (Selected): Split Cargo Workspace — `Leptos 0.8` (Trunk CSR + Prerendered SEO HTML & Query Variants) + Lazy `Bevy 0.20` `/world` WASM Island + `vercel_runtime` v2 Functions**
  - Compiles `frontier-web` (`Leptos` + `frontier-core` + `frontier-data`) into a compact WASM bundle for instant recruiter/workbench UX, prerenders per-route SEO HTML + OpenGraph PNGs + PDFs + plain-text `/resume/*.txt` + `/sitemap.xml` + `/robots.txt` + `/404.html` via `frontier-tools` into `dist/`, lazily fetches the independent `frontier-world` (`Bevy` + `Rapier` + `wgpu` WebGL2/WebGPU) WASM module only on `/world` and `/avatar`, uses static `vercel.json` query rewrites for `/recruiter?role=...` and `/dossier?track=...` (preserving raw-HTTP `verify-production.mjs` parity and genuine HTTP `404` on unknown slugs), and deploys `/api/contact` on Vercel via `vercel_runtime` v2 (`api/contact.rs`).
- **Approach B (Rejected): `Axum` + `Leptos` SSR Container Server + Lazy `Bevy` Island**
  - Yields pure Rust SSR out of the box, **but** breaks native Vercel zero-ops static+serverless hosting (`https://asish-engineering-world.vercel.app/` preview pipeline) by requiring a persistent container runtime (Docker/Fly/Railway).
- **Approach C (Rejected as End State, Used as Internal Transition Discipline): Perpetual Hybrid `Next.js` Shell + Rust WASM Modules**
  - Keeps UI in React/TypeScript permanently, failing the core requirement ("make Rust the primary implementation language across the entire portfolio"). Instead, we use `rust-anything`'s strangler-fig parity testing **internally during migration** against the `0ac043a` TypeScript oracle, then lift completely into pure Rust `Leptos` + `Bevy`.

---

## 5. Cargo Workspace Architecture

```text
Minecraft-folio-main/
├── Cargo.toml                         # Workspace root (edition = "2024", opt-level="z" wasm release profile)
├── Trunk.toml                         # Builds crates/frontier-web into dist/ + pre-builds Tailwind CSS + copies static assets & world-engine
├── vercel.json                        # framework: null, 10 /recruite* 308 redirects, query rewrites (/recruiter, /dossier), headers, api/contact.rs
├── api/
│   └── contact.rs                     # vercel_runtime v2 POST handler (validation, rate-limit, Resend HTTP API, mailto fallback)
├── crates/
│   ├── frontier-data/                 # Canonical typed structs & static registries (9 projects, 7 facilities, Chrome Era palette, profiles, resumes, RoleForge taxonomy, Handoff, Silicon circuits)
│   ├── frontier-core/                 # All 23 deterministic engines ported via rust-anything + glam + serde (drive 1/60s, terrain 16x16 model, F1 garage/strategy/telemetry, ghost lap, chaos ring buffer, roleforge NLP/branch-and-bound compiler, systems forge DAG validator/executor, defense arena, trials, xray tracer, proofcast compiler, live pulse snapshot, npc kinematics/scheduler, cli parser/executor, dossier, contact validator, sourcecore schema/conformance/sha256)
│   ├── frontier-wasm-bridge/          # wasm-bindgen exports used by rust-anything differential testing & minimal SourceCore Pyodide Worker boundary
│   ├── frontier-web/                  # Leptos 0.8 full UI application (all 68 route families + static prerender mode, Chrome Era voxel styling, Quake CLI, workbenches, World HUD + 2D Fallback + AvatarFallback)
│   ├── frontier-world/                # Independent Bevy 0.20 + bevy_rapier3d 0.37 (spatial colliders & raycasting) + glam + wgpu (WebGL2/WebGPU) 3D WASM island mounted lazily on /world and /avatar: procedural voxel Image assets, exposure-culled chunks, 7 facilities, articulated NPCs & engineer, F1 car + cockpit + ghost car, drone Catmull-Rom camera, web_sys::AudioContext synth, typed MessageBridge
│   └── frontier-tools/                # Native Rust build/verification CLI: prerenders static route HTML + query snapshots (/recruiter?role=*, /dossier?track=*) + /resume/*.txt + sitemap.xml + robots.txt + 404.html + 1200x630 OpenGraph PNGs + PDFs + 32x32 cursor PNGs + copy-count & accessibility checks
├── crates/frontier-web/style/         # Preserved & unified styles/voxel-*.css + globals.css + chrome-era.css + Tailwind v4 pre-compiled static CSS
└── static-bridge/                     # Minimal audited JS shims (documented & bounded; zero business logic)
```

### Architectural Settlements (Resolved from Builder Check Review)
1. **Static Prerender + HTTP `404` + Query Variants (`/recruiter`, `/dossier`, `/resume/*.txt`)**:
   - **No unconstrained `/(.*) -> /index.html` catch-all**: `frontier-tools` statically renders `/404.html` (returning real HTTP `404` on `/projects/not-a-project`) alongside every valid dynamic slug in `PROJECTS`, `EXPERIENCES`, `HANDOFF`, `SOURCECORE`, `PROOFCAST`, `ROLEFORGE`, and `MULTIVERSE`.
   - **`/resume.txt` and `/resume/*.txt`** are generated as static UTF-8 text files into `dist/resume/` by `frontier-tools` (with `Content-Type: text/plain; charset=utf-8` headers in `vercel.json`), eliminating unnecessary serverless cold starts and leaving `api/contact.rs` as the sole `vercel_runtime` function.
   - **Query-sensitive routes (`/recruiter?role=...`, `/dossier?track=...`)**: `frontier-tools` generates static query variants (`/_prerender/recruiter-ai-ml.html`, `/_prerender/recruiter-software-engineering.html`, `/_prerender/dossier-architect.html`, etc.), and `vercel.json` routes them via `has: [{ type: "query", key: "role", ... }]` so raw `fetch()` checks (`verify-production.mjs`) see exact server-ordered HTML without JS execution.
   - **Indexing rules (`SITE_ORIGIN` / `VERCEL_ENV`)**: Build-time `frontier-tools` reads `SITE_ORIGIN`, `VERCEL_URL`, `VERCEL_ENV` matching `lib/siteOrigin.ts`, emitting `<meta name="robots" content="noindex">` and empty `sitemap.xml` on preview deployments while emitting canonical URLs only when explicit production origin + production target env match.
   - **`vercel.json` Parity**: Declares `"framework": null` for preview branches, carries all 10 `/recruite*` `308` permanent redirects, PDF inline headers, and security headers (`X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`) verbatim from `next.config.ts`.
2. **Single Physics Authority (`frontier-core` kinematics + `bevy_rapier3d` spatial/raycast layer)**:
   - `frontier-core::drive::step_drive` (`1/60s` bicycle model, `WALL_CONTACT_SPEED = 0.75`) and `frontier_core::terrain::{resolve_movement, depenetrate}` remain the sole analytical physics integration authority so lap times, doorway sliding, and `rust-anything` traces preserve exact parity with `0ac043a`.
   - `bevy_rapier3d` (`v0.37` at `FixedUpdate 60 Hz`, `f32`) mirrors static facility `COLLISION_BOXES` and terrain blocks specifically for Bevy 3D spatial queries and `BlockHighlight` crosshair raycasting.
3. **Audio, QA Hooks & `tests/` Migration**:
   - Campus audio in `crates/frontier-world/src/audio.rs` uses **`web_sys::AudioContext`** directly (pink-noise wind, sawtooth engine idle, sine server hum, exact gain curves including `0.36` full-throttle) rather than `cpal`/`bevy_audio`, preserving `qa-release-audio.mjs` Web Audio gain inspection and mute safety.
   - `frontier-world` + `frontier-web` preserve the DOM `data-testid` attributes (`drive-state`, `cockpit-instruments`, `avatar-preview`) and the optional dev/QA `window.__frontierLapDriver` callback bridge cleanly so all Puppeteer gameplay suites verify behavior identically.
   - Static regex/count/accessibility rules (`tests/accessibility.test.ts`, `tests/copy-counts.test.ts`, `scripts/verify-generated-assets.ts`) move directly into `frontier-tools` `cargo test` once TypeScript sources retire; `rust-anything` handles `lib/` parity gates (backed by deterministic `serde_json` cross-language diffs if any edge crate hits CLI Edition 2024 quirks).
4. **Styling Pipeline (Pre-built Static CSS via Tailwind CLI + Voxel CSS)**:
   - Running standalone Tailwind v4 CSS CLI (`@tailwindcss/cli`) as a `Trunk` pre-build hook outputs static CSS (`0` bytes of Tailwind runtime JS in browser) so all existing Tailwind utility layouts, mobile `390px` breakpoints, and `/summary` + `/dossier` `@media print` rules preserve 1:1 visual parity across `qa-voxel-design.mjs`.
5. **Atomic Full-Parity Migration**:
   - Branch `100x/rust-native-portfolio` targets complete 1:1 parity across all 68 route families, 9 systems, 7 custom voxel facilities, articulated NPCs/avatar, and interactive labs before retirement of TS/Next.js runtime code — executed incrementally across verified Tasks 0–11.

### Engine-to-Crate Mapping & `rust-anything` Verification Strategy
Every pure logic module in `lib/*` is extracted and verified via `erkamyaman/rust-anything`:
1. **`rust-anything analyze`** indexes the 134 code files in `lib/` and 14 registries in `data/`.
2. **`rust-anything bridge --kind wasm`** & **`rust-anything record`** execute TypeScript functions from `0ac043a` against deterministic fixtures + edge cases (negative inputs, zero speed, circular wrap `2*pi`, LRU eviction, XSS job descriptions, invalid DAG cycles, NaN/Inf bounds) to produce immutable JSONL truth traces (`cases.jsonl`).
3. Native Rust modules in `crates/frontier-core` pass **`rust-anything diff`**, **`rust-anything gate`** (`cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, 100% trace parity), plus **`100x verify`** property state checks.

### 3D Engine & Physics Design (`crates/frontier-world`)
- **Dual Build Isolation**: Compiled with `wasm-bindgen --target web` into `dist/world-engine/frontier_world_bg.wasm` + `frontier_world.js`, excluded from `frontier-web`'s main WASM so `/` never downloads 3D binaries.
- **Graphics (`wgpu`)**: Configured with `Backends::GL | Backends::BROWSER_WEBGPU` (preferring WebGL2 in headless/compatibility mode or auto-negotiating safely) + 4 `QualityProfile` tiers (`high`, `medium`, `low`, `mobile`) mapped directly from URL `?quality=` + HUD selector.
- **Procedural Voxel Textures (`16x16` RGBA `Image` buffers)**: Direct Rust port of `pseudo_noise` & `chromeSurfaces` (`engineer_*`, `chrome_*`, `grass_*`, `stone`, `stone_bricks`, `oak_*`, `water`, track/curb, `EAFCLed`) with `ImageSampler::nearest()` (`NearestFilter`, no mipmaps) for authentic crisp pixels with **zero external 3D texture network requests**.
- **Geometry & Instancing**: `16x16` exposure-culled terrain chunks derived strictly from `frontier_core::terrain::sample_column` & `is_block_exposed` (matching player walk height identically); batching / instanced materials for terrain, trees, lanterns, circuit curbs, pit wall, and all 7 facilities at `data/facilities.ts` coordinates.
- **Physics & Math (`glam` + `bevy_rapier3d 0.37`)**:
  - `glam::Vec3`/`Mat4`/`Quat` power camera splines (`CatmullRomCurve3` port for the 42s Drone Tour), player yaw/pitch look, articulated NPC limbs, and F1 chassis wheel transforms.
  - `bevy_rapier3d` (`FixedUpdate` at `60 Hz`, `f32` precision) backs solid spatial colliders (pit wall + facility AABBs with doorway cutouts + raycast block-highlight picking), synchronized cleanly with deterministic fixed-step `frontier_core::drive::step_drive` (`1/60s` bicycle model) and `frontier_core::terrain::resolve_movement` + `depenetrate` so lap times, barrier scrub (`WALL_CONTACT_SPEED = 0.75`), and doorway entry preserve exact baseline physics parity.
- **UI ↔ Bevy Sync**: Bidirectional typed ring/channel bridge (`FrontierWorldBridge`) backed by JS `CustomEvent`/shared buffer only as transport:
  - Leptos -> Bevy: hotbar warp (`1..8`), `FocusLocation`, `StartDrive`, `ExitCar`, `ResetCar`, `TogglePerspective` (`V`), `ToggleDroneTour`, `SetQuality`, `FreezeInput(bool)`.
  - Bevy -> Leptos HUD: throttled `~5–10 Hz` snapshots (`XYZ`, yaw, nearby target, F1 speed/RPM/throttle/brake/lap progress/sectors, F3 diagnostics `fps / frame_ms / entities / heap`, lap completion record injected into Digital Twin analyzer).
- **WebGL Context Loss & Fallback**: Canvas attaches `webglcontextlost`; on context loss or missing WebGL2 context (`is_webgl_available() == false`), `Leptos` immediately unmounts the canvas and switches to the `WorldFallback` 2D interactive SVG campus component (and `/avatar` switches to the canonical PNG portrait `<figure>`).

---

## 6. Documented Unavoidable JavaScript & External Glue

Per the Migration Engineering Rules, any retained JavaScript MUST be minimal, justified, and strictly bounded (target: **< 2% of application code**, **0% application/domain logic**):

| Artifact | Purpose & Technical Justification | Target Scope |
| --- | --- | --- |
| `Trunk` + `wasm-bindgen` generated glue | Browser standard limitation: browsers cannot natively import ES `.wasm` with arbitrary structs/closures or instantiate without a JS glue module. | Auto-generated at build time (zero handwritten logic). |
| `static-bridge/world-loader.js` (~60 lines) | Lazily fetches `/world-engine/frontier_world.js` on `/world` or `/avatar` route entry, detects `webgl2`/`webglcontextlost`, manages `PointerLock` fallback safely, and forwards events cleanly into Rust WASM callbacks. Avoids bloating `/` WASM bundle with Bevy. | Thin dynamic loader + DOM event listener (< 80 lines). |
| `static-bridge/sourcecore-python.worker.js` (~120 lines) | `/sourcecore` contract requires executing pinned Python modules (`undercut.py`, `dedup.py`) in WebAssembly CPython (Pyodide `v0.28.3` CDN). Pyodide distributes a JS Worker bootstrap (`importScripts("pyodide.js")`). All input validation, SHA-256 checking, conformance comparison, and reporting remain 100% Rust in `frontier-core` / `frontier-web`. | Strictly scoped to Pyodide Web Worker runtime initialization. |
| `scripts/qa-*.mjs` (Dev/CI only) | External Puppeteer/Chrome headless browser verification suite checking parity against `0ac043a` without compiling Playwright inside Rust. Never shipped to production bundle. | CI / QA test runner only. |

---

## 7. Optimization Strategy (Unfabricated, Measured Only After Build)

- Cargo `[profile.release]`: `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`.
- Post-build `wasm-opt -Oz --enable-bulk-memory --enable-sign-ext` run by Trunk and `frontier-tools`.
- Strict splitting: `frontier-web.wasm` (`2D` recruiter UX + `23` engines) remains independent from `frontier_world.wasm` (`Bevy + Rapier3D + wgpu`).
- Static pre-rendering in `frontier-tools`: writes static HTML shells for core recruiter routes + `/sitemap.xml` + `/robots.txt` + `1200x630` PNG OG cards + PDFs + `32x32` pixel cursors at build time so `FCP`/`LCP` and social cards require zero runtime waiting.
- Pre-compressed delivery via Vercel Brotli + aggressive cache headers on immutable hashed `.wasm` files.

---

## 8. Open Decisions Left to Builder / Implementation Plan

- Crate-level exact micro-versions (`bevy_rapier3d 0.37` vs `avian3d 0.8` fallback if `bevy_rapier3d`'s `wgpu`/`nalgebra` dependency tree exhibits a `wasm32-unknown-unknown` link issue on MSVC/Windows — verified in Plan Task 0 before committing physics implementation!).
- Exact choice of lightweight Rust PNG/font rasterizer inside `frontier-tools` (`image` + `ab_glyph` / `tiny-skia`) for `1200x630` OG PNG cards and `32x32` pixel cursors, and PDF generator (`printpdf` / lightweight Rust PDF writer mirroring `scripts/lib/resumePdf.ts`).
- Whether `vercel_runtime` builds Rust functions automatically via Vercel CLI preview builds (`vercel deploy`) or via GitHub Actions prebuilt output upload (verified in Plan Task 4 / Task 11).
