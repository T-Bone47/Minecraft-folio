import test from "node:test";
import assert from "node:assert/strict";
import { CLI_COMMANDS } from "../lib/cli/commandRegistry";
import {
  affiliationLine,
  contactLines,
  resumeBriefLines,
  technologyFrequency,
  whoamiLines,
} from "../lib/resumeBrief";
import { siteIdentity } from "../data/site";
import { education } from "../data/experience";
import { projects } from "../data/projects";
import { siteUrls } from "../data/site";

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

function riskStackLine(): string[] {
  const stackLine = resumeBriefLines().find((line) => line.startsWith("STACK"));
  assert.ok(stackLine, "brief must have a STACK line");
  return stackLine
    .slice("STACK".length + 1)
    .split(",")
    .map((entry) => entry.trim())
    .filter(Boolean);
}
