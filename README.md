# ASISH: THE ENGINEERING FRONTIER

A Rust and WebAssembly interactive engineering portfolio with a lazy-loaded Bevy 0.20 + Rapier3D WebGL2 campus, deterministic motorsport and systems labs, and static SEO prerendering.

Production domain: [https://asish-engineering-world.vercel.app](https://asish-engineering-world.vercel.app).  
Author: Asish Oliver M, Motorsport Software Engineer and AI/ML Systems Specialist.  
Education: B.Tech Computer Science and Engineering, VIT-AP University.  
Location: Trichy, Tamil Nadu, India (`10.7905° N, 78.7047° E`).  
Contact: `dreamteamoliver@gmail.com` · [GitHub @T-Bone47](https://github.com/T-Bone47) · [LinkedIn](https://www.linkedin.com/in/asish-oliver-56b454324).

---

## Architecture and crate map

The active branch (`100x/rust-native-portfolio`) replaces the Next.js 15 / React 19 / R3F runtime with a Rust Edition 2024 workspace. `main` (`0ac043a`) stays untouched as a rollback baseline.

| Package / Path | Role |
| --- | --- |
| `crates/frontier-data` | Canonical registries (`9` systems, `7` facilities, resumes, handoff records, silicon circuits) and internalized SourceCore JSON/Python fixtures. |
| `crates/frontier-core` | `33` deterministic simulation and validation modules (`drive`, `terrain`, `fast_f1`, `strategy`, `chaos`, `cli`, `forge`, `silicon`, `sourcecore`, `roleforge`, `handoff`, etc.). |
| `crates/frontier-wasm-bridge` | `wasm-bindgen` parity harness wrapping `frontier-core` over serde JSON. |
| `crates/frontier-web` | Leptos `0.8.23` CSR shell (`52` route patterns), Tailwind v4 CSS, modals, CLI overlay, `/world` HUD, and `/avatar` host. |
| `crates/frontier-world` | Lazy Bevy `0.20.1` + Rapier3D `0.37.0` WebGL2 3D island (`dist/world-engine/`), loaded only on `/world` and `/avatar`. |
| `crates/frontier-tools` | Static site generator emitting prerendered HTML, `sitemap.xml`, `robots.txt`, plain-text resumes, PDFs, pixel cursors, and OG PNG. |
| `api/contact.rs` | Vercel native Rust serverless contact handler (`vercel_runtime 2.4.1`) with rate limiting and honest `503` mailto fallback. |
| `static-bridge/` | Minimal browser interop: `world-loader.js` (persistent WebGL2 canvas mounting) and `sourcecore-python.worker.js` (SHA-256-gated Pyodide `v0.28.3` worker). |

See [`docs/RUST_MIGRATION_ARCHITECTURE.md`](docs/RUST_MIGRATION_ARCHITECTURE.md), [`docs/RUST_FEATURE_PARITY_MATRIX.md`](docs/RUST_FEATURE_PARITY_MATRIX.md), [`docs/RUST_MIGRATION_COVERAGE.md`](docs/RUST_MIGRATION_COVERAGE.md), [`docs/RUST_MIGRATION_BENCHMARKS.md`](docs/RUST_MIGRATION_BENCHMARKS.md), and [`docs/RUST_MIGRATION_DEPLOYMENT.md`](docs/RUST_MIGRATION_DEPLOYMENT.md).

---

## Interactive facilities and labs

- 3D campus (`/world`) and avatar (`/avatar`): seven interactive facilities, oval circuit, driveable F1 car (`1/60 s` bicycle kinematics), cockpit view, and ghost lap. Includes NPC workforce, drone tour, procedural Web Audio synth, and 2D SVG fallback on WebGL2 loss.
- Motorsport labs (`/garage`, `/telemetry`, `/strategy`): aerodynamic setup simulator, FastF1 telemetry overlay, and Monte Carlo tire and pit-window optimizer.
- Systems labs (`/chaos`, `/cli`, `/forge`, `/silicon`): bounded-memory fault injection, Quake-style CLI (`~` anywhere), DAG architecture validator with Kahn cycle detection, and Boolean logic-to-firmware workbench.
- Evidence and hiring (`/recruiter`, `/dossier`, `/observatory`, `/handoff`, `/roleforge`, `/proofcast`): role-targeted PDFs, printable 2-page dossier, and static GitHub snapshot observatory. Also hosts the honest ownership ledger (`0` published claims, `5` withheld) and proof-backed defense arenas.
- SourceCore vault (`/sourcecore`): runs pinned original Python modules (`racemind-undercut/undercut.py`, `livef1-dedup/dedup.py`) inside a SHA-256-verified Pyodide Web Worker (`13/13` fixtures conform within `1e-9`).

---

## Verified metrics (`docs/rust-bundle-sizes.json`, HW GL)

- Initial `/` download: `3.93 MB` raw, `1.49 MB` gzip, `1.08 MB` brotli (`0` requests for `frontier_world_bg.wasm`).
- Lazy `/world` and `/avatar` island: `16.15 MB` raw, `5.94 MB` gzip, `3.92 MB` brotli after `wasm-opt -Oz --all-features`.
- Entire `dist/` JS share: `0.96%` raw (`196,140 B` / `20,405,267 B`), `0.55%` brotli (`28,216 B` / `5,151,479 B`).
- 3D `/world` HW GL (Intel UHD Graphics, D3D11): `LOW 17.30 ms` (`57 FPS`), `MED 19.26 ms` (`57 FPS`), `HIGH 20.16 ms` (`53 FPS`), and `0` long frames (`>50 ms`). JS heap sits at `6.71–7.16 MiB` (`~85%` lower than baseline JS heap).
- 2D `/` desktop CLS: `0.245 -> 0.000`, and HTML transfer drops `26,987 B -> 3,851 B`. Tradeoff: cold-cache WASM compile raises localhost SW-GL LCP (`504 ms -> 848 ms`) and long tasks (`66 ms -> 354 ms`).
- Verification: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (`114/114` post-retirement), `100x verify status` (`6/6 holds`).

---

## Honest interop boundaries

- `static-bridge/world-loader.js` (`79` lines): JS glue required for dynamic ES module loading of `dist/world-engine/frontier_world.js` and parking the persistent WebGL2 canvas across SPA navigation.
- `static-bridge/sourcecore-python.worker.js` (`211` lines): Classic Web Worker loading Pyodide `v0.28.3` from jsDelivr so `/sourcecore` runs audited Python bytecode directly instead of re-implementing it.
- The build generates `wasm-bindgen` glue in `dist/` automatically.
- `scripts/` retains Node.js build (`build-release.mjs`, `build-tailwind.mjs`), static preview (`serve-dist.mjs`), and Puppeteer QA runners.

---

## Quick Start

Requires Rust `stable` (`wasm32-unknown-unknown`, `rustfmt`, `clippy`), `trunk`, `wasm-bindgen-cli` (`0.2.130`), `wasm-opt` (`binaryen`), Node `24.x`, and `@tailwindcss/cli`.

```powershell
# Dev server
trunk serve

# Full release build (frontier-world WASM + Trunk + wasm-bindgen + wasm-opt + frontier-tools)
node scripts/build-release.mjs

# Local production-parity preview
node scripts/serve-dist.mjs 3010

# Checks
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node scripts/verify-production.mjs http://127.0.0.1:3010
```

See [`docs/RUST_MIGRATION_DEPLOYMENT.md`](docs/RUST_MIGRATION_DEPLOYMENT.md) for Vercel Preview deploy, CI lockfile, and rollback procedures.

---

## License

Released under the [MIT License](LICENSE) by Asish Oliver M.
