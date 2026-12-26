#!/usr/bin/env node
/**
 * Canonical Rust-native release build pipeline for ASISH Engineering World.
 *
 * Steps:
 *   1. Build lazy 3D Bevy/Rapier WASM library (`frontier-world`).
 *   2. Build Leptos CSR web shell (`trunk build --release`, runs Tailwind pre-build hook).
 *   3. Generate JS bindings for `frontier-world` into `dist/world-engine/`.
 *   4. Optimize `dist/world-engine/frontier_world_bg.wasm` with `wasm-opt -Oz --all-features`.
 *   5. Run `frontier-tools build-all --out-dir dist` for static prerender, SEO files, resumes, and cursors.
 */

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import process from "node:process";

const DEFAULT_SITE_ORIGIN = "https://asish-engineering-world.vercel.app";
const WINDOWS_TRUNK_WASM_OPT =
  "C:\\Users\\dream\\AppData\\Local\\trunkrs\\trunk\\cache\\wasm-opt-version_131\\bin\\wasm-opt.exe";

function run(command, args, label, env = process.env) {
  console.log(`\n[build-release] ${label}`);
  execFileSync(command, args, { stdio: "inherit", env });
}

function findOnPath(binaryName) {
  const pathEnv = process.env.PATH ?? "";
  const sep = path.delimiter;
  const exts =
    process.platform === "win32"
      ? (process.env.PATHEXT ?? ".EXE;.CMD;.BAT").split(";")
      : [""];

  for (const dir of pathEnv.split(sep)) {
    if (!dir) continue;
    for (const ext of exts) {
      const candidate = path.join(dir, binaryName.endsWith(ext) ? binaryName : `${binaryName}${ext}`);
      if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) {
        return candidate;
      }
    }
  }
  return null;
}

function resolveWasmOpt() {
  const explicit = process.env.WASM_OPT_PATH;
  if (explicit) {
    if (!fs.existsSync(explicit)) {
      throw new Error(`WASM_OPT_PATH does not exist: ${explicit}`);
    }
    return explicit;
  }

  const onPath = findOnPath(process.platform === "win32" ? "wasm-opt.exe" : "wasm-opt");
  if (onPath) return onPath;

  if (process.platform === "win32") {
    if (fs.existsSync(WINDOWS_TRUNK_WASM_OPT)) return WINDOWS_TRUNK_WASM_OPT;
    const localAppData = process.env.LOCALAPPDATA ?? path.join(os.homedir(), "AppData", "Local");
    const trunkCache = path.join(localAppData, "trunkrs", "trunk", "cache");
    if (fs.existsSync(trunkCache)) {
      const entries = fs
        .readdirSync(trunkCache, { withFileTypes: true })
        .filter((d) => d.isDirectory() && d.name.startsWith("wasm-opt-"))
        .map((d) => d.name)
        .sort()
        .reverse();
      for (const entry of entries) {
        const candidate = path.join(trunkCache, entry, "bin", "wasm-opt.exe");
        if (fs.existsSync(candidate)) return candidate;
      }
    }
  } else {
    const xdgCache = process.env.XDG_CACHE_HOME ?? path.join(os.homedir(), ".cache");
    for (const cacheDir of [
      path.join(xdgCache, "trunk"),
      path.join(xdgCache, "trunkrs", "trunk", "cache"),
    ]) {
      if (!fs.existsSync(cacheDir)) continue;
      const entries = fs
        .readdirSync(cacheDir, { withFileTypes: true })
        .filter((d) => d.isDirectory() && d.name.startsWith("wasm-opt-"))
        .map((d) => d.name)
        .sort()
        .reverse();
      for (const entry of entries) {
        const candidate = path.join(cacheDir, entry, "bin", "wasm-opt");
        if (fs.existsSync(candidate)) return candidate;
      }
    }
  }

  throw new Error(
    "Unable to locate wasm-opt on PATH or in Trunk cache. Install binaryen or set WASM_OPT_PATH."
  );
}

const buildEnv = {
  ...process.env,
  CARGO_PROFILE_DEV_DEBUG: process.env.CARGO_PROFILE_DEV_DEBUG ?? "0",
  CARGO_INCREMENTAL: process.env.CARGO_INCREMENTAL ?? "0",
};

const toolsEnv = {
  ...buildEnv,
  SITE_ORIGIN: process.env.SITE_ORIGIN || DEFAULT_SITE_ORIGIN,
  NODE_ENV: process.env.NODE_ENV || "production",
  VERCEL_ENV: process.env.VERCEL_ENV || "production",
};

// 1. Build lazy 3D Bevy + Rapier3D WASM module
run(
  "cargo",
  ["build", "-p", "frontier-world", "--target", "wasm32-unknown-unknown", "--release", "--lib"],
  "1/5 Building frontier-world (wasm32-unknown-unknown, --release)",
  buildEnv
);

// 2. Build Leptos CSR web shell via Trunk (runs scripts/build-tailwind.mjs pre_build hook)
run("trunk", ["build", "--release"], "2/5 Building frontier-web via Trunk (--release)", buildEnv);

// 3. Emit wasm-bindgen web glue into dist/world-engine/
const worldEngineDir = path.resolve("dist", "world-engine");
fs.mkdirSync(worldEngineDir, { recursive: true });
run(
  "wasm-bindgen",
  [
    "--target",
    "web",
    "--no-typescript",
    "--out-dir",
    "dist/world-engine",
    "target/wasm32-unknown-unknown/release/frontier_world.wasm",
  ],
  "3/5 Generating wasm-bindgen glue for frontier-world",
  buildEnv
);

// 4. Optimize Bevy/Rapier WASM binary in place with wasm-opt -Oz --all-features
const wasmOptBin = resolveWasmOpt();
const worldWasmPath = path.join("dist", "world-engine", "frontier_world_bg.wasm");
run(
  wasmOptBin,
  ["-Oz", "--all-features", worldWasmPath, "-o", worldWasmPath],
  `4/5 Optimizing ${worldWasmPath} (${wasmOptBin})`,
  buildEnv
);

// 5. Generate prerendered HTML routes, sitemap, robots, resume PDFs/text, cursors, and OG PNG
run(
  "cargo",
  ["run", "--release", "-p", "frontier-tools", "--", "build-all", "--out-dir", "dist"],
  `5/5 Running frontier-tools build-all (SITE_ORIGIN=${toolsEnv.SITE_ORIGIN})`,
  toolsEnv
);

// Sanity-check key release artifacts
for (const required of [
  "dist/index.html",
  "dist/world-engine/frontier_world.js",
  "dist/world-engine/frontier_world_bg.wasm",
  "dist/sitemap.xml",
  "dist/robots.txt",
]) {
  if (!fs.existsSync(required)) {
    throw new Error(`Expected release artifact missing: ${required}`);
  }
}

const worldSize = fs.statSync(worldWasmPath).size;
console.log(`\n[build-release] Complete. dist/world-engine/frontier_world_bg.wasm = ${worldSize} bytes`);
