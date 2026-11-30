import type { MultiverseProjectId } from "@/lib/multiverse/projectTypes";
import { sourceCapsules } from "./capsuleRegistry";
import type { SourceCapsuleManifest } from "./types";

/**
 * SourceCore → existing portfolio features.
 *
 * The claim is deliberately narrow: a capsule is *evidence for one module*, not
 * for every technology in its parent repository. RoleForge and the Multiverse
 * consume that narrow claim instead of inheriting whole-repository credit.
 */
export interface CapsuleEvidenceLink {
  capsuleId: string;
  projectId: MultiverseProjectId;
  /** Skills this specific module genuinely exercises. */
  demonstratedSkills: string[];
  /** Repository-level claims this capsule must NOT be used to support. */
  notDemonstrated: string[];
  rolePathways: Array<
    "software-engineering" | "ai-ml" | "motorsport" | "full-stack"
  >;
}

export const capsuleEvidenceLinks: CapsuleEvidenceLink[] = [
  {
    capsuleId: "racemind-undercut",
    projectId: "racemind",
    demonstratedSkills: [
      "Deterministic numerical strategy logic in Python",
      "Pit-window modelling and margin analysis",
      "Input contracts with immutable dataclasses",
    ],
    notDemonstrated: [
      "UDP telemetry ingestion",
      "Full RaceMind backend or database layer",
      "Frontend dashboard engineering",
    ],
    rolePathways: ["motorsport", "software-engineering"],
  },
  {
    capsuleId: "livef1-dedup",
    projectId: "live-f1",
    demonstratedSkills: [
      "Deterministic event identity construction",
      "LRU-bounded cache semantics and eviction behaviour",
      "Idempotent stream processing primitives",
    ],
    notDemonstrated: [
      "Multi-provider ingestion and failover",
      "API surface, persistence or database migrations",
      "Backtesting over real event volumes",
    ],
    rolePathways: ["software-engineering", "full-stack"],
  },
];

export function capsulesForProject(projectId: string): SourceCapsuleManifest[] {
  return sourceCapsules.filter((capsule) => capsule.projectId === projectId);
}

export function evidenceLinkFor(capsuleId: string): CapsuleEvidenceLink | null {
  return capsuleEvidenceLinks.find((link) => link.capsuleId === capsuleId) ?? null;
}

export const SOURCECORE_ROUTE = "/sourcecore";

export function capsuleHref(capsuleId: string): string {
  return `${SOURCECORE_ROUTE}/${capsuleId}`;
}
