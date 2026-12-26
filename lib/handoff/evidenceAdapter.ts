/**
 * FRONTIER HANDOFF — EVIDENCE ADAPTER
 *
 * One registry of revision-pinned references, reused by onboarding, decisions,
 * reviews and tasks. The adapter deliberately does not "resolve" anything at
 * runtime: resolution happened during the audit, and the recorded commit is the
 * result. A reference without a commit or path cannot be constructed.
 */

import { candidateReactors, sourceCapsules } from "@/lib/sourcecore/capsuleRegistry";
import type { HandoffEvidenceRef, HandoffProjectId } from "./types";

export const AUDITED_PORTFOLIO_COMMIT = "d943caf7e3ef61d6ea60541c499bcb5625cc2fc9";
/** SourceCore was built on the local branch and is not on the audited remote commit yet. */
export const LOCAL_PORTFOLIO_COMMIT = "0089d6400bbb6865fd711a1a97c0a9ec27dc4783";

export const HANDOFF_REPOSITORIES = {
  racemind: {
    name: "RaceMind AI",
    url: "https://github.com/T-Bone47/RaceMind-AI",
    commit: "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d",
  },
  sentinel: {
    name: "Sentinel AI",
    url: "https://github.com/T-Bone47/Sentinel-AI",
    commit: "da9583bf6c731903a77b44c84c7868c701bdccea",
  },
  "ea-fc": {
    name: "EA FC Intelligence",
    url: "https://github.com/T-Bone47/EA_FC_INTELLIGENCE",
    commit: "0ab8cfebf00570f78b5829c6a64c873075bb8849",
  },
  portfolio: {
    name: "ASISH — The Engineering Frontier",
    url: "https://github.com/T-Bone47/Minecraft-folio",
    commit: AUDITED_PORTFOLIO_COMMIT,
  },
} as const;

function ref(
  id: string,
  projectId: HandoffProjectId | "portfolio",
  kind: HandoffEvidenceRef["kind"],
  label: string,
  path?: string,
  note?: string
): HandoffEvidenceRef {
  const repo = HANDOFF_REPOSITORIES[projectId];
  return { id, projectId, kind, label, repository: repo.url, commit: repo.commit, path, note };
}

function localRef(
  id: string,
  kind: HandoffEvidenceRef["kind"],
  label: string,
  path: string,
  note: string
): HandoffEvidenceRef {
  const repo = HANDOFF_REPOSITORIES.portfolio;
  return {
    id,
    projectId: "portfolio",
    kind,
    label,
    repository: repo.url,
    commit: LOCAL_PORTFOLIO_COMMIT,
    path,
    note,
    localOnly: true,
  };
}

export const HANDOFF_EVIDENCE: HandoffEvidenceRef[] = [
  // RaceMind AI — every path below was confirmed to resolve at the pinned commit.
  ref("rm-undercut", "racemind", "SOURCE_PATH", "Undercut evaluation module", "backend/strategy/undercut.py"),
  ref("rm-pitwindow", "racemind", "SOURCE_PATH", "Pit-window decision module", "backend/strategy/pit_window.py"),
  ref("rm-tyre", "racemind", "SOURCE_PATH", "Tyre modelling module", "backend/strategy/tyre.py"),
  ref("rm-udp", "racemind", "SOURCE_PATH", "Asyncio UDP telemetry listener", "backend/telemetry/udp_listener.py"),
  ref("rm-router", "racemind", "SOURCE_PATH", "Packet router with registered decoding stubs", "backend/telemetry/packet_router.py"),
  ref("rm-replay", "racemind", "SOURCE_PATH", "Telemetry replay provider", "backend/telemetry/replay.py"),
  ref("rm-api", "racemind", "SOURCE_PATH", "FastAPI application entry point", "backend/api/main.py"),
  ref("rm-test-strategy", "racemind", "TEST_PATH", "Upstream strategy test suite", "backend/tests/test_strategy_engine.py"),
  ref("rm-backend-readme", "racemind", "DOC_PATH", "Backend README, including setup and architecture-only sections", "backend/README.md"),
  ref("rm-docs-arch", "racemind", "DOC_PATH", "Repository architecture notes", "docs/ARCHITECTURE.md"),
  ref("rm-pyproject", "racemind", "DOC_PATH", "Backend dependency and tool configuration", "backend/pyproject.toml"),

  // Sentinel AI
  ref("sn-risk", "sentinel", "SOURCE_PATH", "Risk intelligence service", "sentinel-ai-backend/app/services/risk_intelligence.py"),
  ref("sn-evidence", "sentinel", "SOURCE_PATH", "Evidence intelligence service", "sentinel-ai-backend/app/services/evidence_intelligence.py"),
  ref("sn-rules", "sentinel", "SOURCE_PATH", "Deterministic detection rules", "sentinel-ai-backend/app/detections/rules.py"),
  ref("sn-main", "sentinel", "SOURCE_PATH", "FastAPI application entry point", "sentinel-ai-backend/app/main.py"),
  ref("sn-event-contract", "sentinel", "DOC_PATH", "Immutable security-event contract", "docs/EVENT_CONTRACT.md"),
  ref("sn-progress", "sentinel", "DOC_PATH", "Gate-by-gate progress and test counts", "docs/PROGRESS.md"),
  ref("sn-pyproject", "sentinel", "DOC_PATH", "Backend dependency configuration", "sentinel-ai-backend/pyproject.toml"),

  // EA FC Intelligence
  ref("ea-golden-tests", "ea-fc", "TEST_PATH", "Frozen V3.2.1 golden fixture tests", "backend/tests/test_golden_fixtures_v3_2.py"),
  ref("ea-arch", "ea-fc", "DOC_PATH", "Architecture documentation", "docs/ARCHITECTURE.md"),
  ref("ea-limits", "ea-fc", "DOC_PATH", "Declared limitations", "docs/KNOWN_LIMITATIONS.md"),
  ref("ea-requirements", "ea-fc", "DOC_PATH", "Backend dependency list", "backend/requirements.txt"),
  ref("ea-readme", "ea-fc", "DOC_PATH", "Implemented / experimental / planned capability table", "README.md"),

  // This portfolio
  localRef("pf-sourcecore-arch", "DOC_PATH", "SourceCore architecture", "docs/SOURCECORE_ARCHITECTURE.md", "Local commit 0089d64; not pushed, so no public URL exists."),
  localRef("pf-sourcecore-report", "DOC_PATH", "SourceCore implementation report", "docs/SOURCECORE_IMPLEMENTATION_REPORT.md", "Local commit 0089d64; not pushed, so no public URL exists."),
  localRef("pf-sourcecore-tests", "PORTFOLIO_TEST", "SourceCore conformance tests", "tests/sourcecore.test.ts", "Local commit 0089d64; not pushed, so no public URL exists."),
  ref("pf-mission-compiler", "portfolio", "SOURCE_PATH", "RoleForge mission compiler", "lib/roleforge/missionCompiler.ts"),
  ref("pf-roleforge-tests", "portfolio", "PORTFOLIO_TEST", "RoleForge mission compiler tests", "tests/roleforge.test.ts"),
  ref("pf-dossier", "portfolio", "SOURCE_PATH", "Hiring dossier data", "lib/dossier/dossierData.ts"),
  ref("pf-dossier-tests", "portfolio", "PORTFOLIO_TEST", "Hiring dossier tests", "tests/dossier.test.ts"),
  ref("pf-handoff-policy", "portfolio", "SOURCE_PATH", "Handoff publication policy", "lib/handoff/publicationPolicy.ts"),
  ref("pf-handoff-tests", "portfolio", "PORTFOLIO_TEST", "Handoff registry validation tests", "tests/handoff.test.ts"),
];

const EVIDENCE_BY_ID = new Map(HANDOFF_EVIDENCE.map((item) => [item.id, item]));

export function getEvidenceRef(id: string): HandoffEvidenceRef | null {
  return EVIDENCE_BY_ID.get(id) ?? null;
}

export function getEvidenceForProject(projectId: HandoffProjectId | "portfolio"): HandoffEvidenceRef[] {
  return HANDOFF_EVIDENCE.filter((item) => item.projectId === projectId);
}

/** A GitHub permalink that cannot silently drift to a newer revision. */
export function evidencePermalink(evidence: HandoffEvidenceRef): string {
  if (!evidence.path) return `${evidence.repository}/commit/${evidence.commit}`;
  return `${evidence.repository}/blob/${evidence.commit}/${evidence.path}`;
}

/**
 * What a page should link to, or null when the artefact only exists on an unpushed
 * local commit. Rendering a link there would 404 for every visitor.
 */
export function evidenceHref(evidence: HandoffEvidenceRef): string | null {
  return evidence.localOnly ? null : evidencePermalink(evidence);
}

export function missingEvidenceIds(ids: string[]): string[] {
  return ids.filter((id) => !EVIDENCE_BY_ID.has(id));
}

export interface ExecutableCapsuleLink {
  capsuleId: string;
  title: string;
  commit: string;
  paths: string[];
  href: string;
}

/** Only capsules that really execute in the browser are exposed as executable. */
export function executableCapsulesFor(projectId: HandoffProjectId): ExecutableCapsuleLink[] {
  return sourceCapsules
    .filter((capsule) => capsule.projectId === projectId)
    .map((capsule) => ({
      capsuleId: capsule.id,
      title: capsule.title,
      commit: capsule.sourceCommit,
      paths: capsule.sourcePaths,
      href: `/sourcecore/${capsule.id}`,
    }));
}

export function sourceOnlyReactorsFor(projectId: HandoffProjectId) {
  return candidateReactors.filter((reactor) => reactor.projectId === projectId);
}
