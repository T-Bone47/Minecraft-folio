import { launchBrowser, qaBaseURL } from "./qa-browser.mjs";
import assert from "node:assert/strict";
import fs from "node:fs";

const b = await launchBrowser({ args: ["--no-sandbox"] });
const p = await b.newPage();
await p.setCacheEnabled(false);
const report = { checks: [], failures: [], browser: await b.version() };
p.on("pageerror", (e) => report.failures.push(e.message));
p.on("response", (r) => {
  if (r.url().startsWith(qaBaseURL) && r.status() >= 400 && !r.url().includes("not-a-project")) {
    report.failures.push(`${r.status()} ${r.url()}`);
  }
});

const streaming = new Set([
  "/world",
  "/Asish_Oliver_M_Resume.pdf",
  "/Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf",
  "/Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
  "/og-image.png",
  "/recruiter/opengraph-image",
  "/cursors/minecraft-arrow.png",
  "/cursors/minecraft-hand.png",
  "/cursors/minecraft-text.png",
  "/cursors/minecraft-grab.png",
  "/cursors/minecraft-denied.png",
]);

const routes = [
  "/",
  "/world",
  "/visit",
  "/recruiter",
  "/recruiter?role=ai-ml",
  "/recruiter?role=software-engineering",
  "/contact",
  "/projects",
  "/projects/live-f1-intelligence",
  "/projects/racemind-ai",
  "/Asish_Oliver_M_Resume.pdf",
  "/Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf",
  "/Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
  "/resume.txt",
  "/resume/ai-ml.txt",
  "/resume/software-engineering.txt",
  "/og-image.png",
  "/recruiter/opengraph-image",
  "/cursors/minecraft-arrow.png",
  "/cursors/minecraft-hand.png",
  "/cursors/minecraft-text.png",
  "/cursors/minecraft-grab.png",
  "/cursors/minecraft-denied.png",
];

try {
  for (const path of routes) {
    const r = await p.goto(qaBaseURL + path, {
      waitUntil: streaming.has(path) ? "domcontentloaded" : "networkidle2",
      timeout: 90000,
    });
    assert.ok(r, `no document response for ${path}`);
    assert.equal(r.status(), 200);
    assert.equal(r.headers()["x-content-type-options"], "nosniff");
    report.checks.push(path);
    console.log("route", path, r.status());
  }

  await p.goto(qaBaseURL + "/recruiter?role=software-engineering", { waitUntil: "networkidle2" });
  const firstRoleCard = await p.$eval("[data-role-resume]", (el) => el.getAttribute("data-role-resume"));
  assert.equal(firstRoleCard, "software-engineering");

  await p.goto(qaBaseURL + "/projects/live-f1-intelligence");
  if (process.env.QA_EXPECT_INDEXABLE === "1") {
    const canonical = await p.$eval("link[rel=canonical]", (e) => e.href);
    assert.equal(new URL(canonical).origin, new URL(process.env.SITE_ORIGIN).origin);
    assert.ok(canonical.endsWith("/projects/live-f1-intelligence"));
    assert.ok(!(await p.$eval("meta[name=robots]", (e) => e.content)).includes("noindex"));
    report.indexing = "configured production origin";
  } else {
    assert.equal(await p.$$eval("link[rel=canonical]", (es) => es.length), 0);
    assert.ok((await p.$eval("meta[name=robots]", (e) => e.content)).includes("noindex"));
    report.indexing = "unconfigured or preview: noindex, no canonical";
  }

  await p.goto(qaBaseURL + "/contact", { waitUntil: "networkidle2" });
  report.contacts = await p.$$eval("a[href]", (es) =>
    es.map((e) => e.href).filter((h) => /mailto:|linkedin|github/.test(h))
  );
  assert.ok(report.contacts.some((h) => h.startsWith("mailto:")));
  assert.ok(report.contacts.some((h) => h.includes("linkedin.com")));

  const missing = await p.goto(qaBaseURL + "/projects/not-a-project");
  assert.equal(missing.status(), 404);
  assert.equal(report.failures.length, 0);
  report.passed = true;
  console.log("PASS production routes, headers, role ordering, assets, metadata, contact targets and 404");
} finally {
  fs.writeFileSync("docs/production-smoke-results.json", JSON.stringify(report, null, 2));
  await b.close();
}
