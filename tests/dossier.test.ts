import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { DOSSIER_PROFILES, getCandidateDossier } from "../lib/dossier/dossierData";
import { DossierTrackId } from "../lib/dossier/types";

describe("Hiring Committee Dossier Engine", () => {
  const canonicalTracks: DossierTrackId[] = ["motorsport", "systems", "aiml", "architect"];

  it("contains all 4 canonical hiring tracks", () => {
    for (const track of canonicalTracks) {
      assert.ok(DOSSIER_PROFILES[track], `Track ${track} must exist`);
      assert.equal(DOSSIER_PROFILES[track].id, track);
      assert.ok(DOSSIER_PROFILES[track].title.length > 0);
      assert.ok(DOSSIER_PROFILES[track].targetRoles.length >= 3);
    }
  });

  it("every track declares an honest evidence level for every metric", () => {
    const allowed = new Set(["PORTFOLIO_MEASURED", "REPOSITORY_DOCUMENTED", "UNVERIFIED"]);
    for (const track of canonicalTracks) {
      const profile = DOSSIER_PROFILES[track];
      assert.equal(profile.keyMetrics.length, 4, `Track ${track} must declare 4 key metrics`);

      for (const metric of profile.keyMetrics) {
        assert.ok(metric.label.length > 0);
        assert.ok(metric.value.length > 0);
        assert.ok(metric.subtext.length > 0);
        assert.ok(
          allowed.has(metric.verificationLevel),
          `Unsupported verification level "${metric.verificationLevel}" on ${metric.label}`
        );
        assert.doesNotMatch(metric.verificationLevel, /PRODUCTION_VERIFIED|BENCHMARK_PROVED|CRYPTOGRAPHIC_AUDIT/);
      }
    }
  });

  it("featured projects declare resolvable full commit SHAs and canonical repositories", () => {
    const canonicalRepos = new Set([
      "https://github.com/T-Bone47/RaceMind-AI",
      "https://github.com/T-Bone47/live-f1-intelligence",
      "https://github.com/T-Bone47/Sentinel-AI",
      "https://github.com/T-Bone47/vyaparpulse-ai",
      "https://github.com/T-Bone47/Minecraft-folio",
    ]);
    for (const track of canonicalTracks) {
      const profile = DOSSIER_PROFILES[track];
      assert.ok(profile.featuredProjects.length >= 2, `Track ${track} must have at least 2 featured projects`);

      for (const proj of profile.featuredProjects) {
        assert.ok(proj.name.length > 0);
        assert.match(proj.commitSha, /^[0-9a-f]{40}$/i, `Project ${proj.name} must declare a full 40-character commit SHA`);
        assert.ok(canonicalRepos.has(proj.repoUrl), `Project ${proj.name} must reference a canonical repository`);
        assert.equal(proj.evidenceLayerCount, 6, "Must specify 6-layer evidence framework");
        assert.ok(proj.keyInvariants.length >= 2, "Must specify key invariants");
      }
    }
  });

  it("architectural invariants provide formal LaTeX derivations and existing test suites", () => {
    for (const track of canonicalTracks) {
      const profile = DOSSIER_PROFILES[track];
      assert.ok(profile.architecturalInvariants.length >= 2, `Track ${track} must have >= 2 formal invariants`);

      for (const inv of profile.architecturalInvariants) {
        assert.ok(inv.name.length > 0);
        assert.ok(inv.formulationLatex.length > 0);
        assert.ok(inv.explanation.length > 0);
        assert.ok(inv.testSuite.startsWith("tests/"), `Test suite ${inv.testSuite} must be in tests/`);
        assert.ok(inv.codeLocation.includes(":L"), `Code location must cite line numbers: ${inv.codeLocation}`);
      }
    }
  });

  it("candidate manifest resolves canonical author identity and defaults", () => {
    const defaultDossier = getCandidateDossier();
    assert.equal(defaultDossier.candidateName, "ASISH OLIVER M");
    assert.equal(defaultDossier.activeTrack, "motorsport");
    assert.equal(defaultDossier.githubProfile, "https://github.com/T-Bone47");
    assert.ok(defaultDossier.canonicalOrigin.includes("asish-engineering-world.vercel.app"));

    const systemsDossier = getCandidateDossier("systems");
    assert.equal(systemsDossier.activeTrack, "systems");
  });
});

