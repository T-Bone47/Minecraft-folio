import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import SummaryOpenGraphImage from "../app/summary/opengraph-image";
import WorkOpenGraphImage from "../app/work/opengraph-image";
import ContactOpenGraphImage from "../app/contact/opengraph-image";
import ExperienceOpenGraphImage from "../app/experience/opengraph-image";
import DossierOpenGraphImage from "../app/dossier/opengraph-image";
import AboutOpenGraphImage from "../app/about/opengraph-image";
import ProjectOpenGraphImage from "../app/work/[slug]/opengraph-image";

const ROUTES = [
  "recruiter",
  "summary",
  "work",
  "projects",
  "work/[slug]",
  "projects/[slug]",
  "contact",
  "experience",
  "dossier",
  "about",
];

test("every key portfolio route declares a 1200x630 PNG opengraph-image", () => {
  for (const route of ROUTES) {
    const file = path.resolve(process.cwd(), "app", route, "opengraph-image.tsx");
    assert.ok(fs.existsSync(file), `Missing opengraph-image.tsx for /${route}`);
    const content = fs.readFileSync(file, "utf-8");
    assert.match(content, /width:\s*1200,\s*height:\s*630/);
    assert.ok(content.includes('contentType = "image/png"'));
  }
});

test("pages with dedicated OG images do not hardcode the generic /og-image.png fallback", () => {
  for (const route of ["summary", "work", "work/[slug]", "contact", "experience", "dossier", "about"]) {
    const file = path.resolve(process.cwd(), "app", route, "page.tsx");
    const content = fs.readFileSync(file, "utf-8");
    assert.ok(!content.includes("/og-image.png"), `/${route}/page.tsx should use its colocated opengraph-image`);
  }
});

test("dedicated Open Graph generators render valid PNG responses", async () => {
  const responses = await Promise.all([
    SummaryOpenGraphImage(),
    WorkOpenGraphImage(),
    ContactOpenGraphImage(),
    ExperienceOpenGraphImage(),
    DossierOpenGraphImage(),
    AboutOpenGraphImage(),
    ProjectOpenGraphImage({ params: Promise.resolve({ slug: "racemind-ai" }) }),
  ]);

  for (const response of responses) {
    assert.equal(response.headers.get("content-type"), "image/png");
    const bytes = new Uint8Array(await response.arrayBuffer());
    assert.deepEqual(Array.from(bytes.slice(0, 4)), [0x89, 0x50, 0x4e, 0x47]);
    assert.ok(bytes.length > 5000, `Expected full PNG payload, got ${bytes.length} bytes`);
  }
});
