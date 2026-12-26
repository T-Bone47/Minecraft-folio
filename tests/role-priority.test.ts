import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { primaryRole, rolePriority, siteIdentity } from "../data/site";
import { profileData } from "../data/profile";
import { roleResumes } from "../data/roleResumes";

test("role priority puts AI/ML first and game development last", () => {
  assert.deepEqual(
    rolePriority.map((role) => role.id),
    ["ai-ml", "software-engineering", "full-stack", "motorsport", "game-development"]
  );
  assert.equal(rolePriority[0].tier, "PRIMARY");
  assert.equal(rolePriority[1].tier, "SECOND");
  assert.equal(rolePriority[2].tier, "THIRD");
  assert.equal(rolePriority[3].tier, "DOMAIN EDGE");
  assert.equal(rolePriority[4].tier, "EXPLORATORY");
});

test("every priority role carries a note and the top two set primaryRole", () => {
  for (const role of rolePriority) {
    assert.ok(role.note.length > 40, `${role.id} needs a note that states its evidence`);
  }
  assert.deepEqual(primaryRole, ["AI / ML ENGINEER", "SOFTWARE ENGINEER"]);
  assert.deepEqual(siteIdentity.primaryRole, primaryRole);
});

test("the two supplied resumes cover the top two roles, in the same order", () => {
  assert.deepEqual(
    rolePriority.filter((role) => role.resumeId).map((role) => role.resumeId),
    ["ai-ml", "software-engineering"]
  );
  assert.deepEqual(
    roleResumes.map((resume) => resume.id),
    ["ai-ml", "software-engineering"]
  );
});

test("profile roles follow the same order and stop before game development", () => {
  assert.equal(profileData.roles[0], "AI / ML ENGINEER");
  assert.equal(profileData.roles[1], "SOFTWARE ENGINEER");
  assert.equal(profileData.roles[profileData.roles.length - 1], "MOTORSPORT SOFTWARE");
  assert.ok(!profileData.roles.some((role) => role.includes("GAME")));
});

test("the recruiter page renders the shared priority list", () => {
  const page = fs.readFileSync(path.resolve(process.cwd(), "app/recruiter/page.tsx"), "utf-8");
  assert.ok(page.includes("rolePriority.map"), "recruiter page must render rolePriority");
  assert.ok(page.includes("ROLE PRIORITY"));
  assert.ok(page.includes("AI / ML ENGINEER · SOFTWARE ENGINEER · FULL STACK DEVELOPER"));
});
