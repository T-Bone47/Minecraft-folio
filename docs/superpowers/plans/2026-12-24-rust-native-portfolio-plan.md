# Rust-Native Engineering Portfolio Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Migrate the entire ASISH: THE ENGINEERING FRONTIER portfolio (`517` files, `68` route files, `23` computation subsystems, `/world` 3D campus, asset pipelines, and server endpoints) from Next.js/TypeScript/R3F to a genuine Rust Edition 2024 + WebAssembly workspace on branch `100x/rust-native-portfolio`, preserving all visual identity, behaviors, accessibility invariants, and live baselines.

**Architecture:** Approach A split Cargo workspace: `frontier-data` (canonical structs & registries) and `frontier-core` (all `23` deterministic engines ported via `erkamyaman/rust-anything` parity gates) compiled into both `frontier-web` (`Leptos 0.8` via `Trunk` with pre-compiled static Tailwind CSS and `frontier-tools` static HTML + query-rewritten `/recruiter`/`/dossier` + `/resume/*.txt` + `/404.html` + OG PNG/PDF builders) and an isolated lazy-loaded `frontier-world` (`Bevy 0.20` + `bevy_rapier3d 0.37` spatial queries + analytical `frontier-core` kinematics + `glam` + `wgpu` WebGL2/WebGPU + `web_sys::AudioContext` synth mounted only on `/world` and `/avatar`), plus a native Vercel Rust Serverless Function (`api/contact.rs` via `vercel_runtime` v2). Live production (`main`) remains untouched; preview verification uses `vercel` preview deployments (`vercel.json` `"framework": null` + typo redirects + security headers) and Puppeteer headless Chrome QA.

**Tech Stack:** Rust (Edition 2024, `wasm32-unknown-unknown`), `leptos 0.8`, `leptos_router`, `trunk`, `bevy 0.20`, `bevy_rapier3d 0.37` (or `avian3d 0.8` fallback if determined in Task 0 spike), `glam`, `wgpu` (`GL` WebGL2 + WebGPU), `serde` / `serde_json`, `sha2`, `wasm-bindgen`, `wasm-opt`, `vercel_runtime 2.x`, `erkamyaman/rust-anything`, Chrome Puppeteer QA (`scripts/qa-*.mjs`).

**Spec:** [docs/superpowers/specs/2026-12-24-rust-native-portfolio-design.md](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/superpowers/specs/2026-12-24-rust-native-portfolio-design.md)  
**Baseline:** [docs/RUST_MIGRATION_BASELINE.md](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/RUST_MIGRATION_BASELINE.md)

---

## Global Constraints

- Work strictly on branch `100x/rust-native-portfolio`; never push to `main` or modify production alias `https://asish-engineering-world.vercel.app/` without explicit approval.
- Keep `main` reference (`0ac043a`) intact in git history for `rust-anything` behavioral parity recording and regression diffs until final verification passes.
- Zero fabricated numbers: project count (`9`), facility count (`7`), metrics, commit SHAs, and benchmark timings derive strictly from canonical data and post-build measurements.
- Retain only minimal, explicitly documented JS shims: auto-generated `wasm-bindgen` glue, thin lazy `/world` loader (`static-bridge/world-loader.js` <= 80 lines), SourceCore Python Web Worker bootstrap (`static-bridge/sourcecore-python.worker.js` loading Pyodide `0.28.3` for true Python execution), and dev-only Puppeteer CI scripts.
- Preserve all WCAG 2.2 AA rules (`tests/accessibility.test.ts`), Chrome Era tokens & textures, custom 32x32 cursors, WebGL2 software GL support (`QA_SOFTWARE_GL=1`), and mobile `390x844` 0-overflow guarantees.
- Never bundle `RESEND_API_KEY` or secrets in WASM/client assets; mute audio during automated browser tests.
- Release optimization flags mandatory in root `Cargo.toml`: `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, plus `wasm-opt -Oz` verification.

## Review Focus

1. **WebGL2 Unavailable & Runtime Context Loss**: Navigating to `/world` or `/avatar` without WebGL2, or losing context mid-session via `WEBGL_lose_context`, must unmount any black canvas cleanly and render `2D ENGINEERING WORLD MAP ACTIVE` (`WorldFallback` SVG) or the canonical avatar portrait PNG without runtime errors. (Pinned in Task 8 & Task 10).
2. **Input, Focus Trap & Pointer Lock Race Conditions**: Pressing `M`, `~`, `Escape`, or clicking a station dialog while walking/driving must call `exitPointerLock()`, flush held directional/touch states, trap `Tab` strictly inside the CLI dialog while open (ignoring empty `Tab` matches and preserving `Shift+Tab`), and prevent background walking while typing. (Pinned in Task 5 & Task 9).
3. **Untrusted Boundary Inputs (Contact, RoleForge, SourceCore, Forge)**: `/api/contact` honeypot, XSS HTML in emails, overlong `4001`-char body, or cross-origin POST must reject cleanly; missing `RESEND_API_KEY` returns HTTP `503` with intact `mailto:` draft; RoleForge strips `<script>` tags and handles negated clauses (`"not looking for Python"`); SourceCore rejects mismatched SHA-256 digests without executing Python; Forge rejects cyclic graphs (`u -> v -> u`) and unknown block types. (Pinned in Task 2, Task 3, Task 4).
4. **Vehicle & Collision Numerical Boundary Stability**: Passing `dt = 0.0`, `dt = 1.0`, `NaN`/`Inf` steering, sustained barrier scraping against track bounds (`42.5m` / `47.5m`), and `2*PI -> 0` circular track phase wrap in `step_drive` must apply `WALL_CONTACT_SPEED (0.75)` once per contact and keep progress monotonic; player movement (`resolve_movement`) must slide cleanly along facility walls and never strand inside collision AABBs. (Pinned in Task 2 & Task 8).
5. **Mobile `390x844` Responsive Overflow & Touch Bounds**: All routes (especially `/dossier`, `/silicon`, `/forge`, `/roleforge`, `/world` 8-button `.frontier-hotbar`) must satisfy `scrollWidth <= innerWidth`, keep `.chrome-interaction-prompt` hidden on `max-width: 640px`, and support touch-hold acceleration on mobile without scrolling the viewport. (Pinned in Task 5, Task 6, Task 7, Task 10).

---

### Task 0: Toolchain Install, Cargo Workspace & Dual-WASM Spike

**Files:**
- Create: `Cargo.toml`, `Trunk.toml`, `rust-toolchain.toml`, `vercel.json`
- Create: `crates/frontier-data/Cargo.toml`, `crates/frontier-data/src/lib.rs`
- Create: `crates/frontier-core/Cargo.toml`, `crates/frontier-core/src/lib.rs`
- Create: `crates/frontier-wasm-bridge/Cargo.toml`, `crates/frontier-wasm-bridge/src/lib.rs`
- Create: `crates/frontier-web/Cargo.toml`, `crates/frontier-web/src/main.rs`, `crates/frontier-web/index.html`
- Create: `crates/frontier-world/Cargo.toml`, `crates/frontier-world/src/lib.rs`
- Create: `crates/frontier-tools/Cargo.toml`, `crates/frontier-tools/src/main.rs`
- Create: `static-bridge/world-loader.js`
- Test: headless Chrome smoke test script reading `dist/index.html` + lazy `/world` mount

**Interfaces:**
- Produces: Workspace build pipeline (`trunk build --release` + `wasm-bindgen --target web` for `frontier-world`), `wasm32-unknown-unknown` verified dependency lockfile, confirmed choice of `bevy_rapier3d 0.37` vs `avian3d 0.8`.

- [ ] **Step 1: Install & verify Rust + WASM + `rust-anything` toolchains (Owner-approved checkpoint)**
  - Run: `winget install Rustlang.Rustup` -> `rustup default stable` -> `rustup target add wasm32-unknown-unknown`
  - Install: `cargo install trunk wasm-bindgen-cli rust-anything --locked` (or `npm install -g rust-anything` + `cargo install trunk wasm-bindgen-cli`)
  - Verify: `rustc --version`, `cargo --version`, `trunk --version`, `wasm-bindgen --version`, `rust-anything doctor`.

- [ ] **Step 2: Author failing WebGL2 + Split-Bundle smoke assertion first**
  - Add temporary smoke test confirming `/world` triggers lazy download of `frontier_world_bg.wasm` while `/` does NOT request `frontier_world_bg.wasm`, and Chromium WebGL2 (`QA_SOFTWARE_GL=1`) initializes without panic.
  - Run smoke check before scaffolding: Expected FAIL (`dist/index.html` does not exist).

- [ ] **Step 3: Scaffold Cargo workspace & test Bevy/Physics WebGL2 compatibility**
  - Create workspace `Cargo.toml` (`edition = "2024"`, `[profile.release]` `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`).
  - Spike `bevy = "0.20"` (WebGL2 feature flags enabled, unused audio/asset bloat disabled) + `bevy_rapier3d = "0.37"` vs `avian3d = "0.8"` compiling to `--target wasm32-unknown-unknown`. Lock whichever physics crate builds cleanly with `glam` + WebGL2 without exceeding WASM linker/runtime limits (record choice in `.100x/decisions.tsv`).
  - Configure minimal `frontier-web` (`Leptos 0.8`) `/` + `/world` route where `/world` calls `static-bridge/world-loader.js` (`mount_frontier_world(canvas_id)`).

- [ ] **Step 4: Run build, measure baseline split sizes, verify green smoke test**
  - Run: `cargo check --workspace`, `trunk build --release`, `wasm-bindgen --target web --out-dir dist/world-engine target/wasm32-unknown-unknown/release/frontier_world.wasm`.
  - Verify Chrome headless renders `/` (`0` `frontier_world` requests) and `/world` (`1` lazy `frontier_world_bg.wasm` load, `0` console errors). Record measured byte sizes (never estimated) in `.100x/STATE.md`.

- [ ] **Step 5: Tag Stage 1 Core verdict & commit**
  - Log `100x log core ...`, tag `100x/core` after visual check of `/` + `/world` spike, commit workspace skeleton on `100x/rust-native-portfolio`.

---

### Task 1: Canonical Data Crate (`frontier-data`) & Build/Asset Tools (`frontier-tools`)

**Files:**
- Create: `crates/frontier-data/src/{lib.rs, chrome_era.rs, experience.rs, facilities.rs, projects.rs, role_resumes.rs, full_resume.rs, recruiter_summary.rs, hiring.rs, profile.rs, site.rs, start_here.rs, world_constants.rs, handoff_data.rs, silicon_data.rs}`
- Create: `crates/frontier-tools/src/{main.rs, validate.rs, pdf_gen.rs, cursor_gen.rs, og_gen.rs, sitemap_gen.rs, prerender.rs}`
- Test: `crates/frontier-data/tests/content_integrity.rs`, `crates/frontier-tools/tests/asset_parity.rs`

**Interfaces:**
- Consumes: Existing `data/*.ts`, `lib/sourcecore/fixtures.json`, `lib/sourcecore/generated/referenceVectors.json`, `lib/sourcecore/pinnedDigests.json`.
- Produces: Static Rust structs `PROJECTS` (`9` items), `FACILITIES` (`7` items), `SITE_COUNTS` (`facilities: 7`, `systems: 9`), `CHROME_ERA`, `ROLE_RESUMES`, `validate_content() -> Vec<ContentProblem>`, binary CLI `frontier-tools` emitting verified PDFs, `32x32` PNG cursors, `1200x630` OG PNGs, `sitemap.xml`, `robots.txt`, and static SEO HTML shells.

- [ ] **Step 1: Write failing content integrity & asset parity tests**
  - `validate_content_reports_zero_problems()` asserting `9` projects (`live-f1-intelligence`, `f1-lap-time-simulator`, `racemind-ai`, `f1-race-manager`, `ea-fc-intelligence`, `football-intelligence-os`, `vyaparpulse`, `saksham`, `racewise`), `7` facilities, non-empty limitations/next_iteration, valid `https://` URLs, and dynamic `SITE_COUNTS`.
  - Binary PNG comparison test verifying `frontier-tools` generates exact pixel-for-pixel `32x32` RGBA cursors matching `public/cursors/minecraft-*.png` and valid PDFs for all 3 generated resumes.
  - Run: `cargo test -p frontier-data -p frontier-tools` -> Expected FAIL (modules unimplemented).

- [ ] **Step 2: Port all `data/*.ts` registries into `crates/frontier-data`**
  - Derive `Serialize, Deserialize, Clone, Debug, PartialEq` on every canonical struct using verbatim values from `data/*.ts`.
  - Port `validate_content()` rules from `lib/validateContent.ts` & `lib/handoff/validation.ts`.

- [ ] **Step 3: Implement `frontier-tools` generators & validators**
  - Build pure-Rust PDF generator (exact layout/typography metrics from `scripts/generate-role-resumes.ts` & `scripts/lib/resumePdf.ts`), 5 pixel cursor PNG generator (`scripts/generate-cursors.mjs`), `1200x630` OG PNG generator (`image` + embedded pixel/bitmap glyph renderer matching `lib/og/renderOgCard.tsx`), and `sitemap.xml`/`robots.txt` emitter respecting `SITE_ORIGIN`/`VERCEL_ENV` rules from `lib/siteOrigin.ts`.

- [ ] **Step 4: Run tests, generate assets, commit**
  - Run: `cargo test -p frontier-data -p frontier-tools` -> Expected PASS (0 content problems, 5/5 cursor PNG pixel match, PDFs generated, `siteOrigin` rules green).
  - Run `100x verify add` for `content-integrity` and `site-origin`, commit.

---

### Task 2: `rust-anything` Parity Port — Physics, Telemetry, Garage, Strategy & Silicon (`frontier-core` Part 1)

**Files:**
- Create: `crates/frontier-core/src/{lib.rs, drive.rs, terrain.rs, garage.rs, strategy.rs, digital_twin.rs, fast_f1.rs, ghost_lap.rs, silicon.rs, audio_targets.rs}`
- Create: `crates/frontier-wasm-bridge/src/part1_exports.rs`
- Test: `crates/frontier-core/tests/part1_physics_telemetry.rs`, `.rust-anything/` recorded case traces (`cases.jsonl`)

**Interfaces:**
- Consumes: `glam::Vec2`/`Vec3`, `frontier_data::{FACILITIES, CHROME_ERA}`.
- Produces:
  - `drive::{new_drive, step_drive, steering_lock, steering_travel, steer_axis, track_phase, reference_input, generate_reference}`
  - `terrain::{sample_column, get_terrain_surface_y, collides_at, resolve_movement, depenetrate, is_circuit_area, is_path_area, is_facility_area, is_block_exposed, can_plant_tree_at}`
  - `garage::{solve_top_speed, simulate_vehicle_setup}`
  - `strategy::{simulate_strategy_laps, run_monte_carlo_race_simulation}`
  - `digital_twin::{validate_telemetry_schema, compute_lap_summary, create_lap_record, analyze_corners, solve_distance_aligned_deltas, analyze_sectors, generate_actionable_insights, perform_complete_lap_analysis, simulate_what_if_scenario}`
  - `fast_f1::compute_telemetry_correlation`, `ghost_lap::{get_ghost_lap_reference, sample_ghost_car_at_progress, compute_ghost_lap_delta}`
  - `silicon::{canonical_circuits, evaluate_circuit}`

- [ ] **Step 1: Record behavioral traces from `0ac043a` TypeScript oracle with `rust-anything`**
  - Extract pure TS wrappers / fixture runners for `drive.ts`, `terrainModel.ts`, `garage`, `strategy`, `digitalTwin`, and `silicon`.
  - Run `rust-anything record` capturing standard inputs plus Review Focus edge cases (`dt=0`, `dt=1`, `NaN`, sustained barrier impacts, `2*PI->0` wrap, wall slide along facility doorways, all 4 silicon truth tables).

- [ ] **Step 2: Write failing native Rust unit & property tests (`Review Focus` item 4)**
  - Port assertions from `tests/cockpit.test.ts`, `tests/f1GarageSetup.test.ts`, `tests/raceStrategy.test.ts`, `tests/digital-twin.test.ts`, `tests/ghostLapAndFastF1.test.ts`, `tests/siliconLogic.test.ts`, `tests/engineering-world.test.ts` + explicit edge-input tests.
  - Run `cargo test -p frontier-core` -> Expected FAIL (modules not created).

- [ ] **Step 3: Implement `frontier-core` Part 1 modules & `wasm-bindgen` parity bridge**
  - Match fixed-step `1/60s` bicycle kinematics, LCG/seeded Monte Carlo RNG (`u32` wrapping arithmetic matching JS `Math.imul`), terrain height/doorway cutouts (`to_collision_box`), and Boolean truth-table evaluators.
  - Expose JSON/typed wrappers in `crates/frontier-wasm-bridge`.

- [ ] **Step 4: Run `rust-anything diff` + `rust-anything gate` + `cargo test` + `100x verify`**
  - Run `rust-anything gate` against `cases.jsonl` (100% parity match required), verify `cargo test -p frontier-core` passes completely.
  - Register `drive` and `terrain` invariant checks in `100x verify add` and execute `100x verify mutate --edits verify/edits-part1.json` (showing seeded defects fail first!). Commit.

---

### Task 3: `rust-anything` Parity Port — RoleForge, Forge, Defense, ProofCast, X-Ray, SourceCore, Handoff, Chaos & CLI (`frontier-core` Part 2)

**Files:**
- Create: `crates/frontier-core/src/{roleforge.rs, forge.rs, defense.rs, trials.rs, xray.rs, ml.rs, pipeline.rs, proofcast.rs, live_pulse.rs, handoff.rs, sourcecore.rs, chaos.rs, cli.rs, dossier.rs, npc.rs, visitor.rs, contact_form.rs, resume_text.rs}`
- Create: `crates/frontier-wasm-bridge/src/part2_exports.rs`
- Test: `crates/frontier-core/tests/part2_engines.rs`

**Interfaces:**
- Produces: Complete pure-Rust implementations of:
  - `roleforge`: `sanitize_job_description_text`, `parse_job_description` (with negation + XSS strip), `match_requirements_to_evidence`, `compile_mission`, `compile_mission_v2` (branch-and-bound + greedy optimizer), `validate_compiled_mission`, `validate_evidence_node`, `generate_evidence_manifest`, `generate_evidence_brief`, `generate_evidence_passport`, `analyse_job_description`.
  - `forge`: `validate_forge_blueprint` (Kahn topological cycle detection + port type check), `execute_forge_pipeline` (bounding memory, quarantine/LRU dedup), `serialize_blueprint`, `parse_blueprint`.
  - `defense`, `trials`, `ml`, `pipeline`, `xray`: counterfactual engines, `run_experiment` (seed `47` / `81` deterministic LCG), `run_pipeline` (all 7 fault/repair pairs), `TraceRecorder` (`MAX_SPANS=500`), `build_execution_graph`, `run_push_to_prove_experiment`.
  - `sourcecore`: `validate_capsule_manifest`, `coerce_parameters`, `verify_capsule_integrity` (Rust `sha2::Sha256` against pinned `pinnedDigests.json`), `compare_outputs` (`NUMERIC_TOLERANCE = 1e-9`), `build_proof_report` (with explicit allowlist check).
  - `handoff`, `proofcast`, `live_pulse`, `dossier`, `chaos`, `cli`, `npc` (A* / waypoint pathfinding + kinematics), `visitor`, `contact_form` (validation + HTML escaping + `mailto:` draft builder).

- [ ] **Step 1: Record `rust-anything` parity traces for parser, DAG, optimizer, and SourceCore rules**
  - Capture `cases.jsonl` covering XSS inputs, negations, DAG cycle rejection, LRU eviction, SHA-256 verification, and CLI command parsing (`telemetry`, `garage`, `strategy`, `chaos`, `dossier`, `silicon`, `unknown`).

- [ ] **Step 2: Write failing native Rust test suite (`Review Focus` item 3)**
  - Cover all remaining unit suites (`tests/roleforge.test.ts`, `missionOptimizerV2.test.ts`, `jd-evidence.test.ts`, `forge.test.ts`, `defenseArena.test.ts`, `trials.test.ts`, `xray.test.ts`, `frontier.test.ts`, `proofcast.test.ts`, `livePulse.test.ts`, `handoff.test.ts`, `handoff-collaboration.test.ts`, `sourcecore.test.ts`, `chaosEngine.test.ts`, `cliCommands.test.ts`, `dossier.test.ts`, `npc-workforce.test.ts`, `visitor.test.ts`, `contact-form.test.ts`, `resume-brief.test.ts`).
  - Run `cargo test -p frontier-core` -> Expected FAIL.

- [ ] **Step 3: Implement all Part 2 Rust modules idiomatically**
  - Zero `unsafe`, bounded iteration caps on graphs/traces, clean Result error handling, shared constants synced with `frontier-data`.

- [ ] **Step 4: Pass `rust-anything gate`, `cargo test -p frontier-core`, and `100x verify`**
  - Verify 100% behavioral parity on `cases.jsonl` and >= 250 passing tests across Part 1 + Part 2. Seed and verify SourceCore digest-mismatch & Forge cycle-rejection mutations via `100x verify`. Commit.

---

### Task 4: Vercel Rust Backend (`api/contact.rs`), Static `/resume/*.txt` & `vercel.json` Routing

**Files:**
- Create: `api/contact.rs`, `crates/frontier-core/src/contact_rate_limit.rs`
- Modify: `Cargo.toml` (`[[bin]]` target for `api/contact.rs` on Vercel native Rust runtime), `vercel.json`, `crates/frontier-tools/src/prerender.rs` (`/resume.txt`, `/resume/ai-ml.txt`, `/resume/software-engineering.txt` static emitters)
- Test: `crates/frontier-core/tests/contact_handler.rs`

**Interfaces:**
- Consumes: `vercel_runtime v2`, `frontier_core::{contact_form, contact_rate_limit, resume_text}`, `frontier_data::{SITE_IDENTITY, ROLE_RESUMES}`, `reqwest` (`rustls-tls`) for `https://api.resend.com/emails`.
- Produces:
  - `POST /api/contact`: same-origin validation (`Origin` vs `Host` / `X-Forwarded-Host`), best-effort per-instance IP sliding window (`3` attempts / `10` min matching `lib/contactRateLimit.ts`), JSON body parse & validation, `503` structured fallback (`mailto:`, email, LinkedIn) when `RESEND_API_KEY` absent/blank, live Resend dispatch + `502` fallback on failure.
  - Static `dist/resume.txt` & `dist/resume/*.txt`: UTF-8 plain text responses (`404.html` HTTP `404` for unknown variants) matching `force-static` baseline.
  - `vercel.json`: `"framework": null`, clean `308` typo redirects (`/recruite* -> /recruiter`), `has: [{ type: "query" }]` routing for `/recruiter?role=*` & `/dossier?track=*`, PDF inline & `text/plain` headers, and security headers (`X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`).

- [ ] **Step 1: Write failing integration tests matching `tests/contact-form.test.ts`**
  - Test invalid JSON, per-field errors, honeypot rejection, cross-origin `403`, missing `RESEND_API_KEY` `503` with preserved draft `mailto:`, `429` rate-limit on 4th attempt, and static `/resume/ai-ml.txt` generation + `404` on unknown variant.
  - Run `cargo test --test contact_handler` -> Expected FAIL.

- [ ] **Step 2: Implement `api/contact.rs`, static resume text emitters, & `vercel.json` rules**
  - Configure `vercel.json` cleanly for static `dist/` + `api/contact.rs` binary detection without breaking `main` deployment settings.

- [ ] **Step 3: Run handler tests & commit**
  - Verify `cargo test --test contact_handler` passes all assertions. Commit.

---

### Task 5: Frontier Voxel Design System, Chrome Era Styles, Nav, Footer, CLI (`~`) & UI Primitives (`crates/frontier-web` Shell)

**Files:**
- Create: `crates/frontier-web/style/{voxel-tokens.css, voxel-materials.css, voxel-components.css, chrome-era.css, globals.css}`
- Create: `crates/frontier-web/src/{app.rs, router.rs, state.rs, components/mod.rs, components/nav.rs, components/footer.rs, components/status_bar.rs, components/voxel_ui.rs, components/cli_modal.rs, components/ambient.rs}`
- Test: `crates/frontier-web/tests/shell_a11y.rs` (DOM structure tests via `wasm-bindgen-test` or rendered HTML checks) + headless Chrome check

**Interfaces:**
- Consumes: `frontier-data`, `frontier-core::cli`, Leptos Reactive Signals (`RwSignal`, `provide_context`).
- Produces:
  - `<App />` with `<a href="#main-content">` strictly as the FIRST focusable child before any ambient FX or modal markup (`tests/accessibility.test.ts` rule!).
  - `<PortfolioNav />` (`aria-label="Primary navigation"`, `aria-current`, mobile drawer `aria-expanded` & `aria-controls="mobile-nav-drawer"`, More dropdown with `Escape` focus restore).
  - `<GlobalQuakeTerminal />` toggling on `` ` `` / `~`, implementing `role="dialog"`, `aria-modal="true"`, strict `Tab` focus trapping, autocomplete only when matches > 0, `Shift+Tab` never blocked.
  - Reusable UI primitives (`VoxelPanel`, `VoxelButton`, `VoxelCard`, `VoxelBadge`, `VoxelStatusLamp`, `VoxelDataScreen`, `VoxelTabs`, `VoxelModal`).
  - Typed route shell supporting SSR prerendering (`static` HTML strings cleanly generated by `frontier-tools`) + client hydration/mount.

- [ ] **Step 1: Port & consolidate stylesheets + responsive voxel rules (Trunk pre-build CSS hook)**
  - Configure `Trunk.toml` `[[hooks]]` (`stage = "pre_build"`) invoking standalone Tailwind v4 CLI (`@tailwindcss/cli`) to compile utility classes alongside `styles/voxel-*.css`, `app/chrome-era.css`, and `app/globals.css` into static CSS (zero JS runtime overhead), preserving every voxel bevel, 5 pixel cursors (`public/cursors/*.png`), print layout rules (`/summary`, `/dossier`), and `390x844` overflow constraints.

- [ ] **Step 2: Write failing accessibility & keyboard-trap assertions**
  - Verify skip link order, nav `aria-*` attributes, CLI dialog `Tab` trap, and mobile nav drawer non-overflow (`390x844`). Run -> Expected FAIL.

- [ ] **Step 3: Implement `Leptos 0.8` shell, Router (`40+` routes), CLI modal, and state contexts**
  - Wire reactive app store signals replacing Zustand persistence safely (catching `SecurityError` when `localStorage`/`sessionStorage` is denied per `qa-release-audio.mjs`).

- [ ] **Step 4: Build Trunk shell & verify a11y + CLI tests pass -> Commit**

---

### Task 6: Recruiter, Case Study, Resume, Contact & Core Content Routes (`frontier-web` Part 1)

**Files:**
- Create: `crates/frontier-web/src/pages/{home.rs, work.rs, work_detail.rs, recruiter.rs, summary.rs, dossier.rs, experience.rs, experience_detail.rs, experience_evidence.rs, about.rs, contact.rs, profile.rs, visit.rs, not_found.rs}`

**Interfaces:**
- Consumes: `frontier_data::{PROJECTS, FACILITIES, EXPERIENCE, EDUCATION, HIRING_FACTS, ROLE_RESUMES, RECRUITER_SUMMARY, START_HERE_PATH}`, `frontier_core::{dossier, handoff, visitor, contact_form}`, `/api/contact`.
- Produces: Complete pixel-authentic `Leptos` views for `/`, `/work`, `/work/:slug`, `/projects`, `/projects/:slug`, `/recruiter` (`?role=ai-ml|software-engineering` ordering), `/summary` (printable 1-page), `/dossier` (`?track=` responsive 2-page PDF view), `/experience` + `/experience/:slug` + `/experience/:slug/evidence`, `/about`, `/contact` (live POST + `mailto:` fallback + copy draft), `/profile`, `/visit` (5 visitor personas + tour controls + 3 project depths), and `/not-found`.

- [ ] **Step 1: Verify mobile & query-param contracts before coding each group**
  - Ensure `?role=ai-ml` orders `data-role-resume="ai-ml"` before `software-engineering` on `/recruiter`; ensure `/dossier` preserves zero horizontal overflow at `390x844`; ensure dynamic copy counts always render `SITE_COUNTS.systems` (`9`) and `SITE_COUNTS.facilities` (`7`).

- [ ] **Step 2: Implement routes cleanly inside `crates/frontier-web/src/pages/`**
  - Keep heading levels (`h1 -> h2 -> h3`) sequential, expose `id="main-content"`, and wire `/work/:slug` case-study badges cleanly to verified source links and interactive labs where applicable.

- [ ] **Step 3: Compile Trunk + run Chrome screenshot & HTTP checks on all Part 1 routes -> Commit**

---

### Task 7: Interactive Engineering Workbenches & SourceCore Vault (`frontier-web` Part 2)

**Files:**
- Create: `crates/frontier-web/src/pages/{garage.rs, strategy.rs, telemetry.rs, chaos.rs, silicon.rs, forge.rs, proofcast.rs, observatory.rs, roleforge.rs, roleforge_subpages.rs, multiverse.rs, handoff.rs, sourcecore.rs, engineering.rs}`
- Create: `static-bridge/sourcecore-python.worker.js`

**Interfaces:**
- Consumes: `frontier-core` Part 1 & Part 2 engines (`garage`, `strategy`, `fast_f1`, `ghost_lap`, `chaos`, `silicon`, `forge`, `proofcast`, `live_pulse`, `roleforge`, `defense`, `multiverse`, `handoff`, `xray`, `ml`, `pipeline`, `sourcecore`), Pyodide `0.28.3` worker bridge for SourceCore runnable capsules (`racemind-undercut`, `livef1-dedup`).
- Produces: Every interactive workbench (`14` route trees + dynamic subroutes):
  - `/garage`: SVG/Canvas downforce-drag & lap-time setup workbench (`Monza`, `Silverstone`, `Monaco`, `Spa`).
  - `/strategy`: Monte Carlo 53-lap tire degradation simulator & distribution histogram.
  - `/telemetry`: FastF1 GPS speed trace SVG comparator + ghost delta analyzer.
  - `/chaos`: 10,000 eps fault-injection ring buffer monitor (`4` scenarios).
  - `/silicon`: 4 clickable Redstone-to-Silicon logic circuits (`ABS`, `F1 DRS`, `Ring Buffer`, `4-bit ALU`) with live truth tables (horizontally scrollable table container on `< 400px` mobile without blowing out viewport), C++ firmware view, and derivation view.
  - `/forge`: Interactive SVG/HTML directed-graph editor + block palette + real-time topological validator + execution trace debrief + JSON blueprint import/export with size & allowlist checks.
  - `/proofcast` & `/proofcast/:role`: Interactive documentary player (`60s` / `3m` / `Director's Cut`), pause-to-inspect source panel, and JD evidence matcher.
  - `/observatory`: Static snapshot repository observatory (`5` repos, incident timeline, honest snapshot timestamp).
  - `/roleforge`, `/roleforge/defense`, `/roleforge/mission/:id`, `/roleforge/role/:slug`, `/roleforge/passport`, `/roleforge/review`: Full JD parser, skill requirement editor, evidence graph, mission optimizer V2, evidence brief export, and deterministic counterfactual Defense Arena.
  - `/multiverse`, `/multiverse/:slug`, `/multiverse/:slug/engineering`: All `4` interactive portals (`RaceMind`, `Live F1`, `Sentinel`, `VyaparPulse`) + 6-layer inspector.
  - `/handoff/*`: Hub, Ownership Ledger (enforcing withheld status), Decision Court, Code Review Workbench, Walkthroughs, Tasks, Feedback, Project Onboarding & Draft Question Builder.
  - `/engineering`, `/engineering/xray`, `/engineering/lab`, `/engineering/history`: Embedded 8 markdown docs (via `include_str!`), causal DAG X-Ray viewer, Push-to-Prove Lab, Historical Incident comparator.
  - `/sourcecore` & `/sourcecore/:capsule`: Digest verification in Rust -> Web Worker invocation of `static-bridge/sourcecore-python.worker.js` -> Rust conformance check (`compare_outputs`) against `referenceVectors.json` -> immutable ProofReport (refusing arbitrary Python strings and labeling `SOURCE_ONLY` candidate reactors honestly).

- [ ] **Step 1: Verify interactive state & SVG/Chart readability rules**
  - Check responsive stacking at `390x844` on `/silicon`, `/forge`, `/roleforge`, `/proofcast`, `/observatory`, `/handoff`, `/sourcecore`.

- [ ] **Step 2: Implement interactive workbench components & minimal `sourcecore-python.worker.js`**
  - Maintain strict proof separation: Systems Forge and Defense runs never fake GitHub metrics; SourceCore enforces SHA-256 verification before worker dispatch.

- [ ] **Step 3: Compile Trunk + test all interactive controls & console errors in headless Chrome -> Commit**

---

### Task 8: `Bevy 0.20` + `Rapier` + `glam` + `wgpu` 3D Engineering World & Avatar (`crates/frontier-world`)

**Files:**
- Create: `crates/frontier-world/src/{lib.rs, app.rs, textures.rs, terrain.rs, circuit.rs, facilities.rs, player.rs, avatar.rs, npc.rs, car.rs, drone.rs, raycast.rs, audio.rs, bridge.rs}`
- Modify: `static-bridge/world-loader.js`
- Test: `crates/frontier-world/tests/scene_geometry.rs` (headless ECS + fixed-step physics + terrain consistency tests)

**Interfaces:**
- Consumes: `frontier-core::{drive, terrain, npc, render_quality}`, `frontier-data::{FACILITIES, CHROME_ERA, WORLD_CONSTANTS}`, `bevy 0.20`, `bevy_rapier3d 0.37` (or `avian3d 0.8`), `glam`, `web_sys` (WebAudio + PointerLock + `webglcontextlost`).
- Produces:
  - Exports `start_campus_world(canvas_selector, initial_quality, bridge_handle)` and `start_avatar_preview(canvas_selector, bridge_handle)` via `wasm-bindgen`.
  - Procedural `16x16` / `512x64` RGBA `Image` generator (`textures.rs`) with `ImageSampler::nearest()` reproducing all Chrome Era metals, carbon weave, grass/stone/oak/water, curbs, track asphalt, and EA FC billboard.
  - Chunked `16x16` voxel terrain builder strictly driven by `frontier_core::terrain::is_block_exposed` + distance LOD toggling stone/path detail & shadow casters across `HIGH / MEDIUM / LOW / MOBILE`.
  - `7` distinct architectural voxel facilities positioned at `FACILITIES` coordinates + Central Plaza + RoleForge & Defense Kiosks + Collaboration Centre + Project Launch Bay (`Multiverse`) + Voxel trees & glowstone lanterns + oval track & pit wall.
  - `Rapier3D` static colliders synced to `FACILITIES` collision boxes + doorway cutouts (`collides_at`) + raycast crosshair block highlight (keeping `frontier_core::drive::step_drive` & `frontier_core::terrain::resolve_movement` as single analytical locomotion/vehicle authority so lap telemetry matches `rust-anything` traces 1:1).
  - First-person / third-person controller (`WASD`/Arrows, `Shift` sprint, `Space` jump, `V` perspective switch without changing `XYZ`, mouse pointer-lock look, touch input, `sessionStorage` save/restore tolerant of `SecurityError`).
  - Articulated Race Engineer avatar (`AvatarModel` + 6 Campus NPCs scheduled cleanly via `frontier_core::npc::step_npc_workforce`) + Orbit camera mode for `/avatar` (`Front`/`Side`/`Back`).
  - Driveable Chrome Era F1 car + Cockpit (`C` / `V` toggle) + Ghost car + 42s `CatmullRom` spline Drone Tour (`drone.rs`) + **`web_sys::AudioContext`** procedural pink-noise/engine/server synth (`audio.rs`, emitting exact gain curves including `0.36` full-throttle when unmuted while staying muted by default for headless QA parity) + optional `wasm-bindgen` callback hook mirroring `__frontierLapDriver` / `__frontierDriveState` for Puppeteer autonomous lap QA (`qa-cockpit.mjs`).

- [ ] **Step 1: Write failing native ECS unit tests for terrain exposure culling, facility coordinates, and F1 fixed-step completion**
  - Verify `sample_column` matches voxel block heights at all 7 facility approach coordinates; verify drone tour spline visits all `7` waypoints; verify Rapier colliders match `FACILITIES` pads cleanly. Run `cargo test -p frontier-world` -> FAIL.

- [ ] **Step 2: Build procedural textures, voxel chunk terrain mesh builder, circuit, and 7 facilities in Bevy**
  - Apply instancing/merged chunk meshes per `16x16` chunk + material cache reuse to keep draw calls & GPU memory lean.

- [ ] **Step 3: Implement player kinematics, F1 drive + cockpit, NPCs, drone tour, WebAudio, and avatar preview**
  - Enforce `FixedUpdate` at `60 Hz` (`1/60s`) paired with frame interpolation so physics parity is identical on `60 Hz`, `120 Hz`, and `15 Hz` software GL displays.

- [ ] **Step 4: Compile `--target wasm32-unknown-unknown --release`, optimize with `wasm-opt`, test under headless Chrome SwiftShader GL -> Commit**

---

### Task 9: `Leptos` `/world` HUD, Frontier Director & `/avatar` Shell + Fallback Recovery (`frontier-web` Part 3)

**Files:**
- Create: `crates/frontier-web/src/pages/{world.rs, avatar.rs}`
- Create: `crates/frontier-web/src/components/world/{boot.rs, hud.rs, hotbar.rs, world_map.rs, station_modal.rs, director_launcher.rs, experience_modal.rs, proof_inspector.rs, f3_diagnostics.rs, driving_hud.rs, touch_controls.rs, audio_controls.rs, fallback_2d.rs, avatar_fallback.rs}`

**Interfaces:**
- Consumes: `static-bridge/world-loader.js` typed bridge (`FrontierWorldHandle`), URL query parameters (`?quality=low|medium|high`, `?experience=`, `?mode=`, `?layer=`, `?roleforge=`, `?preset=`).
- Produces: Complete DOM overlay suite matching all `qa-*` selectors & IDs:
  - Boot overlay (`ENTER` button), live `XYZ: x.x / y.y / z.z` telemetry, `.frontier-hotbar` (`8` responsive buttons), `M` Cartographer World Map (`Return to spawn`), `[data-testid=drive-state]` + `[data-testid=cockpit-instruments]` (`Open The Drive`, `START THE DRIVE`, `EXIT CAR`, `Reset vehicle`), F3 `ENGINEERING DIAGNOSTICS [F3]` panel (`FPS`, `FRAME TIME`, `TRIANGLES`, `POSITION`), `.frontier-audio` controls, `.chrome-interaction-prompt` (hidden on `<= 640px`), touch directional controls (`aria-label="forward"`), Frontier Director 2.0 Showcase + Engineering Proof Inspector, RoleForge / Defense / XRay / Multiverse in-world modals.
  - WebGL2 missing or `webglcontextlost` handler switching immediately to `WorldFallback` (`2D ENGINEERING WORLD MAP ACTIVE` interactive SVG) and `3D preview unavailable` canonical portrait on `/avatar`.

- [ ] **Step 1: Verify selector & keyboard parity against `qa-controls-release.mjs`, `qa-cockpit.mjs`, `qa-release-audio.mjs`, `qa-avatar.mjs`, and `qa-visitors.mjs`**
  - Verify `gameplay_blocked()` exits `document.pointerLockElement`, zeroes directional holds, and suspends car/walk movement whenever Map, Modals, CLI, or Director overlays open.

- [ ] **Step 2: Implement reactive `Leptos` `/world` HUD, `/avatar` controls, and bidirectional Bevy event bindings**

- [ ] **Step 3: Compile full workspace (`frontier-web` + `frontier-world`), run Chrome visual & functional QA -> Commit**

---

### Task 10: Static Prerendering, `verify-production`, Complete E2E Browser QA & Performance Benchmarking

**Files:**
- Modify: `crates/frontier-tools/src/prerender.rs`, `scripts/verify-production.mjs` (sync `SYSTEMS = 9` or replace verification with Rust/Node oracle)
- Modify: `scripts/e2e-all-routes-audit.mjs` + run adapted `scripts/qa-*.mjs` against local Rust build (`http://127.0.0.1:8080` or `4173`)
- Create: `docs/RUST_MIGRATION_E2E_REPORT.md`, `docs/RUST_MIGRATION_BENCHMARKS.md`, `docs/screenshots/rust-migration/`

**Interfaces:**
- Produces: Static pre-rendered HTML files inside `dist/` for key crawler routes (`/`, `/recruiter`, `/work`, `/work/<slug>`, `/projects`, `/projects/<slug>`, `/about`, `/contact`, `/dossier`, `/observatory`, `/handoff`, `/handoff/ownership`, `/profile`, `/world`, `/summary`, `/visit`, `/engineering`), OpenGraph PNGs, PDFs, cursor PNGs, `sitemap.xml`, `robots.txt`.

- [ ] **Step 1: Run `frontier-tools build-all` + `trunk build --release` + `wasm-bindgen` + `wasm-opt -Oz`**
  - Inspect exact bundle composition inside `dist/`: JS byte total, `frontier_web_bg.wasm` raw/gzip/brotli size, `frontier_world_bg.wasm` raw/gzip/brotli size (loaded strictly on `/world` & `/avatar`).

- [ ] **Step 2: Run full `36`-point route/viewport audit + gameplay `qa-*` suite + `verify-production` against local served `dist/`**
  - Verify `36 / 36` routes return HTTP 200, `0` console/page errors, `0` horizontal overflow on desktop & `390x844` mobile.
  - Run `qa-controls-release`, `qa-release-audio`, `qa-cockpit`, `qa-avatar`, `qa-visitors`, `qa-voxel-design`, `qa-non-gameplay-performance`, and `qa-chrome-performance` under headless Chrome (`QA_SOFTWARE_GL=1` and hardware GL).
  - Run `100x shots` across viewports + check `contact-sheet.png` visually + run `100x text lint`.

- [ ] **Step 3: Perform `100x` Polish Passes (1–3) + Stage 5 Must-Not-Break Verification**
  - Fix any visual spacing, contrast, mobile target `< 44px`, or animation glitches surfaced by contact sheets and loop judges (`claude` judge if configured via `review.command`, or documented reviewer mode).
  - Run `100x verify status` and `100x verify mutate --all` confirming every logic ledger row holds and catches planted defects.

- [ ] **Step 4: Record real measured before/after benchmarks -> Commit**
  - Record exact side-by-side numbers (transfer bytes, LCP/FCP/CLS, FPS/frame ms, WASM init time, JS remaining %) cleanly without fabricating any faster/smaller claim that did not measure better. Commit.

---

### Task 11: Final Lift Audit, Documentation, Vercel Preview Deployment & `100x finish`

**Files:**
- Retire obsolete Next.js/React runtime code from the active workspace build tree once all parity gates, E2E browser suites, and benchmarks pass cleanly on `100x/rust-native-portfolio` (keeping `main` intact at `0ac043a` as full rollback!).
- Create: `docs/RUST_MIGRATION_ARCHITECTURE.md`, `docs/RUST_MIGRATION_COVERAGE.md`, `docs/RUST_MIGRATION_DEPLOYMENT.md`, `docs/RUST_FEATURE_PARITY_MATRIX.md`
- Update: `README.md` (Rust/WASM architecture, build commands, honest limits, deployment steps)

- [ ] **Step 1: Audit Rust coverage vs minimal JS interop**
  - Measure exact line/byte share of `.rs` vs remaining `.js` glue (`static-bridge/*.js`) and generated `wasm-bindgen` output. Document every line of retained JS and why browser APIs require it.

- [ ] **Step 2: Run Stage 6 Judge Rounds (`100x-judge`) cleanly**

- [ ] **Step 3: Deploy isolated Vercel Preview (`vercel` WITHOUT `--prod`)**
  - Run `cmd /c npx vercel --yes` (preview only — NO `--prod`!) or GitHub Actions preview build, capture exact Preview URL, run `verify-production.mjs <preview-url>` and `e2e-all-routes-audit.mjs` against `<preview-url>`. Verify `100%` pass!

- [ ] **Step 4: Tag `100x/ship`, complete `docs/RUST_MIGRATION_*.md` reports, run `100x finish --check` & `100x finish`, commit -> Present final migration report & await owner approval before any production merge.**

---

## Self-Review Verification Checklist

- [x] **Spec coverage:** Every section in `2026-12-24-rust-native-portfolio-design.md` (data crate, all 23 `lib/` engines via `rust-anything`, all 68 routes, PDFs/cursors/OGs/prerender, Bevy + Rapier3D + wgpu WebGL2 world, SourceCore Pyodide worker contract, `vercel_runtime` APIs, WASM bundle split, QA parity, Vercel preview deploy, full docs) maps directly to Tasks 0–11.
- [x] **Type/interface consistency:** Crate names (`frontier-data`, `frontier-core`, `frontier-wasm-bridge`, `frontier-web`, `frontier-world`, `frontier-tools`), filenames (`static-bridge/world-loader.js`, `static-bridge/sourcecore-python.worker.js`, `api/contact.rs`, `api/resume.rs`), and invariant constants (`7` facilities, `9` systems, `WALL_CONTACT_SPEED = 0.75`, `PLAYER_CLAMP_RADIUS = 49.0`) match identically across Spec, `.100x/project.md`, and all Tasks.
- [x] **Review Focus tests:** All 5 high-risk failure modes are explicitly named in Review Focus and wired into unit/parity/browser verification steps in Tasks 2, 3, 4, 5, 8, 9, and 10.
- [x] **Proportion & Clarity:** Each task lists concrete crate targets, input/output contracts, exact CLI/verification commands, and fail-first TDD gates without bloated inline transcripts.
