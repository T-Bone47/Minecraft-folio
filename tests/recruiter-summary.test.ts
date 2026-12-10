import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { recruiterSummary } from "../data/recruiterSummary";
import { renderRecruiterSummaryPdf } from "../scripts/generate-role-resumes";
import { rolePriority, siteAssets, siteIdentity } from "../data/site";
import { projects } from "../data/projects";

test("recruiter summary derives roles, skills, top projects and contact from canonical data", () => {
  assert.equal(recruiterSummary.name, siteIdentity.name);
  assert.equal(recruiterSummary.contact.email, siteIdentity.social.email);
  assert.equal(recruiterSummary.summaryPdfHref, siteAssets.summaryPdf);
  assert.deepEqual(
    recruiterSummary.roles.map((r) => r.id),
    rolePriority.map((r) => r.id)
  );
  assert.ok(recruiterSummary.skills.length >= 4);
  assert.deepEqual(
    recruiterSummary.topProjects.map((p) => p.slug),
    projects.slice(0, 3).map((p) => p.slug)
  );
  assert.ok(recruiterSummary.hiringSnapshot.length >= 3);
});

test("generated 1-page recruiter summary PDF exists and has exactly one page", () => {
  const filePath = path.resolve(process.cwd(), "public", recruiterSummary.summaryPdfFileName);
  assert.ok(fs.existsSync(filePath), `public/${recruiterSummary.summaryPdfFileName} must exist`);
  const diskBytes = fs.readFileSync(filePath);
  const renderedBytes = renderRecruiterSummaryPdf();
  assert.equal(Buffer.compare(diskBytes, renderedBytes), 0, "committed PDF must match generator output");

  const body = diskBytes.toString("latin1");
  assert.equal(diskBytes.subarray(0, 5).toString("utf-8"), "%PDF-");
  const pageMatches = body.match(/\/Type \/Page\b/g) ?? [];
  assert.equal(pageMatches.length, 1, "summary PDF must stay strictly 1 page");
  assert.ok(body.includes(siteIdentity.name));
  assert.ok(body.includes(siteIdentity.social.email));
  assert.ok(body.includes("IGNICT"));
  assert.ok(!body.includes("???"), "summary PDF must not contain fallback '?' characters");
});

test("summary page renders from recruiterSummary and links from /recruiter", () => {
  const summaryPage = fs.readFileSync(path.resolve(process.cwd(), "app/summary/page.tsx"), "utf-8");
  assert.ok(summaryPage.includes("recruiterSummary"), "/summary must read shared recruiterSummary");
  assert.ok(summaryPage.includes("PrintSummaryButton"), "/summary must provide print trigger");
  assert.ok(summaryPage.includes("summaryPdfHref"), "/summary must link the downloadable PDF");

  const recruiterPage = fs.readFileSync(path.resolve(process.cwd(), "app/recruiter/page.tsx"), "utf-8");
  assert.ok(recruiterPage.includes('href="/summary"'), "/recruiter must link to /summary");
});

test("contact h1 scales down below 400px to avoid card overflow", () => {
  const contactPage = fs.readFileSync(path.resolve(process.cwd(), "app/contact/page.tsx"), "utf-8");
  assert.match(contactPage, /text-lg\s+min-\[400px\]:text-2xl/);
});
