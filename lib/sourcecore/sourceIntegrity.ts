import { PACKAGED_SOURCES } from "./generated/sources";
import type { SourceCapsuleManifest } from "./types";

/**
 * SHA-256 over UTF-8 text using Web Crypto. Available in browsers, workers and
 * modern Node, so the same check runs in unit tests, build scripts and the UI.
 */
export async function sha256Hex(text: string): Promise<string> {
  const bytes = new TextEncoder().encode(text);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest))
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
}

export interface IntegrityCheck {
  path: string;
  expected: string;
  actual: string | null;
  passed: boolean;
  note: string;
}

export interface IntegrityResult {
  capsuleId: string;
  passed: boolean;
  checks: IntegrityCheck[];
  statement: string;
}

/**
 * Verifies the packaged bytes against the pinned manifest digest.
 *
 * Scope note: this proves the artifact in the bundle matches the digest the
 * manifest declares. It does NOT independently prove the code's origin, because
 * the manifest and the artifact ship together. Origin evidence is the pinned
 * public commit plus the permalinks surfaced in the UI.
 */
export async function verifyCapsuleIntegrity(
  capsule: SourceCapsuleManifest,
): Promise<IntegrityResult> {
  const checks: IntegrityCheck[] = [];

  for (const path of capsule.sourcePaths) {
    const packaged = PACKAGED_SOURCES.find(
      (entry) => entry.capsuleId === capsule.id && entry.repoPath === path,
    );
    const expected = capsule.sourceDigests[path] ?? "";
    const actual = packaged ? await sha256Hex(packaged.source) : null;
    checks.push({
      path,
      expected,
      actual,
      passed: Boolean(packaged) && actual === expected,
      note: packaged
        ? "Packaged bytes match the pinned digest."
        : "No packaged source is bundled for this path.",
    });
  }

  const passed = checks.length > 0 && checks.every((check) => check.passed);
  return {
    capsuleId: capsule.id,
    passed,
    checks,
    statement: passed
      ? "Packaged source matches the audited digest in the capsule manifest. Origin is evidenced separately by the pinned public commit."
      : "Packaged source does not match the capsule manifest. Execution must not be presented as verified source.",
  };
}
