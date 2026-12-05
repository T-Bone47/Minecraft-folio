#!/usr/bin/env node
/**
 * Verifies a deployed origin, not a local build.
 *
 * The browser QA suite (scripts/qa-*.mjs) runs against `next start` on localhost
 * inside CI, so nothing has ever tested the artifact that is actually serving.
 * This script closes that gap: it fetches the real origin and asserts route
 * status, the count copy derived from lib/siteFacts.ts, and the absence of the
 * stale counts that used to live in nine different files.
 *
 * Usage:
 *   node scripts/verify-production.mjs [origin]
 *   PROD_ORIGIN=https://... node scripts/verify-production.mjs
 */

import process from "node:process";

const ORIGIN = (
  process.argv[2] ||
  process.env.PROD_ORIGIN ||
  process.env.QA_PROD_ORIGIN ||
  "https://asish-engineering-world.vercel.app"
).replace(/\/+$/, "");

/** Must match lib/siteFacts.ts; tests/copy-counts.test.ts enforces the source. */
const FACILITIES = 7;
const SYSTEMS = 7;

const STALE = [
  /\ball 6 campus facilities\b/i,
  /\b6 campus facilities\b/i,
  /\bALL 6 SYSTEMS\b/i,
  /\bSIX ENGINEERING FACILITIES\b/i,
  /\b6 INTERACTIVE FACILITIES\b/i,
  /\bSix Canonical Systems\b/i,
  /\bthe six canonical engineering systems\b/i,
  /\ball six canonical systems\b/i,
  /\bTOTAL SPECIFICATIONS:[^A-Za-z]{0,20}6\b/i,
];

/**
 * Every rendered count claim on the page must equal what the data holds.
 * Tolerates the markup Next.js emits between a number and its noun.
 */
const CLAIM = /(\d+)\s+(?:(?:canonical|interactive|engineering|public)\s+){0,3}(systems|facilit(?:y|ies))/gi;

/** "TOP 3 CANONICAL ENGINEERING SYSTEMS" is a deliberate subset, not a total. */
const SUBSET_QUALIFIER = /\b(top|first|featured|selected|flagship|any|each)\s*$/i;

const PAGES = [
  { path: "/", expect: [new RegExp(`${FACILITIES} INTERACTIVE FACILITIES`)], counts: true },
  { path: "/about", expect: [/trigger all 7 facilities/], counts: true },
  { path: "/work", expect: [/CANONICAL REPOSITORIES/, /seven canonical engineering systems/], counts: true },
  { path: "/recruiter", expect: [new RegExp(`ALL ${SYSTEMS} SYSTEMS`)], counts: true },
  { path: "/profile", expect: [/SEVEN ENGINEERING FACILITIES/], counts: true },
  { path: "/dossier?track=architect", expect: [new RegExp(`${FACILITIES} campus facilities`)], counts: false },
  { path: "/observatory", expect: [/BUILD-TIME SNAPSHOT/], counts: false },
  { path: "/handoff", expect: [], counts: false },
  { path: "/handoff/ownership", expect: [], counts: false },
  { path: "/contact", expect: [], counts: false },
  { path: "/world", expect: [], counts: false },
];

function normalize(html) {
  return html
    .replace(/<!-- -->/g, "")
    .replace(/\\u0026/g, "&")
    .replace(/\\"/g, '"')
    .replace(/\\\\/g, "\\");
}

const failures = [];
const passed = [];

for (const page of PAGES) {
  const url = `${ORIGIN}${page.path}`;
  let response;
  try {
    response = await fetch(url, { redirect: "follow", headers: { "user-agent": "asish-verify-production" } });
  } catch (error) {
    failures.push(`${page.path}: request failed (${error.message})`);
    continue;
  }

  if (response.status !== 200) {
    failures.push(`${page.path}: expected 200, received ${response.status}`);
    continue;
  }

  const html = normalize(await response.text());

  for (const pattern of page.expect) {
    if (!pattern.test(html)) failures.push(`${page.path}: missing expected copy ${pattern}`);
  }

  for (const pattern of STALE) {
    const hit = html.match(pattern);
    if (hit) failures.push(`${page.path}: stale count "${hit[0].trim()}" is still served`);
  }

  if (page.counts) {
    for (const match of html.matchAll(CLAIM)) {
      const before = html.slice(Math.max(0, (match.index ?? 0) - 40), match.index ?? 0);
      if (SUBSET_QUALIFIER.test(before)) continue;
      const value = Number(match[1]);
      const noun = match[2].toLowerCase();
      const expected = noun.startsWith("facilit") ? FACILITIES : SYSTEMS;
      if (value !== expected) {
        failures.push(`${page.path}: count claim "${match[0].trim()}" should be ${expected}`);
      }
    }
  }

  passed.push(page.path);
}

console.log(`origin: ${ORIGIN}`);
console.log(`pages served: ${passed.length}/${PAGES.length}`);

if (failures.length > 0) {
  console.error(`\n${failures.length} production verification failure(s):`);
  for (const failure of failures) console.error(`  - ${failure}`);
  process.exit(1);
}

console.log("production verification passed");
