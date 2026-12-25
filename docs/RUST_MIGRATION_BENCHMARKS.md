# Rust-Native Engineering Portfolio — Benchmarks (`0ac043a` vs `100x/rust-native-portfolio`)

**Baseline commit:** `0ac043a` (`main` — Next.js 15 / React 19 / Three.js + R3F / TypeScript)  
**Migrated branch:** `100x/rust-native-portfolio` (Rust Edition 2024 / Leptos 0.8.23 CSR + static prerender / Bevy 0.20.1 + Rapier3D 0.37.0 WebGL2)  
**Measured hardware:** 12th Gen Intel(R) Core(TM) i5-12450H (12 logical CPUs), 15.68 GiB RAM, Windows (`win32`), Intel(R) UHD Graphics (`D3D11`), Chrome `158.0.8127.18` (baseline) / `159.0.8154.113` (migrated).  
**Raw artifacts:** [docs/rust-bundle-sizes.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-bundle-sizes.json), [docs/rust-migration-non-gameplay-perf.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-non-gameplay-perf.json), [docs/rust-migration-chrome-perf-hw.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-chrome-perf-hw.json), [docs/rust-migration-chrome-perf-sw.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-chrome-perf-sw.json), [docs/RUST_MIGRATION_BASELINE.md](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/RUST_MIGRATION_BASELINE.md).

---

## 1. Bundle Sizes (Raw / Gzip / Brotli)

The Rust build splits the 2D portfolio shell (`frontier-web`) from the lazy 3D island (`frontier-world`, fetched ONLY on `/world` and `/avatar`). Release build uses `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, plus `wasm-opt -Oz --all-features` on `frontier_world_bg.wasm`.

| Artifact | Baseline `0ac043a` (`.next/static`) | Migrated Raw | Migrated Gzip (L9) | Migrated Brotli (Q11) |
| --- | ---: | ---: | ---: | ---: |
| **Entire `dist/`** (69 files) | `3.84 MB` (`.next/static`, 141 files; server JS excluded) | `20,403,352 B` (`20.40 MB`) | `7,594,502 B` (`7.59 MB`) | `5,149,180 B` (`5.15 MB`) |
| **Initial `/` download** (5 files) | Multi-chunk JS/CSS + SSR HTML | `3,928,855 B` (`3.93 MB`) | `1,489,471 B` (`1.49 MB`) | `1,081,782 B` (`1.08 MB`) |
| `frontier-web-*_bg.wasm` | — | `3,741,791 B` | `1,455,339 B` | `1,053,785 B` |
| `frontier-web-*.js` | — | `64,919 B` | `10,760 B` | `9,102 B` |
| `generated-*.css` (Tailwind v4) | — | `117,374 B` | `21,410 B` | `17,348 B` |
| `index.html` (prerendered) | — | `3,551 B` | `1,507 B` | `1,158 B` |
| `snippets/.../inline0.js` | — | `1,220 B` | `455 B` | `389 B` |
| **Lazy `/world` + `/avatar` island** (2 files) | Bundled in `.next/static` chunks | `16,148,989 B` (`16.15 MB`) | `5,937,423 B` (`5.94 MB`) | `3,918,454 B` (`3.92 MB`) |
| `world-engine/frontier_world_bg.wasm` | — | `16,036,349 B` | `5,921,353 B` | `3,904,920 B` |
| `world-engine/frontier_world.js` | — | `112,640 B` | `16,070 B` | `13,534 B` |

### JS Remaining % (from `docs/rust-bundle-sizes.json`)

| Scope | JS Bytes (Raw / Gzip / Brotli) | Total Scope Bytes (Raw / Gzip / Brotli) | JS Share (Raw / Gzip / Brotli) |
| --- | --- | --- | --- |
| Entire `dist/` (5 `.js` glue/worker files) | `195,488 B` / `33,243 B` / `28,128 B` | `20,403,352 B` / `7,594,502 B` / `5,149,180 B` | **`0.96%`** / **`0.44%`** / **`0.55%`** |
| Initial `/` download (2 `.js` glue files) | `66,139 B` / `11,215 B` / `9,491 B` | `3,928,855 B` / `1,489,471 B` / `1,081,782 B` | **`1.68%`** / **`0.75%`** / **`0.88%`** |
| Lazy `/world` island (`frontier_world.js`) | `112,640 B` / `16,070 B` / `13,534 B` | `16,148,989 B` / `5,937,423 B` / `3,918,454 B` | **`0.70%`** / **`0.27%`** / **`0.35%`** |

### Isolated WASM Fetch & Instantiate Timings (HW GL, Cold Cache, Localhost)

Recorded in [docs/rust-migration-qa-summary-fix-round-1.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-qa-summary-fix-round-1.json) (`measuredAt: 2026-12-25T18:00:33.693Z`, Chrome cache disabled):

| Route | Module | Decoded Size | Resource Fetch | `WebAssembly.instantiateStreaming` |
| --- | --- | ---: | ---: | ---: |
| `/` | `frontier-web-3bda04a32a11ba25_bg.wasm` | `3,741,791 B` | `36.4 ms` | **`14.1 ms`** |
| `/world` | `frontier-web-3bda04a32a11ba25_bg.wasm` | `3,741,791 B` | `36.1 ms` | **`17.3 ms`** |
| `/world` | `frontier_world_bg.wasm` | `16,036,349 B` | `123.6 ms` | **`154.0 ms`** |

*(DOM canvas check on `/world`: `canvasCount = 1`, `canvasIds = ["frontier-world-canvas"]`.)*

**Honest takeaway on bundle size:**
- `wasm-opt -Oz --all-features` reduced `frontier_world_bg.wasm` from `23.84 MB` (Task 0 spike) and `19.17 MB` (pre-opt Task 10 build) down to **`16.04 MB` raw / `5.92 MB` gzip / `3.90 MB` brotli**.
- Total uncompressed bytes are **`5.31x` larger** using consistent decimal MB (`20.40 MB` `dist/` vs `3.84 MB` `.next/static`) because Bevy 0.20.1 + Rapier3D 0.37.0 ship the engine runtime as WASM rather than relying on browser JS primitives, and `frontier-web` includes all 9 projects + deterministic engines (core physics, RoleForge, Forge, SourceCore verifier) in one WASM binary (`1.08 MB` Brotli on `/`).
- Split-bundle isolation works: `qa-split-bundle-spike.mjs` confirmed `/` makes **0 requests** for `frontier_world_bg.wasm`, and SPA navigation `/world -> / -> /world` makes **0 extra WASM fetches**.

---

## 2. 2D Non-Gameplay Route Web Vitals (Localhost, Cache Disabled)

Measured via `scripts/qa-release-routes.mjs` against `startVercelStaticServer` (`dist/`, `QA_SOFTWARE_GL=1`) vs `0ac043a` (`docs/non-gameplay-performance-results.json`).

| Route & Width | Baseline LCP | Migrated LCP | Baseline FCP | Migrated FCP | Baseline CLS | Migrated CLS | Baseline Long Tasks | Migrated Long Tasks | Baseline HTML Transfer | Migrated HTML Transfer | Overflow |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `/` (`1280px`) | `504 ms` | `848 ms` | `504 ms` | `848 ms` | `0.245` | **`0.000`** | `66 ms` | `354 ms` | `26,987 B` | **`3,851 B`** | `false` |
| `/recruiter` (`1280px`) | `204 ms` | `632 ms` | `204 ms` | `244 ms` | `0.258` | **`0.092`** | `58 ms` | `365 ms` | `17,201 B` | **`5,021 B`** | `false` |
| `/projects` (`1280px`) | `212 ms` | `676 ms` | `212 ms` | `264 ms` | `0.144` | **`0.022`** | `0 ms` | `374 ms` | `28,099 B` | **`4,875 B`** | `false` |
| `/contact` (`1280px`) | `180 ms` | `524 ms` | `180 ms` | `236 ms` | `0.077` | **`0.074`** | `58 ms` | `189 ms` | `11,925 B` | **`3,530 B`** | `false` |
| `/` (`390px`) | `212 ms` | `568 ms` | `212 ms` | `236 ms` | `0.157` | `0.157` | `51 ms` | `328 ms` | `26,987 B` | **`3,851 B`** | `false` |
| `/recruiter` (`390px`) | `192 ms` | `552 ms` | `192 ms` | `240 ms` | `0.056` | `0.121` | `54 ms` | `332 ms` | `17,201 B` | **`5,021 B`** | `false` |
| `/projects` (`390px`) | `232 ms` | `608 ms` | `232 ms` | `236 ms` | `0.150` | **`0.113`** | `60 ms` | `422 ms` | `28,099 B` | **`4,875 B`** | `false` |
| `/contact` (`390px`) | `200 ms` | `472 ms` | `200 ms` | `228 ms` | `0.077` | `0.274` | `66 ms` | `197 ms` | `11,925 B` | **`3,530 B`** | `false` |

**Honest takeaway on 2D Web Vitals:**
- **Wins:** Document HTML transfer dropped **70%–86%** (`26,987 B -> 3,851 B` on `/`, `28,099 B -> 4,875 B` on `/projects`), desktop CLS dropped sharply across every route (`0.245 -> 0.000` on `/`, `0.258 -> 0.092` on `/recruiter`, `0.144 -> 0.022` on `/projects`), and FCP stays around `228–264 ms` on most routes.
- **Regressions / tradeoffs:** Cold-cache WASM compilation + hydration (`3.74 MB` raw `frontier-web` module) adds `189–422 ms` of main-thread long tasks on localhost and raises LCP from `180–504 ms` to `472–848 ms` compared with Next.js SSR HTML (`domReady` remains fast at `170–328 ms`). An earlier Task 10 snapshot measured lower SW-GL variance (`lcp: 244–332 ms`, `longTasks: 51–104 ms`) prior to background load; both runs are slower in `longTasks` than Next.js due to compiling the single `frontier-web` WASM module. Note also mobile `/contact` CLS rose (`0.077 -> 0.274`) when `#prerender-shell` was replaced by the hydrated view.
- **Note:** `transferBytes` reflects the HTML document navigation entry only; it excludes the `1.08 MB` Brotli WASM/JS/CSS subresources on cold cache.

---

## 3. 3D Campus (`/world`, `1280x800`, Garage Approach)

Measured via `scripts/qa-chrome-performance.mjs` (`300` rAF samples per preset; Intel UHD Graphics `D3D11`).

| Metric | Baseline `0ac043a` (`chrome-performance-results.json`, 3rd-person) | Baseline `0ac043a` (`variance-sample.json`, 90 frames) | Migrated Post-`wasm-opt -Oz` (`rust-migration-chrome-perf-hw.json`, 1st-person) |
| --- | --- | --- | --- |
| **loadToHudMs** | `414 ms` | `932 ms` | `780 ms` (`473 ms` in pre-fix snapshot) |
| **LOW** mean / p95 / FPS | `6.96 ms` / `7.10 ms` / `144 FPS` | `10.22 ms` / `20.80 ms` / `95 FPS` | `17.30 ms` / `20.90 ms` / `57 FPS` |
| **MED** mean / p95 / FPS | `7.38 ms` / `13.80 ms` / `136 FPS` | `40.63 ms` / `27.80 ms` / `53 FPS` | `19.26 ms` / `27.80 ms` / `57 FPS` |
| **HIGH** mean / p95 / FPS | `8.05 ms` / `13.90 ms` / `123 FPS` | `21.16 ms` / `41.60 ms` / `45 FPS` | `20.16 ms` / `27.80 ms` / `53 FPS` |
| **Long frames (>50 ms)** | `0` / `0` / `0` | — | **`0` / `0` / `0`** |
| **JS Heap (LOW / MED / HIGH)** | `45.43 / 39.81 / 51.73 MB` | `26.38 / 36.13 / 42.97 MB` | **`6.71 / 7.06 / 7.16 MB`** |
| **Triangles (F3)** | `97,272` (`887` draw calls) | `91,602` (`472` draw calls) | `~21,552` (`1,796` ECS entities) |

**Honest note on HW GL variance & SW GL behavior (committed artifacts only):**
- The primary committed table above reflects [docs/rust-migration-chrome-perf-hw.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-chrome-perf-hw.json) post-`wasm-opt -Oz --all-features` (`16.04 MB` `frontier_world_bg.wasm`), measuring `17.30–20.16 ms` (`53–57 FPS`, `0` long frames, `780 ms` load-to-HUD) — smoother and tighter in `MED`/`HIGH` than `variance-sample.json`, with higher mean frame time than `0ac043a` `chrome-performance-results.json` (`6.96–8.05 ms`).
- **JS Heap:** Reduced by **~85%** (`39.81–51.73 MB -> 6.71–7.16 MB`) because scene/physics state lives inside Bevy/Rapier linear WASM memory instead of JS object graphs (note: `performance.memory.usedJSHeapSize` does not count WASM linear memory, so this reflects JS heap pressure reduction specifically, not total process RAM).
- **SW GL (`QA_SOFTWARE_GL=1`):** Recorded honestly in `docs/rust-migration-chrome-perf-sw.json` — `loadToHudMs = 728 ms`, `0` JS errors, but `samples: []` because `900` SwiftShader WebGL2 software-rasterized frames exceeded Puppeteer's `300s` `protocolTimeout`. Similarly, `qa-visitors.mjs` under SW GL reported `meanMs: 3433.9 ms` (`p95: 3683.2 ms`) for 20 post-tour frames, while HW GL `qa-cockpit.mjs` ran the full 4-gate lap in real time (`1,378` frames over `23.04 s` = `~59.8 FPS`).

