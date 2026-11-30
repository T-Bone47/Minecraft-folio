/**
 * FRONTIER HANDOFF — CODE REVIEW LABORATORY
 *
 * Both cases below are classified EDUCATIONAL_EXERCISE. The defects were real in
 * the audited working tree and the corrections are in this branch, but a
 * VERIFIED_HISTORICAL case requires a resolvable before/after commit pair and a
 * test that failed before the fix. That pair does not exist yet, so the stronger
 * label is refused.
 */

import type { EngineeringReviewCase } from "./types";

export const REVIEW_CASES: EngineeringReviewCase[] = [
  {
    id: "review-mission-budget",
    projectId: "portfolio",
    title: "The mission compiler could breach the visitor's time budget",
    caseType: "EDUCATIONAL_EXERCISE",
    category: "TEST_QUALITY",
    requirement:
      "A compiled RoleForge mission must fit inside the visitor's selected budget: 90 s, 300 s or 600 s. The budget is the promise that makes the mission usable.",
    beforeCommit: null,
    afterCommit: null,
    sourcePaths: ["lib/roleforge/missionCompiler.ts", "tests/roleforge.test.ts"],
    findings: [
      "The greedy selector used `willFit || selectedSteps.length === 0`, so the highest-scoring step was always taken even when it alone exceeded the budget.",
      "The regression test asserted `totalDurationSeconds <= budget * 1.15`, which tolerates a 15% overshoot — exactly the defect it was meant to catch.",
      "A test that passes with the bug present is test-quality evidence, not correctness evidence.",
    ],
    reviewReasoning: [
      "The requirement is a hard ceiling, not a target, so a tolerance multiplier is the first warning sign.",
      "Reading the selection loop showed two independent escape hatches: the `length === 0` clause and the tolerant assertion.",
      "The fix has to remove the compiler's escape hatch and tighten the assertion, otherwise either one alone leaves the promise unenforced.",
    ],
    correctiveApproach:
      "Take a candidate only when it fits the remaining budget. Keep deterministic ordering so behaviour is reproducible. Replace the 1.15 tolerance with a strict ceiling and add a regression test that fails if any step is selected past the budget.",
    before: {
      label: "Selection loop — the first step always bypasses the budget",
      language: "typescript",
      sourcePath: "lib/roleforge/missionCompiler.ts",
      evidenceId: "pf-mission-compiler",
      code: `const willFit = accumulatedTime + item.candidate.estimatedDurationSeconds <= budgetSeconds;

// Always take at least the highest-scoring step
if (willFit || selectedSteps.length === 0) {
  selectedSteps.push({ /* ...step... */ });
  accumulatedTime += item.candidate.estimatedDurationSeconds;
}`,
    },
    after: {
      label: "Selection loop — a step that does not fit is never selected",
      language: "typescript",
      sourcePath: "lib/roleforge/missionCompiler.ts",
      evidenceId: "pf-mission-compiler",
      code: `const willFit = accumulatedTime + item.candidate.estimatedDurationSeconds <= budgetSeconds;

// A mission that breaches its budget is worse than a shorter mission.
if (willFit) {
  selectedSteps.push({ /* ...step... */ });
  accumulatedTime += item.candidate.estimatedDurationSeconds;
}`,
    },
    testEvidenceIds: ["pf-roleforge-tests"],
    candidateExplanation: null,
    limitations: [
      "Duration estimates are authored constants per step, not measured walk times; the budget can only be as accurate as those estimates.",
      "The UI does not currently warn when zero steps fit a hypothetical budget below 25 seconds.",
    ],
    publicationState: "PUBLISHED",
    provenanceNote:
      "Reproduced from the audited working tree at d943caf, where the defect was live. Corrected on this feature branch. Not labelled VERIFIED_HISTORICAL because no commit pair isolates the change and no pre-fix failing test was recorded.",
  },
  {
    id: "review-dossier-commit-references",
    projectId: "portfolio",
    title: "The hiring dossier cited commits and repositories that did not exist",
    caseType: "EDUCATIONAL_EXERCISE",
    category: "EVIDENCE_INTEGRITY",
    requirement:
      "Every repository link and commit SHA in a recruiter-facing document must resolve. A verification badge must correspond to evidence a reviewer can inspect.",
    beforeCommit: null,
    afterCommit: null,
    sourcePaths: ["lib/dossier/dossierData.ts", "tests/dossier.test.ts"],
    findings: [
      "Commit references were 15-character hex strings such as `8f1a2c4e6b9d0f3`, which are not valid Git object names.",
      "The dossier linked `https://github.com/T-Bone47/Live-F1-Telemetry`, which is not the canonical repository (`live-f1-intelligence`).",
      "Likewise `VyaparPulse` was used where the canonical repository is `vyaparpulse-ai`.",
      "Metrics carried `PRODUCTION_VERIFIED` and `BENCHMARK_PROVED` labels without any linked execution evidence or measurement record.",
      "The existing test only checked the shape `/^[0-9a-f]{7,40}$/i`, which every fabricated string satisfied.",
    ],
    reviewReasoning: [
      "A regex that accepts 7–40 hex characters cannot distinguish a commit from a random string; the check was structural, not evidential.",
      "The repository URL was inconsistent with the canonical registry used elsewhere in the same codebase — a cross-file contradiction.",
      "A verification label is a claim, so the label set itself has to distinguish measured, documented and unverified values.",
    ],
    correctiveApproach:
      "Derive every repository URL and commit SHA from the canonical project registry. Replace production/benchmark labels with an honest evidence scale (portfolio-measured, repository-documented, unverified). Strengthen the tests to require full 40-character SHAs, canonical repository URLs and a declared evidence level on every metric.",
    before: {
      label: "A fabricated commit and a non-canonical repository",
      language: "typescript",
      sourcePath: "lib/dossier/dossierData.ts",
      evidenceId: "pf-dossier",
      code: `repoUrl: "https://github.com/T-Bone47/Live-F1-Telemetry",
commitSha: "8f1a2c4e6b9d0f3",
// ...
verificationLevel: "PRODUCTION_VERIFIED",`,
    },
    after: {
      label: "Canonical repository, full audited SHA, honest evidence level",
      language: "typescript",
      sourcePath: "lib/dossier/dossierData.ts",
      evidenceId: "pf-dossier",
      code: `repoUrl: "https://github.com/T-Bone47/live-f1-intelligence",
commitSha: "975836a2df0e50f9d8be25005ad010168241f985",
// ...
verificationLevel: "REPOSITORY_DOCUMENTED",`,
    },
    testEvidenceIds: ["pf-dossier-tests"],
    candidateExplanation: null,
    limitations: [
      "Repository-documented metrics are still claims made by another repository; this portfolio has not reproduced them.",
      "The audit verified URLs, commits and paths, not the numerical accuracy of the external projects' own reported figures.",
    ],
    publicationState: "PUBLISHED",
    provenanceNote:
      "Observed directly in the audited working tree and corrected on this feature branch. Published as an educational exercise because the corrected state is not yet an isolated upstream commit.",
  },
  {
    id: "review-onboarding-env-command",
    projectId: "portfolio",
    title: "A handover instructed developers to copy a file that does not exist",
    caseType: "EDUCATIONAL_EXERCISE",
    category: "MAINTAINABILITY",
    requirement:
      "A developer handover must contain instructions a new engineer can actually execute. A command copied from a README is not verified until its inputs are checked.",
    beforeCommit: null,
    afterCommit: null,
    sourcePaths: ["backend/README.md", "docs/HANDOFF_RACEMIND_ONBOARDING.md", "lib/handoff/projectHandoffRegistry.ts"],
    findings: [
      "RaceMind's README instructs `cp .env.example .env` during backend setup.",
      "At the pinned commit neither the repository root nor `backend/` contains `.env.example`: both paths return HTTP 404 from raw.githubusercontent.com.",
      "The README also declares the desktop app unbuilt while `apps/desktop/` contains Electron source, so the documentation and the tree already disagree.",
    ],
    reviewReasoning: [
      "Copying setup commands from documentation is how unverified instructions propagate.",
      "The correct response is not to invent an example file in the handover: it is to mark the command blocked and publish the variables it needs.",
      "This is a defect in an external repository. The portfolio must not 'fix' another project silently; it should describe the gap and propose the change as a task.",
    ],
    correctiveApproach:
      "Classify the command BLOCKED in the handover, list the required environment variables with placeholder values, and add an upstream task to ship a real `.env.example` with no secrets. The handover's setup status stays COMMANDS_REVIEWED rather than claiming a clean setup.",
    before: {
      label: "Documented command with a missing input",
      language: "bash",
      sourcePath: "backend/README.md",
      evidenceId: "rm-backend-readme",
      code: `cp .env.example .env   # then edit DATABASE_URL / SECRET_KEY for your machine`,
    },
    after: {
      label: "Handover marks the command blocked and publishes the variable contract",
      language: "typescript",
      sourcePath: "lib/handoff/projectHandoffRegistry.ts",
      evidenceId: "pf-handoff-policy",
      code: `{
  command: "cp .env.example .env",
  status: "BLOCKED",
  note: "No .env.example exists at the pinned commit. Create the file by hand using the variable table below.",
}`,
    },
    testEvidenceIds: ["pf-handoff-tests"],
    candidateExplanation: null,
    limitations: [
      "The variable list was assembled from the README, pyproject and application configuration; it may be incomplete for optional integrations.",
      "No upstream fix was made: modifying another repository was outside this task's authority.",
    ],
    publicationState: "PUBLISHED",
    provenanceNote:
      "The broken command and the missing file were verified at the pinned external commit during this audit. The handover correction is part of this branch.",
  },
];

export function getReviewCase(id: string): EngineeringReviewCase | null {
  return REVIEW_CASES.find((record) => record.id === id) ?? null;
}

export const REVIEW_CATEGORY_COUNTS = REVIEW_CASES.reduce<Record<string, number>>((acc, record) => {
  acc[record.category] = (acc[record.category] ?? 0) + 1;
  return acc;
}, {});
