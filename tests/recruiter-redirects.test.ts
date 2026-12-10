import test from "node:test";
import assert from "node:assert/strict";
import nextConfig from "../next.config";

test("recruiter link typos redirect to /recruiter", async () => {
  const redirects = await nextConfig.redirects?.();
  assert.ok(redirects, "next.config must define redirects");

  const sources = redirects.map((rule) => rule.source);
  assert.equal(new Set(sources).size, sources.length, "no redirect source repeats");

  for (const typo of ["/recruite", "/recuiter", "/recruit", "/recruiters", "/recrutier"]) {
    assert.ok(sources.includes(typo), `${typo} should redirect`);
  }

  for (const rule of redirects) {
    assert.equal(rule.destination, "/recruiter");
    assert.equal(rule.permanent, true);
    assert.ok(rule.source.startsWith("/") && rule.source !== "/recruiter");
  }
});

test("redirects do not shadow real routes", async () => {
  const redirects = await nextConfig.redirects?.();
  const sources = new Set(redirects?.map((rule) => rule.source));
  for (const route of ["/", "/about", "/recruiter", "/contact", "/systems", "/experience"]) {
    assert.ok(!sources.has(route), `${route} is a real page and must not redirect`);
  }
});
