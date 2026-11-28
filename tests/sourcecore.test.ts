import { describe, it } from "node:test";
import assert from "node:assert/strict";
import {
  candidateReactors,
  capsuleIds,
  getCapsule,
  sourceCapsules,
  sourcePermalink,
} from "../lib/sourcecore/capsuleRegistry";
import {
  CapsuleSchemaError,
  coerceParameters,
  parameterDefaults,
  validateRegistry,
} from "../lib/sourcecore/capsuleSchema";
import { compareOutputs, NUMERIC_TOLERANCE } from "../lib/sourcecore/conformance";
import { fixturesFor, MAX_APPROVED_EVENTS, validateEvents } from "../lib/sourcecore/fixtureRegistry";
import { referenceForFixture, referenceVectors } from "../lib/sourcecore/referenceVectors";
import { buildProofReport } from "../lib/sourcecore/proofReport";
import { sha256Hex, verifyCapsuleIntegrity } from "../lib/sourcecore/sourceIntegrity";
import { PACKAGED_SOURCES, packagedSourceFor } from "../lib/sourcecore/generated/sources";
import type { CapsuleExecutionResult, SourceCapsuleManifest } from "../lib/sourcecore/types";

const clone = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

describe("SourceCore capsule registry", () => {
  it("exposes two validated executable capsules with unique ids", () => {
    assert.equal(sourceCapsules.length, 2);
    const ids = sourceCapsules.map((capsule) => capsule.id);
    assert.deepEqual(new Set(ids).size, ids.length);
    assert.deepEqual(capsuleIds.sort(), ["livef1-dedup", "racemind-undercut"]);
  });

  it("pins every capsule to a full commit and a sha256 per source path", () => {
    for (const capsule of sourceCapsules) {
      assert.match(capsule.sourceCommit, /^[0-9a-f]{40}$/);
      assert.equal(capsule.executionMode, "ORIGINAL_BROWSER");
      for (const path of capsule.sourcePaths) {
        assert.match(capsule.sourceDigests[path], /^[0-9a-f]{64}$/);
        assert.ok(sourcePermalink(capsule, path).includes(capsule.sourceCommit));
      }
    }
  });

  it("keeps candidate reactors explicitly non-executable", () => {
    assert.equal(candidateReactors.length, 2);
    for (const candidate of candidateReactors) {
      assert.equal(candidate.executionMode, "SOURCE_ONLY");
      assert.equal(candidate.verificationState, "UNAVAILABLE");
      assert.match(candidate.sourceCommit, /^[0-9a-f]{40}$/);
      assert.equal(getCapsule(candidate.id), null);
    }
  });

  it("rejects duplicate capsule ids and malformed manifests", () => {
    assert.throws(() => validateRegistry([sourceCapsules[0], sourceCapsules[0]]), CapsuleSchemaError);

    const shortSha = { ...clone(sourceCapsules[0]), sourceCommit: "850d3c9" } as SourceCapsuleManifest;
    assert.throws(() => validateRegistry([shortSha]), CapsuleSchemaError);

    const missingDigest = clone(sourceCapsules[0]) as SourceCapsuleManifest;
    missingDigest.sourceDigests = {};
    assert.throws(() => validateRegistry([missingDigest]), CapsuleSchemaError);

    const badMode = { ...clone(sourceCapsules[0]), executionMode: "LIVE_BACKEND" } as unknown as SourceCapsuleManifest;
    assert.throws(() => validateRegistry([badMode]), CapsuleSchemaError);

    const inconsistentDefault = clone(sourceCapsules[0]) as SourceCapsuleManifest;
    inconsistentDefault.parameters[0] = {
      ...inconsistentDefault.parameters[0],
      defaultValue: 999,
    } as SourceCapsuleManifest["parameters"][number];
    assert.throws(() => validateRegistry([inconsistentDefault]), CapsuleSchemaError);
  });
});

describe("SourceCore fixtures and input bounds", () => {
  it("links every declared fixture id to an approved fixture", () => {
    for (const capsule of sourceCapsules) {
      const fixtures = fixturesFor(capsule.id);
      assert.equal(fixtures.length, capsule.fixtureIds.length);
      assert.deepEqual(
        fixtures.map((fixture) => fixture.id).sort(),
        [...capsule.fixtureIds].sort(),
      );
      for (const fixture of fixtures) {
        for (const spec of capsule.parameters) {
          const value = fixture.params[spec.name];
          assert.equal(typeof value, "number");
          assert.ok(value >= spec.min && value <= spec.max, `${fixture.id}/${spec.name} is out of bounds`);
          if (spec.integer) assert.ok(Number.isInteger(value));
        }
      }
    }
  });

  it("accepts defaults and rejects out-of-domain input instead of clamping", () => {
    const capsule = getCapsule("racemind-undercut");
    assert.ok(capsule);
    const defaults = parameterDefaults(capsule);
    const ok = coerceParameters(capsule, defaults);
    assert.equal(ok.ok, true);

    const negative = coerceParameters(capsule, { ...defaults, gap_to_rival_s: -1 });
    assert.equal(negative.ok, false);

    const tooLarge = coerceParameters(capsule, { ...defaults, fresh_tyre_advantage_s_per_lap: 99 });
    assert.equal(tooLarge.ok, false);

    const fractionLaps = coerceParameters(capsule, { ...defaults, assumed_laps_until_rival_pits: 2.5 });
    assert.equal(fractionLaps.ok, false);

    const missing = coerceParameters(capsule, {});
    assert.equal(missing.ok, false);
  });

  it("rejects event payloads outside the approved shape", () => {
    const valid = [{ sessionId: "s", eventType: "T", identity: "1" }];
    assert.equal(validateEvents(valid), null);
    assert.ok(validateEvents([]));
    assert.ok(validateEvents(undefined));
    assert.ok(validateEvents(new Array(MAX_APPROVED_EVENTS + 1).fill(valid[0])));
    assert.ok(validateEvents([{ sessionId: "s|1", eventType: "T", identity: "1" }]));
    assert.ok(validateEvents([{ sessionId: "s", eventType: "T", identity: "x".repeat(200) }]));
    assert.ok(validateEvents([{ sessionId: "s", eventType: "T", identity: "a\nb" }]));
    // Upstream identities are pipe-delimited ("1|S2|L5"), so they must be accepted.
    assert.equal(validateEvents([{ sessionId: "s", eventType: "T", identity: "1|S2|L5" }]), null);
  });
});

describe("SourceCore source integrity", () => {
  it("packages exactly one source per executable capsule", () => {
    for (const capsule of sourceCapsules) {
      const packaged = packagedSourceFor(capsule.id);
      assert.ok(packaged, `missing packaged source for ${capsule.id}`);
      assert.equal(packaged.repoPath, capsule.sourcePaths[0]);
      assert.equal(packaged.source, packaged.source.trimEnd() + "\n");
    }
  });

  it("packaged bytes match the pinned manifest digests", async () => {
    for (const capsule of sourceCapsules) {
      const packaged = packagedSourceFor(capsule.id);
      assert.ok(packaged);
      const digest = await sha256Hex(packaged.source);
      assert.equal(digest, capsule.sourceDigests[capsule.sourcePaths[0]]);
      assert.equal(digest, packaged.digest);
    }
  });

  it("reports integrity success for every executable capsule", async () => {
    for (const capsule of sourceCapsules) {
      const result = await verifyCapsuleIntegrity(capsule);
      assert.equal(result.passed, true);
      assert.ok(result.checks.every((check) => check.passed));
    }
  });

  it("detects tampering with packaged source or manifest digests", async () => {
    const packaged = PACKAGED_SOURCES[0];
    const tampered = `${packaged.source}\n# tampered\n`;
    assert.notEqual(await sha256Hex(tampered), packaged.digest);

    const capsule = getCapsule(packaged.capsuleId);
    assert.ok(capsule);
    const altered = clone(capsule) as SourceCapsuleManifest;
    altered.sourceDigests[packaged.repoPath] = "0".repeat(64);
    const result = await verifyCapsuleIntegrity(altered);
    assert.equal(result.passed, false);
  });
});

describe("SourceCore native reference vectors", () => {
  it("provides one vector per approved fixture, tied to the pinned commit", () => {
    for (const capsule of sourceCapsules) {
      assert.equal(referenceVectors.filter((vector) => vector.capsuleId === capsule.id).length, capsule.fixtureIds.length);
      for (const fixtureId of capsule.fixtureIds) {
        const vector = referenceForFixture(fixtureId);
        assert.ok(vector, `missing reference for ${fixtureId}`);
        assert.equal(vector.capsuleId, capsule.id);
        assert.equal(vector.sourceCommit, capsule.sourceCommit);
        assert.equal(vector.sourceDigest, capsule.sourceDigests[capsule.sourcePaths[0]]);
        assert.ok(vector.pythonVersion.length > 0);
      }
    }
  });

  it("undercut reference outputs satisfy the original module's arithmetic", () => {
    const capsule = getCapsule("racemind-undercut");
    assert.ok(capsule);
    for (const fixture of fixturesFor(capsule.id)) {
      const vector = referenceForFixture(fixture.id);
      assert.ok(vector);
      const output = vector.output as { is_viable: boolean; projected_gain_s: number; margin_s: number };
      const expectedGain = Number(
        (fixture.params.fresh_tyre_advantage_s_per_lap * Math.max(fixture.params.assumed_laps_until_rival_pits, 0)).toFixed(2),
      );
      const expectedMargin = Number((expectedGain - fixture.params.gap_to_rival_s).toFixed(2));
      assert.equal(output.projected_gain_s, expectedGain, `${fixture.id} projected gain`);
      assert.equal(output.margin_s, expectedMargin, `${fixture.id} margin`);
      assert.equal(output.is_viable, expectedMargin > 0, `${fixture.id} viability`);
    }
  });

  it("dedup reference outputs show real LRU eviction semantics", () => {
    const basic = referenceForFixture("lfd-basic")?.output as {
      incoming: number;
      unique: number;
      duplicates: number;
      final_cache_size: number;
      events: Array<{ is_duplicate: boolean }>;
    };
    assert.equal(basic.incoming, 4);
    assert.equal(basic.duplicates, 1);
    assert.equal(basic.unique, 3);
    assert.equal(basic.events[1].is_duplicate, true);

    const eviction = referenceForFixture("lfd-eviction")?.output as {
      duplicates: number;
      capacity_respected: boolean;
      final_cache_size: number;
      evicted_and_reobserved: string[];
      events: Array<{ is_duplicate: boolean }>;
    };
    assert.equal(eviction.duplicates, 0, "an evicted key must be accepted again");
    assert.deepEqual(eviction.evicted_and_reobserved, ["2025-monza-race|PURPLE_SECTOR|1|S2|L5"]);
    assert.equal(eviction.events[3].is_duplicate, false);
    assert.equal(eviction.capacity_respected, true);
    assert.ok(eviction.final_cache_size <= 2);

    for (const fixture of fixturesFor("livef1-dedup")) {
      const output = referenceForFixture(fixture.id)?.output as {
        capacity_respected: boolean;
        final_cache_size: number;
        capacity: number;
        incoming: number;
        unique: number;
        duplicates: number;
      };
      assert.equal(output.capacity_respected, true);
      assert.ok(output.final_cache_size <= output.capacity);
      assert.equal(output.unique + output.duplicates, output.incoming);
    }
  });
});

describe("SourceCore conformance comparison", () => {
  const meta = { fixtureId: "rm-baseline", referenceSourceCommit: "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d" };

  it("passes on identical output and fails on a divergent value", () => {
    const expected = { is_viable: true, projected_gain_s: 3, margin_s: 0.6 };
    assert.equal(compareOutputs(clone(expected), expected, meta).status, "PASS");

    const changed = { is_viable: false, projected_gain_s: 3, margin_s: 0.6 };
    const report = compareOutputs(changed, expected, meta);
    assert.equal(report.status, "FAIL");
    assert.ok(report.checks.some((check) => !check.passed));
  });

  it("uses a documented numeric tolerance instead of exact float equality", () => {
    const expected = { is_viable: true, projected_gain_s: 3, margin_s: 0.6 };
    const withinTolerance = { ...expected, margin_s: 0.6 + NUMERIC_TOLERANCE / 2 };
    assert.equal(compareOutputs(withinTolerance, expected, meta).status, "PASS");

    const beyondTolerance = { ...expected, margin_s: 0.6 + 0.01 };
    assert.equal(compareOutputs(beyondTolerance, expected, meta).status, "FAIL");
  });

  it("refuses to verify without a reference and detects missing or extra fields", () => {
    assert.equal(compareOutputs({ a: 1 }, undefined, meta).status, "NOT_VERIFIED");

    const expected = { is_viable: true, projected_gain_s: 3, margin_s: 0.6 };
    const missing = compareOutputs({ is_viable: true }, expected, meta);
    assert.equal(missing.status, "FAIL");

    const extra = compareOutputs({ ...expected, injected: 1 }, expected, meta);
    assert.equal(extra.status, "FAIL");
    assert.ok(extra.checks.some((check) => check.path === "injected"));
  });

  it("compares nested arrays element by element", () => {
    const expected = { events: [{ is_duplicate: false }, { is_duplicate: true }] };
    assert.equal(compareOutputs(clone(expected), expected, meta).status, "PASS");
    const short = { events: [{ is_duplicate: false }] };
    assert.equal(compareOutputs(short, expected, meta).status, "FAIL");
  });
});

describe("SourceCore proof report", () => {
  it("records identity, mode, input, output, reference and limitations", () => {
    const capsule = getCapsule("racemind-undercut");
    assert.ok(capsule);
    const fixture = fixturesFor(capsule.id)[0];
    const reference = referenceForFixture(fixture.id);
    assert.ok(reference);

    const execution: CapsuleExecutionResult = {
      capsuleId: capsule.id,
      fixtureId: fixture.id,
      executionId: "sc-test",
      status: "SUCCESS",
      actualOutput: reference.output,
      expectedOutput: reference.output,
      conformance: "PASS",
      elapsedMs: 12,
      errors: [],
      conformanceReport: compareOutputs(reference.output, reference.output, {
        fixtureId: fixture.id,
        referenceSourceCommit: capsule.sourceCommit,
      }),
      environment: { runtime: "python-pyodide", runtimeVersion: "0.28.3", pythonVersion: "3.13.0" },
    };

    const report = buildProofReport({ capsule, fixture, result: execution, reference });
    assert.equal(report.sourceIdentity.commit, capsule.sourceCommit);
    assert.equal(report.executionMode, "ORIGINAL_BROWSER");
    assert.match(report.executionModeLabel, /Original source/);
    assert.equal(report.input.fixtureId, fixture.id);
    assert.equal(report.comparison.status, "PASS");
    assert.ok(report.limitations.length > 0);
    assert.ok(report.sourceLinks.some((link) => link.href.includes(capsule.sourceCommit)));
  });
});
