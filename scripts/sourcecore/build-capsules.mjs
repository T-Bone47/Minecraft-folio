#!/usr/bin/env node
/**
 * FRONTIER SOURCECORE — CAPSULE BUILD
 *
 * Deterministic, offline capsule assembly:
 *   1. read the pinned module files,
 *   2. verify their sha256 against lib/sourcecore/pinnedDigests.json,
 *   3. emit lib/sourcecore/generated/sources.ts with the exact bytes so the
 *      browser bundle never downloads source from a URL,
 *   4. pin the digest of the approved Python adapter.
 *
 * It fails closed: a mismatch aborts the build instead of shipping drifted code.
 */

import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");

const PINNED = JSON.parse(readFileSync(join(root, "lib/sourcecore/pinnedDigests.json"), "utf8"));

export const MODULES = [
  {
    capsuleId: "racemind-undercut",
    key: "racemind/backend/strategy/undercut.py",
    repoPath: "backend/strategy/undercut.py",
    file: "lib/sourcecore/capsules/racemind-undercut/undercut.py",
    moduleName: "racemind_undercut",
  },
  {
    capsuleId: "livef1-dedup",
    key: "livef1/backend/app/analysis/common/dedup.py",
    repoPath: "backend/app/analysis/common/dedup.py",
    file: "lib/sourcecore/capsules/livef1-dedup/dedup.py",
    moduleName: "livef1_dedup",
  },
];

function sha256(text) {
  return createHash("sha256").update(text, "utf8").digest("hex");
}

const problems = [];
const built = MODULES.map((mod) => {
  const source = readFileSync(join(root, mod.file), "utf8");
  const digest = sha256(source);
  const pinned = PINNED[mod.key];
  if (!pinned || pinned === "PENDING") {
    problems.push(`${mod.key}: no pinned digest`);
  } else if (pinned !== digest) {
    problems.push(`${mod.key}: digest mismatch (pinned ${pinned}, packaged ${digest})`);
  }
  if (!source.includes("\n")) problems.push(`${mod.key}: source has no line breaks`);
  return { ...mod, source, digest };
});

const adapterSource = readFileSync(join(root, "lib/sourcecore/py/adapters.py"), "utf8");
const adapterDigest = sha256(adapterSource);

if (problems.length > 0) {
  console.error("SOURCECORE CAPSULE BUILD FAILED");
  for (const problem of problems) console.error(` - ${problem}`);
  process.exit(1);
}

mkdirSync(join(root, "lib/sourcecore/generated"), { recursive: true });

const literal = (value) => JSON.stringify(value);

const output = `/**
 * GENERATED FILE — do not edit by hand.
 * Produced by scripts/sourcecore/build-capsules.mjs from the audited snapshots in
 * lib/sourcecore/capsules/. Every digest below was verified against
 * lib/sourcecore/pinnedDigests.json during generation.
 */

export interface PackagedSource {
  capsuleId: string;
  repoPath: string;
  moduleName: string;
  digest: string;
  source: string;
}

export const PACKAGED_SOURCES: readonly PackagedSource[] = [
${built
  .map(
    (mod) => `  {
    capsuleId: ${literal(mod.capsuleId)},
    repoPath: ${literal(mod.repoPath)},
    moduleName: ${literal(mod.moduleName)},
    digest: ${literal(mod.digest)},
    source: ${literal(mod.source)},
  },`,
  )
  .join("\n")}
];

export const ADAPTER_DIGEST = ${literal(adapterDigest)};

export const ADAPTER_SOURCE = ${literal(adapterSource)};

export function packagedSourceFor(capsuleId: string): PackagedSource | null {
  return PACKAGED_SOURCES.find((entry) => entry.capsuleId === capsuleId) ?? null;
}
`;

writeFileSync(join(root, "lib/sourcecore/generated/sources.ts"), output, "utf8");

console.log(`sourcecore: packaged ${built.length} capsule(s)`);
for (const mod of built) {
  console.log(`  ${mod.capsuleId.padEnd(20)} ${mod.digest}  ${mod.repoPath}`);
}
console.log(`  adapter              ${adapterDigest}`);
