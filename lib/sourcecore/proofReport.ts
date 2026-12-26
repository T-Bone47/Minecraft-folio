import { sourcePermalink, testPermalink } from "./capsuleRegistry";
import type {
  CapsuleExecutionResult,
  CapsuleFixture,
  ProofReport,
  ReferenceVector,
  SourceCapsuleManifest,
} from "./types";

const MODE_LABELS: Record<SourceCapsuleManifest["executionMode"], string> = {
  ORIGINAL_BROWSER: "Original source · browser execution (approved adapter)",
  ORIGINAL_CI_REPLAY: "Original source · recorded CI execution (not live)",
  VERIFIED_PORT: "Verified port (not original source execution)",
  EDUCATIONAL_RECONSTRUCTION: "Educational reconstruction (not the original implementation)",
  SOURCE_ONLY: "Source inspection only (not executed)",
};

export function executionModeLabel(mode: SourceCapsuleManifest["executionMode"]): string {
  return MODE_LABELS[mode];
}

export function buildProofReport(args: {
  capsule: SourceCapsuleManifest;
  fixture: CapsuleFixture;
  result: CapsuleExecutionResult;
  reference: ReferenceVector | null;
}): ProofReport {
  const { capsule, fixture, result, reference } = args;
  const sourceLinks = capsule.sourcePaths.map((path) => ({
    label: path,
    href: sourcePermalink(capsule, path),
  }));
  const tests = testPermalink(capsule);
  if (tests) sourceLinks.push({ label: capsule.upstreamTestEvidence.path ?? "tests", href: tests });

  return {
    capsuleId: capsule.id,
    executionId: result.executionId,
    generatedAt: new Date().toISOString(),
    sourceIdentity: {
      project: capsule.projectId,
      repository: capsule.repository,
      commit: capsule.sourceCommit,
      paths: capsule.sourcePaths,
      digests: capsule.sourceDigests,
      permalinks: capsule.sourcePaths.map((path) => sourcePermalink(capsule, path)),
    },
    executionMode: capsule.executionMode,
    executionModeLabel: executionModeLabel(capsule.executionMode),
    input: {
      fixtureId: fixture.id,
      fixtureLabel: fixture.label,
      params: fixture.params,
      eventCount: fixture.events?.length,
    },
    output: result.actualOutput,
    reference: {
      available: Boolean(reference),
      commit: reference?.sourceCommit ?? null,
      output: reference?.output ?? null,
      generatedAt: reference?.generatedAt ?? null,
    },
    comparison:
      result.conformanceReport ?? {
        status: "NOT_VERIFIED",
        checks: [],
        tolerance: 0,
        referenceFixtureId: fixture.id,
        referenceSourceCommit: null,
        note: "No comparison was performed for this execution.",
      },
    environment: {
      runtime: result.environment?.runtime ?? capsule.runtime.runtime,
      runtimeVersion: result.environment?.runtimeVersion ?? capsule.runtime.runtimeVersion,
      pythonVersion: result.environment?.pythonVersion ?? "unknown",
    },
    limitations: capsule.limitations,
    sourceLinks,
  };
}

export function proofReportJson(report: ProofReport): string {
  return JSON.stringify(report, null, 2);
}
