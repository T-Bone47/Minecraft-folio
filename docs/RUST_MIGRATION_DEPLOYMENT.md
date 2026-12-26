# Rust-Native Engineering Portfolio — Deployment & Rollback Runbook

This runbook covers building, verifying, preview-deploying, promoting, and rolling back the Rust-native portfolio on branch `100x/rust-native-portfolio`.

**Guardrail:** Do not merge into `main` (`0ac043a`) or alias production until the isolated Vercel Preview deployment passes live smoke verification and final review.

---

## 1. Required toolchain

| Tool | Required Version / Target | Purpose |
| --- | --- | --- |
| Rust (`rustup`) | `stable`, Edition `2024`, components `rustfmt`, `clippy`, target `wasm32-unknown-unknown` | Compile workspace crates, API binary, and WASM targets (`rust-toolchain.toml`). |
| `trunk` | Latest compatible release | Build `crates/frontier-web` CSR bundle and execute `scripts/build-tailwind.mjs`. |
| `wasm-bindgen-cli` | Must match `Cargo.lock` (`0.2.130`) | Emit `dist/world-engine/frontier_world.js` and WASM glue. |
| `wasm-opt` (`binaryen`) | Trunk cached `version_131` or system `PATH` | Optimize `frontier_world_bg.wasm` with `-Oz --all-features`. |
| Node.js | `24.x` (`package.json`) | Build scripts (`build-release.mjs`, `build-tailwind.mjs`), local server, Puppeteer QA. |
| `@tailwindcss/cli` | Global or local `node_modules/` | Invoked by `scripts/build-tailwind.mjs` during Trunk `pre_build`. |
| Chrome / Chromium | Local install (`QA_BROWSER_PATH` if custom) | Used by `puppeteer-core` QA scripts. |

---

## 2. Canonical release build

Run from the workspace root (Windows PowerShell example):

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;C:\Users\dream\.100x\bin;$env:PATH"
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
node scripts/build-release.mjs
```

`scripts/build-release.mjs` runs five sequential steps:
1. `cargo build -p frontier-world --target wasm32-unknown-unknown --release --lib`
2. `trunk build --release` (runs `scripts/build-tailwind.mjs` pre-build hook and emits `dist/`)
3. `wasm-bindgen --target web --no-typescript --out-dir dist/world-engine target/wasm32-unknown-unknown/release/frontier_world.wasm`
4. `wasm-opt -Oz --all-features dist/world-engine/frontier_world_bg.wasm -o dist/world-engine/frontier_world_bg.wasm`
5. `cargo run --release -p frontier-tools -- build-all --out-dir dist` (defaults: `SITE_ORIGIN=https://asish-engineering-world.vercel.app`, `NODE_ENV=production`, `VERCEL_ENV=production`)

The script preserves caller overrides for `SITE_ORIGIN`, `NODE_ENV`, `VERCEL_ENV`, and `WASM_OPT_PATH`.

---

## 3. Pre-deploy local verification

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
100x verify status
```

Serve `dist/` with Vercel rewrite/redirect/header parity:

```powershell
node scripts/serve-dist.mjs 3010
```

In another shell:

```powershell
node scripts/verify-production.mjs http://127.0.0.1:3010
$env:QA_URL = 'http://127.0.0.1:3010'
$env:QA_SOFTWARE_GL = '1'
node scripts/e2e-all-routes-audit.mjs
node scripts/qa-task9-world-hud.mjs
node scripts/qa-release-audio.mjs
node scripts/qa-voxel-design.mjs
```

For hardware WebGL2 gameplay and context-loss checks, unset `QA_SOFTWARE_GL` (or set `QA_SOFTWARE_GL=0`):

```powershell
$env:QA_SOFTWARE_GL = '0'
node scripts/qa-controls-release.mjs
node scripts/qa-cockpit.mjs
node scripts/qa-chrome-performance.mjs
```

---

## 4. Vercel configuration and CI lockfile

- `vercel.json` sets `"framework": null`, `"outputDirectory": "dist"`, and a `"buildCommand"` guard that fails immediately if `dist/index.html` is absent.
- `.vercelignore` excludes `.git/`, `.next/`, `node_modules/`, `target/`, `crates/*/target/`, `.100x/`, `.superpowers/`, `.vercel/`, local logs, and unused media while keeping `dist/`, `Cargo.toml`, `Cargo.lock`, `crates/`, and `api/` uploadable.
- `package-lock.json` matches the pruned `package.json` (`npm install --package-lock-only --prefer-offline`, checked with `npm ci --dry-run`), so GitHub Actions `npm ci` runs cleanly in `.github/workflows/release-validation.yml` and `.github/workflows/qa-suite.yml`.

---

## 5. Isolated Vercel preview deployment (post-review)

Run only after final branch review approves shipping. Always invoke it from a local checkout containing the prebuilt `dist/` directory. `vercel.json` fails immediately if `dist/index.html` is absent, so a bare Git-triggered cloud build without prebuilt `dist/` cannot deploy.

```bash
# Upload prebuilt dist/ plus api/contact.rs without touching the production alias
vercel deploy
```

Verify the returned preview URL directly:

```bash
node scripts/verify-production.mjs https://<preview-deployment-url>.vercel.app
```

Check `/`, `/recruiter?role=ai-ml`, `/dossier?track=architect`, `/world`, `/avatar`, `/sourcecore`, `/contact`, PDFs, cursors, and HTTP headers (`X-Content-Type-Options`, `X-Frame-Options`, `Content-Type: application/pdf`).

Optional contact relay environment variables (set in Vercel project settings):
- `RESEND_API_KEY`
- `CONTACT_FROM_EMAIL`
- `CONTACT_TO_EMAIL`

Without those variables, `/api/contact` returns HTTP `503` with structured `mailto:`, email, and LinkedIn fallbacks.

---

## 6. Production promotion and rollback

- **Promote:** Once preview verification passes, run `vercel promote <preview-deployment-url>` (or merge `100x/rust-native-portfolio` into `main` only after explicit approval) and re-run `node scripts/verify-production.mjs https://asish-engineering-world.vercel.app`.
- **Rollback to Next.js baseline (`0ac043a`):**
  1. Instant Vercel rollback: promote the prior production deployment built from `0ac043a` via the Vercel dashboard or `vercel rollback`.
  2. Git rollback: `main` remains untouched at `0ac043a` (`git checkout main`), preserving the complete Next.js 15 / React 19 / Three.js implementation.
