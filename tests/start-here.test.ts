import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { startHerePath } from "../data/startHere";

/** The pages the start-here links may point at (path without query or hash). */
const KNOWN_PAGES = new Set([
  "/recruiter",
  "/dossier",
  "/work",
  "/work/racemind-ai",
  "/work/live-f1-intelligence",
  "/roleforge",
  "/proofcast",
  "/experience",
]);

/** True when the href's path is one of the known pages. */
function knownPage(href: string): boolean {
  const pathname = href.split("#")[0].split("?")[0];
  return KNOWN_PAGES.has(pathname);
}

test("the start-here path is ordered from 30 seconds to 10 minutes", () => {
  assert.equal(startHerePath.length, 3);
  assert.deepEqual(
    startHerePath.map((step) => step.budget),
    ["30 SECONDS", "2 MINUTES", "10 MINUTES"]
  );
  for (const step of startHerePath) {
    assert.ok(step.body.length > 40, `${step.budget} needs a body that says what to open`);
    assert.ok(step.links.length > 0, `${step.budget} needs at least one link`);
  }
});

test("every start-here link points at a known page", () => {
  for (const step of startHerePath) {
    for (const link of step.links) {
      assert.ok(knownPage(link.href), `${step.budget} links to ${link.href}, which is not a known page`);
    }
  }
});

test("the recruiter page renders the start-here path near the top", () => {
  const page = fs.readFileSync(path.resolve(process.cwd(), "app/recruiter/page.tsx"), "utf-8");
  assert.ok(page.includes("START HERE"));
  const headerIndex = page.indexOf("<header");
  const sectionIndex = page.indexOf("startHerePath.map(");
  assert.ok(sectionIndex >= 0, "recruiter page must map over startHerePath");
  const priorityIndex = page.indexOf("ROLE PRIORITY");
  assert.ok(headerIndex >= 0 && sectionIndex > headerIndex, "start-here comes after the header");
  assert.ok(priorityIndex > sectionIndex, "start-here comes before the role priority block");
});
