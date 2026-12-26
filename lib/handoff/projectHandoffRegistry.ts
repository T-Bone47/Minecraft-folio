/**
 * FRONTIER HANDOFF — PROJECT HANDOVER REGISTRY
 *
 * Every path, command and limitation below was checked against the pinned
 * commit named in each record during the audit. Where a command could not be
 * verified it is marked UNVERIFIED or BLOCKED rather than presented as tested.
 */

import { HANDOFF_REPOSITORIES } from "./evidenceAdapter";
import type { ProjectHandoff } from "./types";

export const PROJECT_HANDOFFS: ProjectHandoff[] = [
  {
    projectId: "racemind",
    displayName: "RaceMind AI",
    repository: HANDOFF_REPOSITORIES.racemind.url,
    auditedCommit: HANDOFF_REPOSITORIES.racemind.commit,
    license: "MIT (LICENSE present at the pinned commit)",
    language: "Python 3.11+ backend (FastAPI), TypeScript desktop shell",
    purpose:
      "A race-engineering assistant for sim racing: it normalises game telemetry behind one provider-agnostic abstraction, then runs a rule-based strategy engine (pit windows, undercut/overcut, tyre and weather models) with an LLM-driven engineer for radio-style questions.",
    systemContext:
      "One monorepo. `backend/` is the implemented service. `apps/desktop/` contains an Electron shell that talks to a local backend. `packages/` is a workspace skeleton. The pin used here is the repository default branch at audit time, whose README still describes the website and desktop app as unbuilt even though desktop source exists — a documentation/reality mismatch the handover reports rather than smooths over.",
    architecture: [
      {
        name: "Telemetry transport",
        description:
          "A real asyncio UDP listener feeds a queue, and `packet_router.py` dispatches by game. Per-year byte layouts are registered stubs, not guesses.",
      },
      {
        name: "Strategy engine",
        description:
          "Small, deterministic modules under `backend/strategy/` calculate pit windows, undercut and overcut deltas, traffic, weather, fuel and tyre behaviour.",
      },
      {
        name: "API and persistence",
        description:
          "FastAPI routes sit above a service layer, with async SQLAlchemy 2.0 models, Alembic migrations and PostgreSQL; JWT auth guards the API.",
      },
      {
        name: "AI Engineer",
        description:
          "An LLM client with prompts and session memory. It fails closed with a clear 503 when no API key is configured rather than pretending to answer.",
      },
    ],
    directories: [
      { path: "backend/api", purpose: "FastAPI app, routes, schemas and dependency wiring" },
      { path: "backend/auth", purpose: "Password hashing and JWT issuance/validation" },
      { path: "backend/telemetry", purpose: "UDP listener, replay, recorder and per-year parsers" },
      { path: "backend/strategy", purpose: "Pit window, undercut/overcut, traffic, weather, tyre and fuel logic" },
      { path: "backend/database", purpose: "Declarative base, async sessions, ORM models and repositories" },
      { path: "backend/tests", purpose: "Pytest suite (in-memory SQLite by default)" },
      { path: "apps/desktop", purpose: "Electron shell and local backend packaging" },
      { path: "docs", purpose: "Architecture and database notes" },
    ],
    entryPoints: [
      { path: "backend/api/main.py", role: "FastAPI application object and router registration", evidenceId: "rm-api" },
      {
        path: "backend/strategy/undercut.py",
        role: "The undercut calculation that SourceCore also executes in the browser",
        evidenceId: "rm-undercut",
      },
      {
        path: "backend/strategy/pit_window.py",
        role: "Pit-window evaluation and re-entry logic",
        evidenceId: "rm-pitwindow",
      },
      {
        path: "backend/telemetry/udp_listener.py",
        role: "Asyncio UDP socket listener and packet queue",
        evidenceId: "rm-udp",
      },
      {
        path: "backend/telemetry/packet_router.py",
        role: "Transport dispatch plus the deliberately unimplemented per-year decoders",
        evidenceId: "rm-router",
      },
      {
        path: "backend/tests/test_strategy_engine.py",
        role: "Strategy test suite — note that no upstream test imports `undercut.py`",
        evidenceId: "rm-test-strategy",
      },
    ],
    setup: [
      {
        command: "docker compose up postgres -d",
        description: "Start the PostgreSQL service defined at the repository root.",
        status: "REVIEWED",
        note: "Documented in the root README. Not executed during this audit, which had no Docker daemon.",
      },
      {
        command: "cd backend && pip install -r requirements-dev.txt",
        description: "Install runtime and development dependencies.",
        status: "REVIEWED",
        note: "requirements-dev.txt exists at the pinned commit.",
      },
      {
        command: "cp .env.example .env",
        description: "Create local configuration from the shipped example.",
        status: "BLOCKED",
        note: "No `.env.example` exists at the pinned commit — the root and `backend/` paths both return 404. The documented command cannot succeed. Create the file by hand using the variable table below.",
      },
      {
        command: "cd backend && alembic upgrade head",
        description: "Apply database migrations.",
        status: "REVIEWED",
      },
      {
        command: "cd backend && uvicorn api.main:app --reload",
        description: "Run the API with interactive docs at /docs.",
        status: "REVIEWED",
      },
    ],
    environment: [
      {
        name: "DATABASE_URL",
        purpose: "Async SQLAlchemy connection string used by the API and Alembic",
        required: true,
        exampleValue: "postgresql+asyncpg://USER:PASSWORD@localhost:5432/racemind",
      },
      {
        name: "SECRET_KEY",
        purpose: "JWT signing key",
        required: true,
        exampleValue: "<generate a local random value>",
      },
      {
        name: "ANTHROPIC_API_KEY",
        purpose: "Enables the AI Engineer; without it the endpoint returns 503 by design",
        required: false,
        exampleValue: "<your own key, never committed>",
      },
      {
        name: "TEST_DATABASE_URL",
        purpose: "Runs the same pytest suite against real PostgreSQL instead of SQLite",
        required: false,
        exampleValue: "postgresql+asyncpg://USER:PASSWORD@localhost:5432/racemind_test",
      },
    ],
    testing: [
      {
        command: "cd backend && pytest",
        scope: "Full backend suite, in-memory SQLite, no external services",
        status: "REVIEWED",
        note: "The repository documents this command and its SQLite default. This portfolio did not run it.",
      },
      { command: "cd backend && ruff check .", scope: "Lint", status: "REVIEWED" },
      { command: "cd backend && mypy .", scope: "Static types", status: "REVIEWED" },
    ],
    limitations: [
      "Per-game-year UDP packet decoding is deliberately unimplemented: the transport is real and tested, the byte layouts are registered stubs.",
      "Local STT/TTS provider interfaces exist, but no local speech model is plugged in.",
      "The AI Engineer requires an external API key and fails closed without one.",
      "No `.env.example` exists at the pinned commit, so the documented setup command is broken.",
      "The root README says the desktop app is not built, while `apps/desktop/` contains Electron source. Documentation and tree disagree.",
    ],
    firstTaskId: "task-racemind-undercut-boundary-test",
    onboardingStatus: "COMMANDS_REVIEWED",
    onboardingStatusDetail:
      "Commands and paths were read from the repository at the pinned commit and each file path was confirmed to resolve. Nothing was installed or executed here, and one documented command is blocked because its input file is missing.",
    sourceCoreCapsuleIds: ["racemind-undercut"],
    evidenceIds: [
      "rm-api",
      "rm-undercut",
      "rm-pitwindow",
      "rm-tyre",
      "rm-udp",
      "rm-router",
      "rm-replay",
      "rm-test-strategy",
      "rm-backend-readme",
      "rm-docs-arch",
      "rm-pyproject",
    ],
  },
  {
    projectId: "sentinel",
    displayName: "Sentinel AI",
    repository: HANDOFF_REPOSITORIES.sentinel.url,
    auditedCommit: HANDOFF_REPOSITORIES.sentinel.commit,
    license: "Apache-2.0 (LICENSE present at the pinned commit)",
    language: "Python 3.11+ backend (FastAPI), React + TypeScript frontend",
    purpose:
      "A governance, risk and compliance platform for AI systems: authentication and record-level permissions, an immutable security-event store, deterministic identity detection rules, and a transparent trust score built from live queries.",
    systemContext:
      "The pinned README calls this a defensive security research project, not production software, and reports its own negative evaluation result. The backend owns all state; the React app is an integration client with no runtime data fallback.",
    architecture: [
      {
        name: "Identity and permissions",
        description: "JWT sessions plus role and record-level permissions enforced in the API.",
      },
      {
        name: "Immutable event store",
        description: "Security events carry provenance and are append-only by contract, documented in docs/EVENT_CONTRACT.md.",
      },
      {
        name: "Detection rules",
        description: "Five identity rules with pre-registered contracts, evaluated against synthetic fixtures.",
      },
      {
        name: "Deterministic reporting",
        description:
          "The trust score exposes its components, weights and formula and is labelled deterministic_phase1; no LLM is configured and every AI response declares llm_used: false.",
      },
    ],
    directories: [
      { path: "sentinel-ai-backend/app", purpose: "FastAPI app, models, ingestion, services and routers" },
      { path: "sentinel-ai-backend/app/detections", purpose: "Deterministic detection rules" },
      { path: "sentinel-ai-backend/datasets", purpose: "Fictional demo CSVs with their own provenance note" },
      { path: "sentinel-ai-backend/migrations", purpose: "Alembic migrations" },
      { path: "sentinel-ai-backend/tests", purpose: "Backend integration tests" },
      { path: "src", purpose: "React integration layer, hooks, components and 21 screens" },
      { path: "docs", purpose: "Event contract, threat model, data provenance and progress" },
    ],
    entryPoints: [
      { path: "sentinel-ai-backend/app/main.py", role: "FastAPI application entry point", evidenceId: "sn-main" },
      {
        path: "sentinel-ai-backend/app/detections/rules.py",
        role: "Deterministic identity detection rules",
        evidenceId: "sn-rules",
      },
      {
        path: "sentinel-ai-backend/app/services/risk_intelligence.py",
        role: "Risk evaluation service",
        evidenceId: "sn-risk",
      },
      {
        path: "sentinel-ai-backend/app/services/evidence_intelligence.py",
        role: "Evidence coverage and intelligence service",
        evidenceId: "sn-evidence",
      },
      {
        path: "docs/EVENT_CONTRACT.md",
        role: "The security-event contract new code must satisfy",
        evidenceId: "sn-event-contract",
      },
    ],
    setup: [
      {
        command: "cd sentinel-ai-backend && bash scripts/setup_postgres.sh",
        description: "Create a local PostgreSQL 16 database",
        status: "REVIEWED",
        note: "Platform-specific shell script; written for a Unix-like shell and not reviewed line by line.",
      },
      {
        command: "pip install -e \".[dev]\"",
        description: "Install the backend and its development extras",
        status: "REVIEWED",
      },
      {
        command: "cp .env.example .env",
        description: "Create local configuration",
        status: "REVIEWED",
        note: "`.env.example` exists in `sentinel-ai-backend/` at the pinned commit.",
      },
      { command: "alembic upgrade head", description: "Create the 18 schema tables", status: "REVIEWED" },
      {
        command: "python -m app.ingestion.run",
        description: "Load the 15 fictional datasets idempotently",
        status: "REVIEWED",
      },
      {
        command: "uvicorn app.main:app --reload",
        description: "Run the API",
        status: "REVIEWED",
      },
    ],
    environment: [
      {
        name: "DATABASE_URL",
        purpose: "PostgreSQL connection string",
        required: true,
        exampleValue: "postgresql+psycopg://USER:PASSWORD@localhost:5432/sentinel_ai",
      },
      {
        name: "JWT_SECRET",
        purpose: "Session token signing key",
        required: true,
        exampleValue: "<generate a local random value>",
      },
    ],
    testing: [
      {
        command: "cd sentinel-ai-backend && pytest",
        scope: "Backend integration tests; the README reports 628 passed / 2 skipped in CI",
        status: "REVIEWED",
        note: "The counts are the repository's claim, not a result reproduced by this portfolio.",
      },
      {
        command: "TEST_DATABASE_URL=postgresql://... pytest",
        scope: "Same suite against PostgreSQL 16",
        status: "REVIEWED",
      },
    ],
    limitations: [
      "Requires PostgreSQL and seeded datasets; a clean local setup was not executed in this audit.",
      "Detection rules are tested on synthetic fixtures; the README reports a documented negative result on real red-team data.",
      "The investigation workflow and grounded AI answers are declared not built yet.",
      "All datasets are fictional demo data and must be treated as such.",
    ],
    firstTaskId: "task-sentinel-event-contract-test",
    onboardingStatus: "REQUIRES_EXTERNAL_SERVICE",
    onboardingStatusDetail:
      "Repository paths and commands were verified to exist at the pinned commit. A clean setup requires PostgreSQL 16 and seeded demo data, which this audit did not provision, so setup is not claimed as verified.",
    sourceCoreCapsuleIds: [],
    evidenceIds: ["sn-main", "sn-rules", "sn-risk", "sn-evidence", "sn-event-contract", "sn-progress", "sn-pyproject"],
  },
  {
    projectId: "ea-fc",
    displayName: "EA FC Intelligence",
    repository: HANDOFF_REPOSITORIES["ea-fc"].url,
    auditedCommit: HANDOFF_REPOSITORIES["ea-fc"].commit,
    license: "Not resolved during this audit — check the repository before redistributing",
    language: "Python 3.12+ backend (FastAPI), React 18 + Vite frontend",
    purpose:
      "A tactical analysis and squad-optimisation platform for EA SPORTS FC. A frozen deterministic recommendation engine decomposes player suitability into explicit weighted components, while an optional AI coach is restricted to verified tool calls and explanation.",
    systemContext:
      "Deterministic football engines own the maths; the LLM layer is retrievable and explainable but not authoritative. The repository publishes an implemented/experimental/planned table and treats that table as the contract.",
    architecture: [
      {
        name: "Frozen recommendation engine",
        description:
          "V3.2.1 scores players through named components (overall, position, attribute, tactical, playstyle, team fit) rather than an opaque model, with strict FC26/FC27 isolation.",
      },
      {
        name: "Squad and decision engines",
        description: "Lineup solving, cohesion rules, counterfactual replay with hindsight stripped, and bounded uncertainty.",
      },
      {
        name: "Computer vision baseline",
        description:
          "PyAV decoding, pitch homography and ByteTrack association, with a classical HSV contour baseline and no bundled ONNX detector weights.",
      },
      {
        name: "Hybrid coach",
        description:
          "Typed tool handlers over validated data, with deterministic offline fallbacks and circuit breakers around free-tier providers.",
      },
    ],
    directories: [
      { path: "backend", purpose: "FastAPI application, engines, CV training harness and tests" },
      { path: "backend/tests", purpose: "Golden fixtures, phase suites, security and integration tests" },
      { path: "backend/cv_training", purpose: "Dataset manifest, evaluation and YOLOX export harness" },
      { path: "frontend", purpose: "React 18 + Vite workspace" },
      { path: "docs", purpose: "Architecture, known limitations, roadmap and security notes" },
      { path: "scripts", purpose: "Database setup and dataset ingestion scripts" },
    ],
    entryPoints: [
      {
        path: "backend/tests/test_golden_fixtures_v3_2.py",
        role: "Pins the frozen recommendation engine's expected outputs",
        evidenceId: "ea-golden-tests",
      },
      {
        path: "docs/ARCHITECTURE.md",
        role: "System topology and the frozen V3.2.1 maths",
        evidenceId: "ea-arch",
      },
      {
        path: "docs/KNOWN_LIMITATIONS.md",
        role: "Declared engineering and data constraints",
        evidenceId: "ea-limits",
      },
      {
        path: "backend/requirements.txt",
        role: "Backend dependency list (NumPy, Pandas, SciPy, scikit-learn, OpenCV, PyAV)",
        evidenceId: "ea-requirements",
      },
    ],
    setup: [
      {
        command: "cp .env.example .env",
        description: "Create local configuration, then set JWT_SECRET and DATABASE_URL",
        status: "REVIEWED",
        note: "`.env.example` exists at the repository root at the pinned commit. Secrets must never be committed.",
      },
      {
        command: "pip install -r backend/requirements.txt",
        description: "Install backend dependencies",
        status: "REVIEWED",
      },
      {
        command: "DATABASE_URL=postgresql://... python scripts/setup_database.py",
        description: "Create the schema, apply migrations 002–018 and seed reference data",
        status: "REVIEWED",
      },
      {
        command: "uvicorn backend.api.main:app --port 8000",
        description: "Run the API",
        status: "REVIEWED",
      },
      {
        command: "cd frontend && npm install && npm run dev",
        description: "Run the Vite frontend on :5173 with /api proxied to :8000",
        status: "REVIEWED",
      },
    ],
    environment: [
      {
        name: "DATABASE_URL",
        purpose: "PostgreSQL 16 connection string",
        required: true,
        exampleValue: "postgresql://USER:PASSWORD@localhost:5432/eafc_intelligence",
      },
      {
        name: "JWT_SECRET",
        purpose: "Session token signing key",
        required: true,
        exampleValue: "<generate a local random value>",
      },
      {
        name: "GEMINI_API_KEY",
        purpose: "Optional free-tier AI coach provider",
        required: false,
        exampleValue: "<your own key, never committed>",
      },
      {
        name: "REDIS_URL",
        purpose: "Optional shared multi-worker rate limiting",
        required: false,
        exampleValue: "redis://localhost:6379/0",
      },
    ],
    testing: [
      {
        command:
          "pytest -p no:cacheprovider -q backend/tests/test_golden_fixtures_v3_2.py backend/tests/test_security.py",
        scope: "Golden recommendation fixtures and security regressions",
        status: "REVIEWED",
        note: "Documented command set; not executed during this audit.",
      },
      {
        command: "cd frontend && npx tsc --noEmit && npx vitest run --run",
        scope: "Frontend types and unit tests",
        status: "REVIEWED",
      },
    ],
    limitations: [
      "Requires PostgreSQL 16 and (optionally) Redis; setup was reviewed, not executed here.",
      "No trained `fc_detector.onnx` weights are bundled, so the DNN detector path is unavailable offline.",
      "Quantitative CV proxy metrics come from a calibrated synthetic geometry sequence, not human-annotated broadcast footage.",
      "The README declares one pre-existing test failure on databases lacking the FC27 staging schema.",
      "No licence file was confirmed at the pinned commit, so redistribution rights are unresolved.",
    ],
    firstTaskId: "task-eafc-identity-conflict",
    onboardingStatus: "REQUIRES_EXTERNAL_SERVICE",
    onboardingStatusDetail:
      "Documented commands and paths were read at the pinned commit. A clean setup needs PostgreSQL 16 and migration state that this audit did not provision, so setup is not claimed as verified.",
    sourceCoreCapsuleIds: [],
    evidenceIds: ["ea-golden-tests", "ea-arch", "ea-limits", "ea-requirements", "ea-readme"],
  },
];

export function getProjectHandoff(projectId: string): ProjectHandoff | null {
  return PROJECT_HANDOFFS.find((project) => project.projectId === projectId) ?? null;
}

export const PROJECT_HANDOFF_IDS = PROJECT_HANDOFFS.map((project) => project.projectId);
