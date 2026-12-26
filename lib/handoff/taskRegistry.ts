/**
 * FRONTIER HANDOFF — ENGINEERING WORK ORDER BOARD
 *
 * All four entries are PROPOSED onboarding exercises, not repository issues. The
 * two open pull requests in RaceMind-AI at audit time were unrelated dataset
 * imports, so citing them as engineering tasks would have been misleading.
 */

import type { EngineeringTask } from "./types";

export const ENGINEERING_TASKS: EngineeringTask[] = [
  {
    id: "task-racemind-undercut-boundary-test",
    projectId: "racemind",
    title: "Pin the undercut boundary with a real unit test",
    problem:
      "`backend/strategy/undercut.py` computes a strategy margin, but no upstream test imports it. SourceCore had to generate its own native reference vectors because the module was untested.",
    context:
      "The function is small and deterministic: gap to the rival, fresh-tyre advantage per lap, and assumed laps until the rival stops. Its rounding to two decimals makes the zero-margin boundary the interesting case.",
    status: "PROPOSED",
    sourcePaths: ["backend/strategy/undercut.py", "backend/tests/test_strategy_engine.py"],
    expectedOutcome:
      "A new pytest module that imports the real `analyze()` function and asserts its documented contract at the boundaries, without reimplementing the maths in the test.",
    acceptanceCriteria: [
      "The test imports `backend.strategy.undercut` directly rather than calling an HTTP endpoint.",
      "The zero-margin case asserts the exact returned fields, including the two-decimal rounding.",
      "A zero-lap accumulator and a zero fresh-tyre advantage each have an explicit expectation.",
      "Running `pytest` from `backend/` passes locally, and the new test fails if the comparison operator is inverted.",
    ],
    dependencies: ["Python 3.11+", "backend/requirements-dev.txt"],
    scopeBoundaries: [
      "Do not change the strategy formula in the same change.",
      "Do not add a test that duplicates the implementation arithmetic.",
    ],
    testingApproach: "Run `cd backend && pytest -k undercut` and then the full suite to confirm no regressions.",
    issueUrl: null,
    proposedBy: "CANDIDATE_PLAN",
    lastVerifiedOn: "2026-11-28",
    evidenceIds: ["rm-undercut", "rm-test-strategy"],
  },
  {
    id: "task-racemind-env-example",
    projectId: "racemind",
    title: "Ship a real .env.example for backend setup",
    problem:
      "The README instructs `cp .env.example .env`, but no such file exists at the pinned commit, so a new developer's first setup step fails.",
    context:
      "The backend requires DATABASE_URL and SECRET_KEY, and optionally an Anthropic key for the AI Engineer. A safe example file documents the shape of each value without containing one.",
    status: "PROPOSED",
    sourcePaths: ["backend/README.md", "backend/pyproject.toml", "backend/config"],
    expectedOutcome:
      "A committed `backend/.env.example` containing placeholders only, plus a README correction if the documented path changes.",
    acceptanceCriteria: [
      "Every required variable appears with a placeholder value.",
      "No real credential, host or token is present.",
      "`cp .env.example .env` followed by editing the placeholders is sufficient to start the app against a local database.",
      "The handover's setup command can move from BLOCKED to REVIEWED.",
    ],
    dependencies: ["A running PostgreSQL instance to confirm the app starts"],
    scopeBoundaries: ["Do not change configuration loading behaviour.", "Do not commit any filled-in .env file."],
    testingApproach: "Start the API with the example file and confirm the health endpoint responds.",
    issueUrl: null,
    proposedBy: "CANDIDATE_PLAN",
    lastVerifiedOn: "2026-11-28",
    evidenceIds: ["rm-backend-readme", "rm-pyproject"],
  },
  {
    id: "task-sentinel-event-contract-test",
    projectId: "sentinel",
    title: "Add a malformed-event rejection test for the detection boundary",
    problem:
      "Detection rules are only meaningful if malformed events cannot reach them. The event contract is documented, but a reader has to trust that the boundary is exercised.",
    context:
      "`docs/EVENT_CONTRACT.md` is the contract. The rules live in `sentinel-ai-backend/app/detections/rules.py`. Synthetic fixtures keep the test free of any real incident data.",
    status: "PROPOSED",
    sourcePaths: ["sentinel-ai-backend/app/detections/rules.py", "docs/EVENT_CONTRACT.md"],
    expectedOutcome:
      "A test that submits an event missing a contract-required field and asserts a deterministic rejection rather than a rule evaluation.",
    acceptanceCriteria: [
      "The fixture is synthetic and contains no real identity data.",
      "The assertion distinguishes rejection from 'no detection'.",
      "The test fails if validation is removed from the boundary.",
      "No credentials, seeded demo passwords or private datasets appear in the test.",
    ],
    dependencies: ["PostgreSQL 16 for the full backend suite"],
    scopeBoundaries: [
      "Do not add a new detection rule in the same change.",
      "Do not use the LANL evaluation dataset.",
    ],
    testingApproach: "Run the backend pytest suite against SQLite, then repeat against PostgreSQL 16.",
    issueUrl: null,
    proposedBy: "CANDIDATE_PLAN",
    lastVerifiedOn: "2026-11-28",
    evidenceIds: ["sn-rules", "sn-event-contract"],
  },
  {
    id: "task-eafc-identity-conflict",
    projectId: "ea-fc",
    title: "Reproduce and document one player identity conflict",
    problem:
      "Player suitability depends on resolving records to one canonical player. The failure mode — two records for one player, or one record for two — is not currently demonstrated by a minimal reproduction.",
    context:
      "The frozen engine scores players after identity resolution. A conflict investigation should start from a synthetic pair of records and make the resolution decision inspectable.",
    status: "PROPOSED",
    sourcePaths: ["backend/tests/test_golden_fixtures_v3_2.py", "docs/KNOWN_LIMITATIONS.md"],
    expectedOutcome:
      "A deterministic reproduction using synthetic player records, a written explanation of the resolution rule, and a test that pins the expected outcome.",
    acceptanceCriteria: [
      "The reproduction uses synthetic attributes only; no licensed dataset is redistributed.",
      "The test states which signal (identifier, name, attributes) decides the merge.",
      "The behaviour is identical across two runs.",
      "The finding is recorded in the handover's limitations, even if the resolution is judged acceptable.",
    ],
    dependencies: ["PostgreSQL 16", "Backend dependencies installed"],
    scopeBoundaries: [
      "Do not tune recommendation weights while investigating identity.",
      "Do not publish any real player dataset or screenshot containing licensed UI assets.",
    ],
    testingApproach: "Add the reproduction to the golden-fixture suite and run it twice to confirm determinism.",
    issueUrl: null,
    proposedBy: "CANDIDATE_PLAN",
    lastVerifiedOn: "2026-11-28",
    evidenceIds: ["ea-golden-tests", "ea-limits"],
  },
];

export function getEngineeringTask(id: string): EngineeringTask | null {
  return ENGINEERING_TASKS.find((task) => task.id === id) ?? null;
}

export function getTasksForProject(projectId: string): EngineeringTask[] {
  return ENGINEERING_TASKS.filter((task) => task.projectId === projectId);
}
