import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { orderRoleResumes, resolveRoleResumeId, roleResumes } from "../data/roleResumes";
import { buildRoleResumeText } from "../lib/roleResumeText";
import { buildResumeText } from "../lib/resumeText";
import { CLI_COMMANDS } from "../lib/cli/commandRegistry";
import {
  affiliationLine,
  contactLines,
  resumeBriefLines,
  technologyFrequency,
  whoamiLines,
} from "../lib/resumeBrief";
import { siteIdentity } from "../data/site";
import { education, experience } from "../data/experience";
import { hiringFacts } from "../data/hiring";
import { profileData } from "../data/profile";
import { projects } from "../data/projects";
import { siteAssets, siteUrls } from "../data/site";

const brief = resumeBriefLines().join("\n");
const whoami = whoamiLines().join("\n");
const knownTechnologies = new Set(projects.flatMap((project) => project.technologies ?? []));

test("resume brief states the degree the site actually states", () => {
  assert.ok(brief.includes(education.program));
  assert.ok(brief.includes(education.institution));
  assert.match(affiliationLine(), /Integrated M\.Tech/);
  assert.ok(!brief.includes("B.Tech"), "brief must not invent a B.Tech");
  assert.ok(!whoami.includes("B.Tech"), "whoami must not invent a B.Tech");
});

test("resume brief makes no claim about the PDF's page count", () => {
  assert.ok(!/page/i.test(brief));
  assert.ok(!/2-page/i.test(whoami));
});

test("resume brief only lists technologies the case studies list", () => {
  const stackLine = riskStackLine();
  for (const technology of stackLine) {
    assert.ok(
      knownTechnologies.has(technology),
      `"${technology}" is not a technology on any documented system`
    );
  }
  assert.ok(stackLine.length > 0);
});

test("stack ranking counts the systems that use each technology", () => {
  const ranked = technologyFrequency();
  assert.ok(ranked.length > 0);
  for (let index = 1; index < ranked.length; index += 1) {
    assert.ok(ranked[index - 1].systems >= ranked[index].systems);
  }
});

test("resume brief links the real resume file and text mirror", () => {
  assert.ok(brief.includes(siteUrls.resume));
  assert.ok(brief.includes("/resume.txt"));
});

test("the CLI resume command is the shared brief, not a copy", async () => {
  const output = await CLI_COMMANDS.resume.execute({ args: [], flags: {}, rawInput: "resume" });
  assert.equal(output.status, "success");
  assert.equal(output.output, brief);
});

test("the CLI contact command reads email, GitHub, LinkedIn and location from data", async () => {
  const output = await CLI_COMMANDS.contact.execute({ args: [], flags: {}, rawInput: "contact" });
  assert.equal(output.status, "success");
  assert.equal(output.output, contactLines().join("\n"));
  assert.ok(String(output.output).includes(siteIdentity.social.email));
  assert.ok(String(output.output).includes(siteIdentity.social.github));
  assert.ok(String(output.output).includes(siteIdentity.social.linkedin));
  assert.ok(String(output.output).includes("Trichy, Tamil Nadu, India"));
});

test("the CLI whoami command is the shared identity lines", async () => {
  const output = await CLI_COMMANDS.whoami.execute({ args: [], flags: {}, rawInput: "whoami" });
  assert.equal(output.status, "success");
  assert.equal(output.output, whoami);
});

test("both role-targeted resumes exist as real PDF files in public", () => {
  for (const resume of roleResumes) {
    const filePath = path.resolve(process.cwd(), "public", resume.fileName);
    assert.ok(fs.existsSync(filePath), `public/${resume.fileName} must exist`);
    const buffer = fs.readFileSync(filePath);
    assert.equal(buffer.subarray(0, 5).toString("utf-8"), "%PDF-");
    assert.ok(buffer.length > 3000, `${resume.fileName} must carry a full page of content`);
    const body = buffer.toString("latin1");
    assert.ok(body.includes("/Type /Page "), "PDF must declare at least one page");
    assert.ok(body.includes("ASISH OLIVER M"), "PDF must print the candidate name");
    assert.ok(!body.includes("???"), "PDF text must not fall back to placeholder characters");
  }
});

test("role-targeted resumes are ranked for one role each and share the verified facts", () => {
  const aiMl = buildRoleResumeText(roleResumes[0]);
  const software = buildRoleResumeText(roleResumes[1]);

  assert.match(roleResumes[0].headline, /AI\/ML ENGINEERING/);
  assert.match(roleResumes[1].headline, /SOFTWARE ENGINEERING/);
  assert.ok(aiMl.includes("SELECTED AI/ML PROJECTS"));
  assert.ok(software.includes("SELECTED ENGINEERING PROJECTS"));

  for (const text of [aiMl, software]) {
    assert.ok(text.includes("ASISH OLIVER M"));
    assert.ok(text.includes("IGNICT"));
    assert.ok(text.includes("VIT-AP University"));
    assert.ok(text.includes("Expected 2029"));
    assert.ok(text.includes(siteIdentity.social.email));
    assert.ok(!text.includes("B.Tech"), "resume text must not invent a B.Tech");
    assert.ok(!/page/i.test(text), "resume text must not claim a page count");
  }

  assert.ok(aiMl.includes("grounded LLM assistants"), "AI/ML summary comes from the supplied document");
  assert.ok(software.includes("MCP protocol evaluation"), "SWE summary comes from the supplied document");
});

test("role resume links resolve to the files the app serves", () => {
  for (const resume of roleResumes) {
    assert.equal(resume.pdfHref, siteAssets.roleResumes[resume.id].pdf);
    assert.equal(resume.textHref, siteAssets.roleResumes[resume.id].text);
    assert.ok(resume.pdfHref.endsWith(".pdf"), "PDF link must end in .pdf");
    assert.equal(resume.textHref, `/resume/${resume.id}.txt`);
  }
});

test("the generic resume PDF tells the same story as the role resumes", () => {
  const buffer = fs.readFileSync(
    path.resolve(process.cwd(), "public", siteAssets.resumePdf.replace(/^\//, ""))
  );
  assert.equal(buffer.subarray(0, 5).toString("utf-8"), "%PDF-");
  const body = buffer.toString("latin1");

  assert.ok(body.includes("ASISH OLIVER M"));
  assert.ok(body.includes("VIT-AP University"));
  assert.ok(body.includes("Expected 2029"), "the generic PDF must state the same end year");
  assert.ok(body.includes("IGNICT"));
  assert.ok(!body.includes("2021"), "the old 2021 start year must be gone");
  assert.ok(
    !body.includes("Independent Motorsport"),
    "the generic PDF must not claim work the role resumes do not list"
  );
  assert.ok(!body.includes("???"), "PDF text must not fall back to placeholder characters");
});

test("the generic resume text mirror matches the generic PDF", () => {
  const text = buildResumeText();
  assert.ok(text.includes("ASISH OLIVER M"));
  assert.ok(text.includes("Expected 2029"));
  assert.ok(text.includes("IGNICT"));
  assert.ok(!text.includes("2021"), "the old 2021 start year must be gone from the mirror too");
  assert.ok(!text.includes("Independent Motorsport"));
});

test("resolveRoleResumeId and orderRoleResumes prioritize the requested role", () => {
  assert.equal(resolveRoleResumeId("ai-ml"), "ai-ml");
  assert.equal(resolveRoleResumeId("AIML"), "ai-ml");
  assert.equal(resolveRoleResumeId("swe"), "software-engineering");
  assert.equal(resolveRoleResumeId(["software-engineering"]), "software-engineering");
  assert.equal(resolveRoleResumeId("unknown"), undefined);

  assert.deepEqual(
    orderRoleResumes("software-engineering").map((r) => r.id),
    ["software-engineering", "ai-ml"]
  );
  assert.deepEqual(
    orderRoleResumes(undefined).map((r) => r.id),
    ["ai-ml", "software-engineering"]
  );
});

test("site experience, profile, and hiring logistics align with IGNICT and Expected 2029", () => {
  assert.equal(experience.length, 1);
  assert.equal(experience[0].organization, "IGNICT");
  assert.match(experience[0].period, /Aug 2026/);
  assert.equal(education.period, "Expected 2029");

  assert.equal(profileData.experience.length, 1);
  assert.equal(profileData.experience[0].company, "IGNICT");
  assert.match(profileData.education.degree, /EXPECTED 2029/);

  const availability = hiringFacts.find((fact) => fact.label === "Availability")?.value ?? "";
  assert.match(availability, /internships/i);
  assert.ok(!/full-time/i.test(availability), "availability must match internship resumes");

  const graduation = hiringFacts.find((fact) => fact.label === "Expected graduation")?.value ?? "";
  assert.equal(graduation, "Expected 2029");
});

test("role-targeted PDFs are surfaced across navigation, walkthrough, and HUD", () => {
  const nav = fs.readFileSync(path.resolve(process.cwd(), "components/navigation/PortfolioNav.tsx"), "utf-8");
  const hud = fs.readFileSync(path.resolve(process.cwd(), "components/hud/WorldHUD.tsx"), "utf-8");
  const walkthrough = fs.readFileSync(
    path.resolve(process.cwd(), "components/frontier/RecruiterWalkthroughModal.tsx"),
    "utf-8"
  );
  const recruiterPage = fs.readFileSync(path.resolve(process.cwd(), "app/recruiter/page.tsx"), "utf-8");

  assert.ok(nav.includes("roleResumes"));
  assert.ok(hud.includes("roleResumes"));
  assert.ok(walkthrough.includes("roleResumes"));
  assert.ok(recruiterPage.includes("resolveRoleResumeId"));
  assert.ok(recruiterPage.includes("orderRoleResumes"));
});

function riskStackLine(): string[] {
  const stackLine = resumeBriefLines().find((line) => line.startsWith("STACK"));
  assert.ok(stackLine, "brief must have a STACK line");
  return stackLine
    .slice("STACK".length + 1)
    .split(",")
    .map((entry) => entry.trim())
    .filter(Boolean);
}
