/**
 * FRONTIER HANDOFF — ENGINEERING OWNERSHIP LEDGER
 *
 * Every record here is withheld. That is the point.
 *
 * The audit established that each project contains the files named below. It did
 * not establish who wrote them, who designed the approach, or how much of the
 * work was AI-assisted. Those answers must come from the candidate, and until
 * they do, lib/handoff/publicationPolicy.ts refuses to render any of these as a
 * personal claim.
 */

import { evaluateOwnershipPublication, isRenderableOwnership } from "./publicationPolicy";
import type { OwnershipRecord } from "./types";

const WITHHOLD = "Withheld: no candidate-authored statement and no approval on file.";

export const OWNERSHIP_RECORDS: OwnershipRecord[] = [
  {
    id: "own-racemind-strategy",
    projectId: "racemind",
    title: "Pit-window and undercut strategy surface",
    problem: "",
    responsibility: "",
    attribution: ["UNKNOWN"],
    candidateApproved: false,
    sourceEvidenceIds: ["rm-pitwindow", "rm-undercut", "rm-test-strategy"],
    limitations: [
      "The pinned repository description declares the software is AI-assisted. That is repository metadata, not a per-contribution disclosure.",
      "No upstream test imports `backend/strategy/undercut.py`, so test existence cannot support authorship here.",
    ],
    verificationState: "COMMIT_SUPPORTED",
    publicationState: "AWAITING_REVIEW",
    withholdingReason: WITHHOLD,
  },
  {
    id: "own-racemind-telemetry",
    projectId: "racemind",
    title: "UDP telemetry transport and packet-routing boundary",
    problem: "",
    responsibility: "",
    attribution: ["UNKNOWN"],
    candidateApproved: false,
    sourceEvidenceIds: ["rm-udp", "rm-router", "rm-replay"],
    limitations: [
      "The transport is real; per-year byte decoding is an explicit stub. A record must not imply live game decoding.",
    ],
    verificationState: "COMMIT_SUPPORTED",
    publicationState: "AWAITING_REVIEW",
    withholdingReason: WITHHOLD,
  },
  {
    id: "own-sentinel-detection",
    projectId: "sentinel",
    title: "Deterministic identity detection rules and event contract",
    problem: "",
    responsibility: "",
    attribution: ["UNKNOWN"],
    candidateApproved: false,
    sourceEvidenceIds: ["sn-rules", "sn-event-contract", "sn-risk"],
    limitations: [
      "Rules are evaluated on synthetic fixtures; the repository reports a documented negative result on real red-team data.",
    ],
    verificationState: "COMMIT_SUPPORTED",
    publicationState: "AWAITING_REVIEW",
    withholdingReason: WITHHOLD,
  },
  {
    id: "own-eafc-engine",
    projectId: "ea-fc",
    title: "Frozen V3.2.1 player suitability engine",
    problem: "",
    responsibility: "",
    attribution: ["UNKNOWN"],
    candidateApproved: false,
    sourceEvidenceIds: ["ea-golden-tests", "ea-arch", "ea-limits"],
    limitations: [
      "Golden fixtures prove the engine's outputs are pinned; they do not prove who authored the scoring weights.",
    ],
    verificationState: "TEST_SUPPORTED",
    publicationState: "AWAITING_REVIEW",
    withholdingReason: WITHHOLD,
  },
  {
    id: "own-portfolio-sourcecore",
    projectId: "portfolio",
    title: "SourceCore pinned-source execution vault",
    problem: "",
    responsibility: "",
    attribution: ["UNKNOWN"],
    candidateApproved: false,
    sourceEvidenceIds: ["pf-sourcecore-arch", "pf-sourcecore-report", "pf-sourcecore-tests"],
    limitations: [
      "Conformance tests prove the browser runtime matches native CPython for two modules. They prove nothing about personal authorship.",
      "Development tooling used to build this feature has not been disclosed by the candidate.",
    ],
    verificationState: "TEST_SUPPORTED",
    publicationState: "AWAITING_REVIEW",
    withholdingReason: WITHHOLD,
  },
];

export function getOwnershipRecord(id: string): OwnershipRecord | null {
  return OWNERSHIP_RECORDS.find((record) => record.id === id) ?? null;
}

/** The only records the public ledger may render as claims. */
export function getPublishedOwnershipRecords(): OwnershipRecord[] {
  return OWNERSHIP_RECORDS.filter(isRenderableOwnership);
}

/** Records that exist but are not published, with the reason each is blocked. */
export function getWithheldOwnershipRecords(): {
  record: OwnershipRecord;
  reasons: string[];
}[] {
  return OWNERSHIP_RECORDS.filter((record) => !isRenderableOwnership(record)).map((record) => ({
    record,
    reasons: evaluateOwnershipPublication(record).reasons,
  }));
}

export interface OwnershipSummary {
  total: number;
  published: number;
  withheld: number;
  awaitingCandidateStatement: number;
  byProject: Record<string, { total: number; published: number }>;
}

export function summariseOwnership(): OwnershipSummary {
  const byProject: Record<string, { total: number; published: number }> = {};

  for (const record of OWNERSHIP_RECORDS) {
    const bucket = (byProject[record.projectId] ??= { total: 0, published: 0 });
    bucket.total += 1;
    if (isRenderableOwnership(record)) bucket.published += 1;
  }

  return {
    total: OWNERSHIP_RECORDS.length,
    published: getPublishedOwnershipRecords().length,
    withheld: getWithheldOwnershipRecords().length,
    awaitingCandidateStatement: OWNERSHIP_RECORDS.filter((record) => !record.responsibility.trim()).length,
    byProject,
  };
}
