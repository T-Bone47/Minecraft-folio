# Rust-Native Engineering Portfolio — Benchmarks (`0ac043a` vs `100x/rust-native-portfolio`)

Baseline commit: `0ac043a` (`main`: Next.js 15, React 19, Three.js + R3F, TypeScript).  
Migrated branch: `100x/rust-native-portfolio` (Rust Edition 2024, Leptos 0.8.23 CSR + static prerender, Bevy 0.20.1 + Rapier3D 0.37.0 WebGL2).  
Measured hardware: 12th Gen Intel(R) Core(TM) i5-12450H (12 logical CPUs), 15.68 GiB RAM, Windows (`win32`), Intel(R) UHD Graphics (`D3D11`), Chrome `158.0.8127.18` (baseline) / `159.0.8154.113` (migrated).  
Raw artifacts: [docs/rust-bundle-sizes.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-bundle-sizes.json), [docs/rust-migration-non-gameplay-perf.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-non-gameplay-perf.json), [docs/rust-migration-chrome-perf-hw.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-chrome-perf-hw.json), [docs/rust-migration-chrome-perf-sw.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-chrome-perf-sw.json), [docs/RUST_MIGRATION_BASELINE.md](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/RUST_MIGRATION_BASELINE.md).

---

## 1. Bundle sizes (raw, gzip, brotli)

The Rust build splits the 2D portfolio shell (`frontier-web`) from the lazy 3D island (`frontier-world`, fetched ONLY on `/world` and `/avatar`). Release build uses `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, plus `wasm-opt -Oz --all-features` on `frontier_world_bg.wasm`.

| Artifact | Baseline `0ac043a` (`.next/static`) | Migrated Raw | Migrated Gzip (L9) | Migrated Brotli (Q11) |
| --- | ---: | ---: | ---: | ---: |
| **Entire `dist/`** (69 files) | `3.84 MB` (`.next/static`, 141 files, server JS excluded) | `20,402,901 B` (`20.40 MB`) | `7,594,941 B` (`7.59 MB`) | `5,150,214 B` (`5.15 MB`) |
| **Initial `/` download** (5 files) | Multi-chunk JS/CSS + SSR HTML | `3,927,460 B` (`3.93 MB`) | `1,489,509 B` (`1.49 MB`) | `1,081,708 B` (`1.08 MB`) |
| `frontier-web-*_bg.wasm` | — | `3,739,191 B` | `1,455,193 B` | `1,053,533 B` |
| `frontier-web-*.js` | — | `65,445 B` | `10,825 B` | `9,162 B` |
| `generated-*.css` (Tailwind v4) | — | `118,053 B` | `21,531 B` | `17,469 B` |
| `index.html` (prerendered) | — | `3,551 B` | `1,505 B` | `1,155 B` |
| `snippets/.../inline0.js` | — | `1,220 B` | `455 B` | `389 B` |
| **Lazy `/world` + `/avatar` island** (2 files) | Bundled in `.next/static` chunks | `16,149,868 B` (`16.15 MB`) | `5,937,766 B` (`5.94 MB`) | `3,919,560 B` (`3.92 MB`) |
| `world-engine/frontier_world_bg.wasm` | — | `16,037,228 B` | `5,921,696 B` | `3,906,026 B` |
| `world-engine/frontier_world.js` | — | `112,640 B` | `16,070 B` | `13,534 B` |

### JS remaining % (`docs/rust-bundle-sizes.json`)

| Scope | JS Bytes (Raw / Gzip / Brotli) | Total Scope Bytes (Raw / Gzip / Brotli) | JS Share (Raw / Gzip / Brotli) |
| --- | --- | --- | --- |
| Entire `dist/` (5 `.js` glue/worker files) | `196,036 B` / `33,319 B` / `28,198 B` | `20,402,901 B` / `7,594,941 B` / `5,150,214 B` | **`0.96%`** / **`0.44%`** / **`0.55%`** |
| Initial `/` download (2 `.js` glue files) | `66,665 B` / `11,280 B` / `9,551 B` | `3,927,460 B` / `1,489,509 B` / `1,081,708 B` | **`1.70%`** / **`0.76%`** / **`0.88%`** |
| Lazy `/world` island (`frontier_world.js`) | `112,640 B` / `16,070 B` / `13,534 B` | `16,149,868 B` / `5,937,766 B` / `3,919,560 B` | **`0.70%`** / **`0.27%`** / **`0.35%`** |

### Isolated WASM fetch and instantiate timings (HW GL, cold cache, localhost)

Recorded in [docs/rust-migration-qa-summary-fix-round-1.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-qa-summary-fix-round-1.json) (`measuredAt: 2026-12-25T18:00:33.693Z`, Chrome cache disabled):

| Route | Module | Decoded Size | Resource Fetch | `WebAssembly.instantiateStreaming` |
| --- | --- | ---: | ---: | ---: |
| `/` | `frontier-web-3bda04a32a11ba25_bg.wasm` | `3,741,791 B` | `36.4 ms` | **`14.1 ms`** |
| `/world` | `frontier-web-3bda04a32a11ba25_bg.wasm` | `3,741,791 B` | `36.1 ms` | **`17.3 ms`** |
| `/world` | `frontier_world_bg.wasm` | `16,036,349 B` | `123.6 ms` | **`154.0 ms`** |

- *(Note: bundle sizes in Section 1 were regenerated after the consolidated final fix wave; isolated fetch/instantiate timings below are from `docs/rust-migration-qa-summary-fix-round-1.json`.)*

**Honest takeaway on bundle size:**
- `wasm-opt -Oz --all-features` reduced `frontier_world_bg.wasm` from `23.84 MB` (Task 0 spike) and `19.17 MB` (pre-opt Task 10 build) down to **`16.04 MB` raw / `5.92 MB` gzip / `3.90 MB` brotli**.
- Total uncompressed bytes are `5.31x` larger in decimal MB (`20.40 MB` `dist/` vs `3.84 MB` `.next/static`). Bevy 0.20.1 and Rapier3D 0.37.0 ship their runtime inside WASM, and `frontier-web` bundles all 9 projects and deterministic engines into one `1.08 MB` brotli module on `/`.
- Split-bundle isolation works: `qa-split-bundle-spike.mjs` confirmed `/` makes **0 requests** for `frontier_world_bg.wasm`, and SPA navigation `/world -> / -> /world` makes **0 extra WASM fetches**.

---

## 2. 2D non-gameplay route Web Vitals (localhost, cache disabled)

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
- Wins: HTML transfer dropped 70%–86% (`26,987 B -> 3,851 B` on `/`, `28,099 B -> 4,875 B` on `/projects`). Desktop CLS dropped on every route (`0.245 -> 0.000` on `/`, `0.258 -> 0.092` on `/recruiter`, `0.144 -> 0.022` on `/projects`), and FCP stays around `228–264 ms` on 7 of 8 route/width samples (`/` `1280px` is `848 ms`).
- Tradeoffs: Cold-cache WASM compile and hydration (`3.74 MB` raw `frontier-web`) adds `189–422 ms` of long tasks and raises LCP (`180–504 ms -> 472–848 ms`), while `domReady` stays `170–328 ms`. Mobile `/contact` CLS rose (`0.077 -> 0.274`) when hydration replaced `#prerender-shell`.
- Note: `transferBytes` counts only the HTML navigation entry. It excludes the `1.08 MB` brotli WASM/JS/CSS subresources on cold cache.

---

## 3. 3D campus (`/world`, `1280x800`, garage approach)

Measured via `scripts/qa-chrome-performance.mjs` (`300` rAF samples per preset, Intel UHD Graphics `D3D11`).

| Metric | Baseline `0ac043a` (`chrome-performance-results.json`, 3rd-person) | Baseline `0ac043a` (`variance-sample.json`, 90 frames) | Migrated Post-`wasm-opt -Oz` (`rust-migration-chrome-perf-hw.json`, 1st-person) |
| --- | --- | --- | --- |
| **loadToHudMs** | `414 ms` | `932 ms` | `780 ms` |
| **LOW** mean / p95 / FPS | `6.96 ms` / `7.10 ms` / `144 FPS` | `10.22 ms` / `20.80 ms` / `95 FPS` | `17.30 ms` / `20.90 ms` / `57 FPS` |
| **MED** mean / p95 / FPS | `7.38 ms` / `13.80 ms` / `136 FPS` | `40.63 ms` / `27.80 ms` / `53 FPS` | `19.26 ms` / `27.80 ms` / `57 FPS` |
| **HIGH** mean / p95 / FPS | `8.05 ms` / `13.90 ms` / `123 FPS` | `21.16 ms` / `41.60 ms` / `45 FPS` | `20.16 ms` / `27.80 ms` / `53 FPS` |
| **Long frames (>50 ms)** | `0` / `0` / `0` | — | **`0` / `0` / `0`** |
| **JS Heap (LOW / MED / HIGH)** | `45.43 / 39.81 / 51.73 MiB` | `26.38 / 36.13 / 42.97 MiB` | **`6.71 / 7.06 / 7.16 MiB`** |
| **Triangles (F3)** | `97,272` (`887` draw calls) | `91,602` (`472` draw calls) | `~21,552` (`1,796` ECS entities) |

**Honest note on HW GL variance & SW GL behavior (committed artifacts only):**
- The primary table reflects [docs/rust-migration-chrome-perf-hw.json](file:///c:/Users/dream/Downloads/Minecraft-folio-main/docs/rust-migration-chrome-perf-hw.json) after `wasm-opt -Oz --all-features` (`16.04 MB` `frontier_world_bg.wasm`). It measures `17.30–20.16 ms` (`53–57 FPS`, `0` long frames, `780 ms` load-to-HUD), tighter on `MED`/`HIGH` than `variance-sample.json` and slower in mean frame time than `chrome-performance-results.json` (`6.96–8.05 ms`).
- JS heap dropped by ~85% (`39.81–51.73 MiB -> 6.71–7.16 MiB`) because Bevy and Rapier keep state in linear WASM memory. Because `performance.memory.usedJSHeapSize` omits WASM linear memory, this reflects JS heap reduction rather than total process RAM.
- SW GL (`QA_SOFTWARE_GL=1`) in `docs/rust-migration-chrome-perf-sw.json` recorded `loadToHudMs = 728 ms` and `0` JS errors, but `samples: []` because `900` SwiftShader frames exceeded Puppeteer's `300s` `protocolTimeout`. Similarly, `qa-visitors.mjs` SW GL averaged `3433.9 ms` (`p95: 3683.2 ms`), while HW GL `qa-cockpit.mjs` ran `1,378` frames in `23.04 s` (`~59.8 FPS`).

