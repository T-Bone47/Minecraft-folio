# Rust-Native Engineering Portfolio — Architecture

This document describes the active Rust Edition 2024 and WebAssembly architecture on branch `100x/rust-native-portfolio`. Baseline commit `0ac043a` (`main`) stays intact as a rollback target.

## 1. Workspace crate topology

The root `Cargo.toml` defines six workspace crates plus one root binary package (`minecraft-folio-api`, `api/contact.rs`) for the Vercel Rust serverless contact endpoint.

```mermaid
flowchart TD
    DATA["frontier-data (canonical registries, SourceCore JSON/Py, validation)"]
    CORE["frontier-core (33 deterministic engines, math, collision, SHA-256)"]
    BRIDGE["frontier-wasm-bridge (cdylib/rlib serde JSON parity harness)"]
    WEB["frontier-web (Leptos 0.8.23 CSR shell, 52 route patterns)"]
    WORLD["frontier-world (Bevy 0.20.1 + Rapier3D 0.37.0 WebGL2 island)"]
    TOOLS["frontier-tools (static prerender, PDFs, cursors, OG PNG, sitemap)"]
    API["api/contact.rs (minecraft-folio-api, vercel_runtime 2.4.1)"]

    DATA --> CORE
    DATA --> WEB
    DATA --> WORLD
    DATA --> TOOLS
    CORE --> BRIDGE
    CORE --> WEB
    CORE --> WORLD
    CORE --> TOOLS
    CORE --> API
```

| Crate / Package | Kind | Responsibility |
| --- | --- | --- |
| `crates/frontier-data` | lib | Canonical structs and embedded JSON/data: 9 projects, 7 facilities, Chrome Era palette tokens, role/full resumes, handoff registries, silicon circuits, and internalized SourceCore fixtures/digests/Python sources under `crates/frontier-data/data/sourcecore/`. |
| `crates/frontier-core` | lib | 33 pure Rust computation modules (`drive`, `terrain`, `fast_f1`, `ghost_lap`, `garage`, `strategy`, `chaos`, `cli`, `ml`, `pipeline`, `defense`, `digital_twin`, `dossier`, `forge`, `frontier_director`, `handoff`, `live_pulse`, `multiverse`, `npc`, `proofcast`, `resume_text`, `roleforge`, `silicon`, `sourcecore`, `trials`, `visitor`, `world_bridge`, `xray`, `audio_targets`, `contact_form`, `contact_rate_limit`, `js_math`, `lib`). Uses `glam`, `serde`, `serde_json`, `indexmap`, and `sha2`. |
| `crates/frontier-wasm-bridge` | cdylib / rlib | JSON-based `wasm-bindgen` wrapper exposing `frontier-core` functions for parity checks and differential verification against recorded inputs. |
| `crates/frontier-web` | lib / bin | Leptos 0.8.23 CSR application built with Trunk and Tailwind v4 (`scripts/build-tailwind.mjs`). Mounts all portfolio routes, interactive labs, DOM modals, CLI overlay, `/world` HUD, and `/avatar` preview host. Embeds 8 engineering docs from `docs/*.md` via `include_str!` inside `src/pages/engineering.rs`. |
| `crates/frontier-world` | cdylib / rlib | Lazily loaded Bevy 0.20.1 + `bevy_rapier3d` 0.37.0 WebGL2 3D island (`cdylib` emitted to `dist/world-engine/`). Runs campus terrain, 7 facilities, oval track, voxel F1 car, ghost car, NPC workforce, drone tour, Web Audio synth, and avatar studio turntable. |
| `crates/frontier-tools` | bin / lib | Build-time generator (`build-all --out-dir dist`) producing 39 prerendered HTML files, `sitemap.xml`, `robots.txt`, plain-text resume mirrors (`/resume.txt`, `/resume/*.txt`), PDF resumes, pixel-art cursors, and OG PNG card. |
| `api/contact.rs` | bin (`contact`) | Vercel native Rust serverless function (`vercel_runtime 2.4.1`). Applies `frontier_core::contact_rate_limit` validation, per-IP rate limits, `64 KiB` body cap, 10 s `reqwest` timeout to Resend REST API, or returns HTTP `503` with structured `mailto:`, email, and LinkedIn fallbacks when unconfigured. |

---

## 2. Split-bundle loading and route prerendering

The release build (`scripts/build-release.mjs`) separates the 2D shell from the 3D engine so non-3D routes never download Bevy or Rapier3D:

1. `frontier-web` builds with Trunk (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`). Initial `/` payload is 5 files: `3,928,855 B` raw (`1,489,471 B` gzip, `1,081,782 B` brotli).
2. `frontier-world` builds separately as `target/wasm32-unknown-unknown/release/frontier_world.wasm`, runs through `wasm-bindgen --target web --no-typescript --out-dir dist/world-engine`, and passes `wasm-opt -Oz --all-features`. Resulting payload is 2 files: `16,148,989 B` raw (`5,937,423 B` gzip, `3,918,454 B` brotli).
3. `frontier-tools build-all --out-dir dist` injects `<meta>` tags, JSON-LD, and static `<div id="prerender-shell">` markup into route HTML files (including query-keyed `_prerender/recruiter-*.html` and `_prerender/dossier-*.html` targets mapped by `vercel.json` rewrites).
4. On browser boot, `frontier_web::mount_app()` removes `#prerender-shell` immediately before mounting Leptos `App` so duplicate landmarks never exist after hydration.
5. `static-bridge/world-loader.js` fetches `/world-engine/frontier_world.js` and `/world-engine/frontier_world_bg.wasm` only when visiting `/world` or `/avatar`. Leaving `/world` parks the persistent WebGL2 canvas inside an offscreen `#frontier-world-park` host instead of destroying it. Returning reuses that live canvas with zero extra WASM downloads.

---

## 3. 3D rendering, physics, and Web Audio pipeline (`/world` and `/avatar`)

- Rendering: Bevy 0.20.1 uses `default-features = false` with `webgl2`, `bevy_pbr`, `bevy_light`, `bevy_gizmos`, `bevy_picking`, and `mesh_picking`. Rust builds terrain chunks, facilities, oval circuit, F1 chassis, cockpit halo/dash, and avatar geometry from `crates/frontier-world/src/textures.rs` palettes.
- Ambient canvas isolation: `frontier-web` omits `MinecraftAtmosphere` and `CursorTelemetryFX` on `/world` and `/avatar` so `#frontier-world-canvas` or `#frontier-avatar-canvas` stays the sole `<canvas>`.
- Physics: Fixed-step `1/60 s` bicycle vehicle kinematics and campus terrain collision/depenetration run from `frontier_core::drive` and `frontier_core::terrain`. Rapier3D (`bevy_rapier3d` 0.37.0) handles static campus colliders and dynamic interactions (such as the kickable ball).
- WebGL2 fallback: `static-bridge/world-loader.js` and `crates/frontier-world/src/bridge.rs` listen for `webglcontextlost` and `webglcontextrestored`. On context loss or missing WebGL2, `frontier-web` sets `gameplay_blocked = true`. It then mounts the 2D SVG map (`WorldFallback`) on `/world` or the canonical portrait PNG on `/avatar`.
- **Web Audio synth:** `crates/frontier-world/src/audio.rs` synthesizes wind, ambient engine hum, server room hum, and driving pitch/filter gain targets via `web-sys` Web Audio nodes (`AudioContext`, `OscillatorNode`, `BiquadFilterNode`, `GainNode`). Deterministic pink-noise samples use the LCG coefficients in `generate_pink_noise_samples()`. All gains stay bounded by `frontier_core::audio_targets::driving_sound_targets()` (`0.01..=0.45`).

---

## 4. DOM modals, focus, and PointerLock contracts

- Skip link order: `<SkipLink />` renders first inside `<Router>`, preceding ambient FX, CLI pill, and `<PortfolioNav />`.
- **CLI modal & station modals:** Opening the Quake CLI (`~` / `` ` ``) or any facility modal exits PointerLock if active, sets `gameplay_blocked = true` so WASD/Space do not move the player behind modals, traps focus inside the modal, and restores focus on `Escape`.
- **Mobile controls:** Coarse-pointer touch controls separate drag-to-look delta tracking from button presses, avoid replaying stale deltas, and keep navigation toggle buttons at `44x44 px` minimum.
- **Storage safety:** All `localStorage` reads/writes guard against `SecurityError` so strict private browsing still boots `/world` and `/avatar`.

---

## 5. SourceCore isolation and SHA-256 gate

`/sourcecore` executes the original pinned Python modules (`racemind-undercut/undercut.py`, `livef1-dedup/dedup.py`) rather than Rust re-implementations, preserving the page's exact guarantee of running audited Python source.

1. Embedded Python files, `pinnedDigests.json`, `fixtures.json`, and `referenceVectors.json` live under `crates/frontier-data/data/sourcecore/`.
2. Before spawning a worker, Rust (`frontier_web::pages::sourcecore`) validates capsule ID allowlist membership, SHA-256 digest equality against manifest and pinned digests, parameter coercion/bounds, and event schemas.
3. `static-bridge/sourcecore-python.worker.js` rejects `postMessage`-supplied code and non-allowlisted capsule IDs. It verifies SHA-256 digests with WebCrypto (`crypto.subtle.digest`) and runs only packaged stdlib Python inside Pyodide `v0.28.3` from jsDelivr.
4. For unmodified reference fixtures, the page compares outputs field-by-field against native CPython reference vectors at `NUMERIC_TOLERANCE = 1e-9`. Custom user-edited parameters explicitly skip unmodified-vector comparison.
