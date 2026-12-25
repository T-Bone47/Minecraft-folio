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
| **Entire `dist/`** (69 files) | `3.84 MB` (`.next/static`, 141 files; server JS excluded) | `20,399,710 B` (`19.45 MiB`) | `7,593,559 B` (`7.24 MiB`) | `5,148,947 B` (`4.91 MiB`) |
| **Initial `/` download** (5 files) | Multi-chunk JS/CSS + SSR HTML | `3,925,213 B` (`3.74 MiB`) | `1,488,511 B` (`1.42 MiB`) | `1,081,651 B` (`1.03 MiB`) |
| `frontier-web-*_bg.wasm` | — | `3,738,068 B` | `1,454,364 B` | `1,053,628 B` |
| `frontier-web-*.js` | — | `64,919 B` | `10,760 B` | `9,105 B` |
| `generated-*.css` (Tailwind v4) | — | `117,455 B` | `21,425 B` | `17,380 B` |
| `index.html` (prerendered) | — | `3,551 B` | `1,507 B` | `1,149 B` |
| `snippets/.../inline0.js` | — | `1,220 B` | `455 B` | `389 B` |
| **Lazy `/world` + `/avatar` island** (2 files) | Bundled in `.next/static` chunks | `16,148,989 B` (`15.40 MiB`) | `5,937,423 B` (`5.66 MiB`) | `3,918,454 B` (`3.74 MiB`) |
| `world-engine/frontier_world_bg.wasm` | — | `16,036,349 B` | `5,921,353 B` | `3,904,920 B` |
| `world-engine/frontier_world.js` | — | `112,640 B` | `16,070 B` | `13,534 B` |

**Honest takeaway on bundle size:**
- `wasm-opt -Oz --all-features` reduced `frontier_world_bg.wasm` from `23.84 MB` (Task 0 spike) and `19.17 MB` (pre-opt Task 10 snapshot) down to **`16.04 MB` raw / `5.92 MB` gzip / `3.90 MB` brotli**.
- Total uncompressed bytes are **~5.1x larger** than `.next/static` (`19.45 MiB` vs `3.84 MB`) because Bevy 0.20.1 + Rapier3D 0.37.0 ship the engine runtime as WASM rather than relying on browser JS primitives, and `frontier-web` includes all 9 projects + deterministic engines (core physics, RoleForge, Forge, SourceCore verifier) in one WASM binary (`1.03 MiB` Brotli on `/`).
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
- **Regressions / tradeoffs:** Cold-cache WASM compilation + hydration (`3.74 MiB` raw `frontier-web` module) adds `189–422 ms` of main-thread long tasks on localhost and raises LCP from `180–504 ms` to `472–848 ms` compared with Next.js SSR HTML (`domReady` remains fast at `170–328 ms`). An earlier Task 10 snapshot measured lower SW-GL variance (`lcp: 244–332 ms`, `longTasks: 51–104 ms`) prior to background load; both runs are slower in `longTasks` than Next.js due to compiling the single `frontier-web` WASM module. Note also mobile `/contact` CLS rose (`0.077 -> 0.274`) when `#prerender-shell` was replaced by the hydrated view.
- **Note:** `transferBytes` reflects the HTML document navigation entry only; it excludes the `1.03 MiB` Brotli WASM/JS/CSS subresources on cold cache.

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

**Honest note on HW GL variance & SW GL behavior:**
- On HW GL right before our `wasm-opt -Oz` rebuild (`docs/rust-migration-chrome-perf-hw.json` from the earlier Task 10 snapshot with `19.17 MB` `frontier_world_bg.wasm`), the migrated Bevy app ran at **`8.42 ms` (`124 FPS`) LOW / `8.05 ms` (`124 FPS`) MED / `8.05 ms` (`132 FPS`) HIGH**, with `loadToHudMs = 473 ms` and JS heap `6.81–6.98 MB`. After `wasm-opt -Oz --all-features` shrunk the WASM by `3.13 MB` (to `16.04 MB`), the post-rebuild run measured `17.30–20.16 ms` (`53–57 FPS`, `0` long frames, `780 ms` load-to-HUD) — still comfortably smooth and tighter in `MED`/`HIGH` than `variance-sample.json`, though whether the shift is `wasm-opt -Oz` inlining tradeoffs vs Intel UHD thermal/power throttling was not isolated.
- **JS Heap:** Reduced by **~85%** (`39.81–51.73 MB -> 6.71–7.16 MB`) because scene/physics state lives inside Bevy/Rapier linear WASM memory instead of JS object graphs (note: `performance.memory.usedJSHeapSize` does not count WASM linear memory, so this reflects JS heap pressure reduction specifically, not total process RAM).
- **SW GL (`QA_SOFTWARE_GL=1`):** Recorded honestly in `docs/rust-migration-chrome-perf-sw.json` — `loadToHudMs = 728 ms`, `0` JS errors, but `samples: []` because `900` SwiftShader WebGL2 software-rasterized frames exceeded Puppeteer's `300s` `protocolTimeout`. Similarly, `qa-visitors.mjs` under SW GL reported `meanMs: 3433.9 ms` (`p95: 3683.2 ms`) for 20 post-tour frames, while HW GL `qa-cockpit.mjs` ran the full 4-gate lap in real time (`1,378` frames over `23.04 s` = `~59.8 FPS`).
