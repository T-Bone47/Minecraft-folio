import test from "node:test";
import assert from "node:assert/strict";
import {
  analyseJobDescription,
  mappedSlugs,
  projectLinkFor,
  projectSlugs,
} from "../lib/roleforge/jdEvidenceReport";

const REALISTIC_JD = `Senior Backend Engineer — Real-Time Data Platforms

What you will do
- Build high-throughput telemetry ingestion with Python and FastAPI.
- Own TimescaleDB and PostgreSQL schema design for time-series data.
- Design WebSockets fan-out for live dashboards.

Requirements
- Strong proficiency in Python and SQL is required.
- Experience with Docker containers.
- Must operate the Hyperflux Lathe Controller daily.
`;

test("recognises real requirements from a pasted job description", () => {
  const report = analyseJobDescription(REALISTIC_JD);
  assert.ok(report.recognisedRequirements > 0);
  assert.ok(report.direct.length > 0, "expected at least one directly evidenced requirement");
  const names = report.direct.map((match) => match.requirement.skillName.toLowerCase()).join(" ");
  assert.match(names, /python|sql/);
});

test("every recognised requirement lands in exactly one bucket", () => {
  const report = analyseJobDescription(REALISTIC_JD);
  assert.equal(
    report.direct.length + report.adjacent.length + report.gaps.length,
    report.recognisedRequirements
  );
});

test("reports gaps as gaps instead of inflating coverage", () => {
  const report = analyseJobDescription(REALISTIC_JD);
  for (const gap of report.gaps) {
    assert.ok(gap.skillName.length > 0);
    assert.match(gap.reason, /no verified repository artifact|disclosed gap/i);
  }
});

test("separates required-but-only-adjacent from real coverage", () => {
  const report = analyseJobDescription(REALISTIC_JD);
  for (const match of report.requiredAdjacent) {
    assert.equal(match.requirement.priority, "REQUIRED");
    assert.notEqual(match.strength, "DIRECT");
    assert.ok(report.adjacent.includes(match), "required-adjacent must be a subset of adjacent");
  }
  const directNames = report.direct.map((match) => match.requirement.skillName);
  for (const match of report.requiredAdjacent) {
    assert.ok(!directNames.includes(match.requirement.skillName));
  }
});

test("states its own vocabulary limit and never a fit percentage", () => {
  const report = analyseJobDescription(REALISTIC_JD);
  assert.match(report.limitation, /vocabulary/i);
  assert.ok(report.limitation.includes(String(report.vocabularySize)));
  assert.ok(!/%/.test(report.limitation));
});

test("lists requirement lines it could not map at all", () => {
  const report = analyseJobDescription(REALISTIC_JD);
  assert.ok(
    report.unparsedLines.some((line) => /Hyperflux Lathe Controller/.test(line)),
    "an unknown requirement line must be surfaced as unmapped"
  );
});

test("strips markup from the pasted text", () => {
  const report = analyseJobDescription(
    `<script>alert(1)</script>\n- Kubernetes operators <img src=x onerror=alert(2)>\n- Python required for telemetry services`
  );
  const everything = [
    ...report.unparsedLines,
    ...report.direct.map((match) => match.reason),
    ...report.adjacent.map((match) => match.reason),
  ].join(" ");
  assert.ok(!everything.includes("<script"));
  assert.ok(!everything.includes("<img"));
});

test("short or empty input produces an empty report rather than an error", () => {
  for (const input of ["", "   ", "too short"]) {
    const report = analyseJobDescription(input);
    assert.equal(report.recognisedRequirements, 0);
    assert.deepEqual(report.direct, []);
    assert.deepEqual(report.gaps, []);
    assert.deepEqual(report.unparsedLines, []);
  }
});

test("case-study links only point at project pages that exist", () => {
  const slugs = projectSlugs();
  for (const slug of mappedSlugs()) {
    assert.ok(slugs.includes(slug), `mapped slug "${slug}" has no case study`);
  }
  assert.equal(projectLinkFor("live-f1"), "/projects/live-f1-intelligence");
  assert.equal(projectLinkFor("sentinel"), null);
  assert.equal(projectLinkFor("unknown-project"), null);
});
