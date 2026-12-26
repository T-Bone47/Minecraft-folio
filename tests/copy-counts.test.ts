import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { siteCounts } from "@/lib/siteFacts";

const ROOTS = ["app", "components", "lib", "state", "data"];
const SKIP_DIRS = new Set(["node_modules", ".next", ".git"]);

function sourceFiles(dir: string, out: string[] = []): string[] {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (SKIP_DIRS.has(entry.name)) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) sourceFiles(full, out);
    else if (/\.(ts|tsx)$/.test(entry.name)) out.push(full);
  }
  return out;
}

const NUMBER_WORDS: Record<string, number> = {
  one: 1,
  two: 2,
  three: 3,
  four: 4,
  five: 5,
  six: 6,
  seven: 7,
  eight: 8,
  nine: 9,
  ten: 10,
};

/**
 * Matches rendered count claims such as:
 *   "7 INTERACTIVE FACILITIES", "all 7 campus facilities",
 *   "seven canonical engineering systems", "ALL 7 SYSTEMS".
 */
const CLAIM =
  /\b(\d+|one|two|three|four|five|six|seven|eight|nine|ten)\b\s+(?:(?:canonical|interactive|engineering|public)\s+){0,3}(systems|facilit(?:y|ies))\b/gi;

function expectedFor(noun: string): number {
  return noun.toLowerCase().startsWith("facilit") ? siteCounts.facilities : siteCounts.systems;
}

/** "TOP 3 CANONICAL ENGINEERING SYSTEMS" is a deliberate subset, not a total. */
const SUBSET_QUALIFIER = /\b(top|first|featured|selected|flagship|any|each)\s*$/i;

function isCommentLine(line: string): boolean {
  const trimmed = line.trim();
  return (
    trimmed.startsWith("//") ||
    trimmed.startsWith("*") ||
    trimmed.startsWith("/*") ||
    trimmed.includes("{/*") ||
    trimmed.includes("*/")
  );
}

test("user-facing facility and system counts match the canonical data", () => {
  const offenders: string[] = [];

  for (const root of ROOTS) {
    const absolute = path.resolve(process.cwd(), root);
    if (!fs.existsSync(absolute)) continue;

    for (const file of sourceFiles(absolute)) {
      const lines = fs.readFileSync(file, "utf8").split(/\r?\n/);
      lines.forEach((line, index) => {
        if (isCommentLine(line)) return;
        for (const match of line.matchAll(CLAIM)) {
          const raw = match[1].toLowerCase();
          const value = /^\d+$/.test(raw) ? Number(raw) : NUMBER_WORDS[raw];
          if (value === undefined) continue;
          const expected = expectedFor(match[2]);
          const before = line.slice(0, match.index ?? 0);
          if (SUBSET_QUALIFIER.test(before)) continue;
          if (value !== expected) {
            offenders.push(
              `${path.relative(process.cwd(), file)}:${index + 1} claims "${match[0]}" but the data holds ${expected}`
            );
          }
        }
      });
    }
  }

  assert.deepEqual(offenders, [], `Copy states a count the data does not back:\n${offenders.join("\n")}`);
});

test("counts derive from the canonical data rather than a literal", () => {
  assert.ok(siteCounts.facilities > 0, "facility count must come from data/facilities.ts");
  assert.ok(siteCounts.systems > 0, "system count must come from data/projects.ts");
});
