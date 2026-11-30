#!/usr/bin/env node
/**
 * FRONTIER SOURCECORE — CAPSULE VERIFICATION
 *
 * Fails closed when:
 *   • a packaged module no longer matches its pinned digest,
 *   • the committed native reference vectors no longer match a fresh native run.
 *
 * Run with: node scripts/sourcecore/verify-capsules.mjs
 */

import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");

function step(command, args, label) {
  process.stdout.write(`\n[sourcecore] ${label}\n`);
  execFileSync(command, args, { cwd: root, stdio: "inherit" });
}

step(process.execPath, [join(here, "build-capsules.mjs")], "verifying packaged source digests");
step(process.execPath, [join(here, "run-native-reference.mjs"), "--check"], "re-running native reference vectors");

console.log("\n[sourcecore] capsule verification complete");
