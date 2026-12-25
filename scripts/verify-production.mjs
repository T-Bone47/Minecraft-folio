#!/usr/bin/env node
/**
 * Verifies a deployed origin, not a local build.
 *
 * The browser QA suite (scripts/qa-*.mjs) runs against `scripts/serve-dist.mjs`
 * on localhost inside CI, so nothing has ever tested the artifact that is
 * actually serving. This script closes that gap: it fetches the real origin
 * and asserts route status, the count copy derived from crates/frontier-data,
 * and the absence of the stale counts that used to live in nine different files.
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

/** Must match crates/frontier-data and crates/frontier-tools asset_parity tests. */
const FACILITIES = 7;
const SYSTEMS = 9;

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
 * Tolerates any inline markup emitted between a number and its noun.
 */
const CLAIM = /(\d+)\s+(?:(?:canonical|interactive|engineering|public)\s+){0,3}(systems|facilit(?:y|ies))/gi;

/** "TOP 3 CANONICAL ENGINEERING SYSTEMS" is a deliberate subset, not a total. */
const SUBSET_QUALIFIER = /\b(top|first|featured|selected|flagship|any|each)\s*$/i;

const PAGES = [
  { path: "/", expect: [new RegExp(`${FACILITIES} INTERACTIVE FACILITIES`)], counts: true },
  { path: "/about", expect: [/trigger all 7 facilities/], counts: true },
  { path: "/work", expect: [/CANONICAL REPOSITORIES/, new RegExp(`${SYSTEMS} ENGINEERING SYSTEMS`)], counts: true },
  { path: "/recruiter", expect: [new RegExp(`ALL ${SYSTEMS} SYSTEMS`), /Expected 2029/i], counts: true },
  { path: "/recruiter?role=ai-ml", expect: [/ROLE-TARGETED RESUMES/, /SELECTED LINK FOCUS/], counts: false },
  { path: "/recruiter?role=software-engineering", expect: [/ROLE-TARGETED RESUMES/, /SELECTED LINK FOCUS/], counts: false },
  { path: "/profile", expect: [/SEVEN ENGINEERING FACILITIES/], counts: true },
  { path: "/dossier?track=architect", expect: [new RegExp(`${FACILITIES} campus facilities`)], counts: false },
  { path: "/observatory", expect: [/(?:BUILD-TIME|STATIC) SNAPSHOT/], counts: false },
  { path: "/handoff", expect: [], counts: false },
  { path: "/handoff/ownership", expect: [], counts: false },
  { path: "/contact", expect: [/mailto:dreamteamoliver@gmail\.com/, /linkedin\.com\/in\/asish-oliver/], counts: false },
  { path: "/world", expect: [], counts: false },
];

const STALE_CAREER = [/\bIndependent Motorsport\b/i, /\bOpen to full-time roles\b/i];

const ASSETS = [
  { path: "/Asish_Oliver_M_Resume.pdf", kind: "pdf" },
  { path: "/Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf", kind: "pdf" },
  { path: "/Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf", kind: "pdf" },
  { path: "/resume.txt", kind: "text" },
  { path: "/resume/ai-ml.txt", kind: "text" },
  { path: "/resume/software-engineering.txt", kind: "text" },
  { path: "/recruiter/opengraph-image", kind: "png" },
  { path: "/cursors/minecraft-arrow.png", kind: "png" },
  { path: "/cursors/minecraft-hand.png", kind: "png" },
  { path: "/cursors/minecraft-text.png", kind: "png" },
  { path: "/cursors/minecraft-grab.png", kind: "png" },
  { path: "/cursors/minecraft-denied.png", kind: "png" },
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

  for (const pattern of STALE_CAREER) {
    const hit = html.match(pattern);
    if (hit) failures.push(`${page.path}: stale career claim "${hit[0].trim()}" is still served`);
  }

  if (page.path === "/recruiter?role=ai-ml") {
    const aiIdx = html.indexOf('data-role-resume="ai-ml"');
    const sweIdx = html.indexOf('data-role-resume="software-engineering"');
    if (aiIdx === -1 || sweIdx === -1 || aiIdx > sweIdx) {
      failures.push(`${page.path}: expected ai-ml resume card before software-engineering`);
    }
  }

  if (page.path === "/recruiter?role=software-engineering") {
    const aiIdx = html.indexOf('data-role-resume="ai-ml"');
    const sweIdx = html.indexOf('data-role-resume="software-engineering"');
    if (aiIdx === -1 || sweIdx === -1 || sweIdx > aiIdx) {
      failures.push(`${page.path}: expected software-engineering resume card before ai-ml`);
    }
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

const assetsPassed = [];
for (const asset of ASSETS) {
  const url = `${ORIGIN}${asset.path}`;
  let response;
  try {
    response = await fetch(url, { redirect: "follow", headers: { "user-agent": "asish-verify-production" } });
  } catch (error) {
    failures.push(`${asset.path}: request failed (${error.message})`);
    continue;
  }

  if (response.status !== 200) {
    failures.push(`${asset.path}: expected 200, received ${response.status}`);
    continue;
  }

  const ctype = response.headers.get("content-type") ?? "";
  if (asset.kind === "pdf") {
    if (!ctype.includes("application/pdf")) {
      failures.push(`${asset.path}: expected application/pdf, got "${ctype}"`);
      continue;
    }
    const body = Buffer.from(await response.arrayBuffer()).toString("latin1");
    if (!body.startsWith("%PDF-") || !body.includes("Expected 2029") || !body.includes("IGNICT")) {
      failures.push(`${asset.path}: PDF missing expected header or IGNICT / Expected 2029 copy`);
      continue;
    }
    if (body.includes("Independent Motorsport")) {
      failures.push(`${asset.path}: PDF contains stale Independent Motorsport claim`);
      continue;
    }
  } else if (asset.kind === "text") {
    if (!ctype.includes("text/plain")) {
      failures.push(`${asset.path}: expected text/plain, got "${ctype}"`);
      continue;
    }
    const text = await response.text();
    if (!text.includes("Expected 2029") || !text.includes("IGNICT") || text.includes("Independent Motorsport")) {
      failures.push(`${asset.path}: text mirror out of sync with verified resume facts`);
      continue;
    }
  } else if (asset.kind === "png") {
    if (!ctype.includes("image/png")) {
      failures.push(`${asset.path}: expected image/png, got "${ctype}"`);
      continue;
    }
    const bytes = Buffer.from(await response.arrayBuffer());
    if (bytes.subarray(0, 8).toString("hex") !== "89504e470d0a1a0a") {
      failures.push(`${asset.path}: invalid PNG signature`);
      continue;
    }
  }

  assetsPassed.push(asset.path);
}

console.log(`origin: ${ORIGIN}`);
console.log(`pages served: ${passed.length}/${PAGES.length}`);
console.log(`assets served: ${assetsPassed.length}/${ASSETS.length}`);

if (failures.length > 0) {
  console.error(`\n${failures.length} production verification failure(s):`);
  for (const failure of failures) console.error(`  - ${failure}`);
  process.exit(1);
}

console.log("production verification passed");
