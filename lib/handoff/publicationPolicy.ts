/**
 * FRONTIER HANDOFF — PUBLICATION POLICY
 *
 * The rule this module enforces is simple and non-negotiable:
 *
 *   Existence of code is not evidence of authorship.
 *
 * A repository can prove that a file exists, that a test exists, and that a
 * commit is real. It cannot prove who decided what, who wrote which line, or
 * which parts were produced with AI assistance. Those are personal claims and
 * they require the candidate's own statement plus explicit approval.
 */

import type {
  AttributionKind,
  EngineeringReviewCase,
  FeedbackRecord,
  OwnershipRecord,
  PublicationState,
  WalkthroughRecord,
} from "./types";

export const PUBLICATION_STATE_MEANINGS: Record<PublicationState, string> = {
  DRAFT: "The candidate is still writing this record. Never rendered.",
  AWAITING_REVIEW: "Written material exists but the candidate has not approved it. Never rendered as a claim.",
  APPROVED: "The candidate approved the wording. Not yet surfaced in the public experience.",
  PUBLISHED: "Approved and surfaced publicly.",
  ARCHIVED: "Previously published and withdrawn. Retained for history, never rendered.",
};

export const ATTRIBUTION_MEANINGS: Record<AttributionKind, string> = {
  CANDIDATE_AUTHORED: "The candidate states they wrote this code.",
  CANDIDATE_DESIGNED: "The candidate states they designed the approach, regardless of who typed it.",
  AI_ASSISTED: "The candidate states an AI tool contributed to this work. Disclosure is expected, not penalised.",
  CANDIDATE_REVIEWED: "The candidate states they reviewed generated or contributed code and made a judgement on it.",
  CANDIDATE_VALIDATED: "The candidate states they executed or verified the behaviour.",
  COLLABORATIVE: "Another person contributed. Requires the collaborator's consent to name them.",
  THIRD_PARTY: "Vendored, generated, or externally sourced. Not the candidate's work.",
  UNKNOWN: "Authorship has not been established. The default, and the honest answer for most repository contents.",
};

export const OWNERSHIP_VERIFICATION_MEANINGS = {
  SELF_REPORTED: "Only the candidate's own account supports this record.",
  COMMIT_SUPPORTED: "A commit at the pinned revision contains related code. This does not establish authorship.",
  PULL_REQUEST_SUPPORTED: "A pull request references the change. Review comments are not proof of independent authorship.",
  TEST_SUPPORTED: "A test exercises the behaviour. It proves behaviour, not who wrote it.",
  CANDIDATE_EXPLAINED: "The candidate has explained the work in their own words.",
  COLLABORATOR_CONFIRMED: "A named collaborator confirmed the attribution, with consent.",
  UNVERIFIED: "Nothing beyond file existence has been established.",
} as const;

export interface PublicationDecision {
  publishable: boolean;
  reasons: string[];
}

export function evaluateOwnershipPublication(record: OwnershipRecord): PublicationDecision {
  const reasons: string[] = [];

  if (record.publicationState !== "PUBLISHED") {
    reasons.push(`publication state is ${record.publicationState}`);
  }
  if (!record.candidateApproved) {
    reasons.push("candidate approval is missing");
  }
  if (!record.responsibility.trim()) {
    reasons.push("no candidate-authored responsibility statement");
  }
  if (!record.problem.trim()) {
    reasons.push("no candidate-authored problem statement");
  }
  if (record.attribution.length === 0) {
    reasons.push("no attribution classification");
  }
  if (record.attribution.includes("UNKNOWN")) {
    reasons.push("attribution is still UNKNOWN, so no authorship may be claimed");
  }
  if (record.sourceEvidenceIds.length === 0) {
    reasons.push("no revision-pinned evidence");
  }

  return { publishable: reasons.length === 0, reasons };
}

export function evaluateReviewCasePublication(record: EngineeringReviewCase): PublicationDecision {
  const reasons: string[] = [];

  if (record.publicationState === "DRAFT" || record.publicationState === "ARCHIVED") {
    reasons.push(`publication state is ${record.publicationState}`);
  }
  if (record.caseType === "VERIFIED_HISTORICAL") {
    if (!record.beforeCommit || !record.afterCommit) {
      reasons.push("verified historical case is missing a resolvable before/after commit");
    }
    if (record.testEvidenceIds.length === 0) {
      reasons.push("verified historical case cites no test evidence");
    }
  }
  if (!record.findings.length || !record.correctiveApproach.trim()) {
    reasons.push("case lacks findings or a corrective approach");
  }
  if (record.caseType === "EDUCATIONAL_EXERCISE" && !record.provenanceNote.trim()) {
    reasons.push("educational case must explain its provenance");
  }

  return { publishable: reasons.length === 0, reasons };
}

export function evaluateWalkthroughPublication(record: WalkthroughRecord): PublicationDecision {
  const reasons: string[] = [];

  if (record.status !== "PUBLISHED") {
    reasons.push(`recording status is ${record.status}`);
  }
  if (!record.videoUrl) {
    reasons.push("no video asset supplied by the candidate");
  }
  if (!record.captionsAvailable) {
    reasons.push("no captions supplied or approved");
  }
  if (!record.transcript) {
    reasons.push("no transcript supplied or approved");
  }
  if (!record.recordedOn || !record.auditedCommit) {
    reasons.push("recording is not tied to a date and audited revision");
  }

  return { publishable: reasons.length === 0, reasons };
}

export function evaluateFeedbackPublication(record: FeedbackRecord): PublicationDecision {
  const reasons: string[] = [];

  if (!record.publicationConsent) reasons.push("no consent to publish");
  if (record.publicationState !== "PUBLISHED") reasons.push(`publication state is ${record.publicationState}`);
  if (record.anonymisedContext.trim().length < 8) reasons.push("context is not meaningfully anonymised");
  if (!record.response.trim() || !record.outcome.trim()) reasons.push("no response or outcome recorded");

  return { publishable: reasons.length === 0, reasons };
}

/** The single source of truth the UI uses before rendering a personal claim. */
export function isRenderableOwnership(record: OwnershipRecord): boolean {
  return evaluateOwnershipPublication(record).publishable;
}

/**
 * The candidate authoring template. These are questions, not content: the
 * portfolio ships the questionnaire and refuses to answer it on the candidate's
 * behalf.
 */
export const OWNERSHIP_AUTHORING_QUESTIONS = [
  "What problem were you trying to solve, in your own words?",
  "What were you personally responsible for, and what were you not responsible for?",
  "Which alternatives did you consider before choosing this approach?",
  "What did AI development tools contribute, and which parts did you write or rewrite?",
  "Which generated or contributed changes did you review, and what did you change as a result?",
  "What defects did you find, and how did you reproduce them?",
  "How did you validate the final implementation, and what did you not validate?",
  "What would you improve today, and what would you do differently?",
] as const;

export const DECISION_AUTHORING_QUESTIONS = [
  "What forced a decision here, and what would have happened if you had done nothing?",
  "Which options did you seriously consider, including the one you rejected?",
  "What constraints were real (time, hardware, data access, team) rather than assumed?",
  "Which consequences did you observe after shipping, including negative ones?",
  "What would make you revisit this decision?",
] as const;

export const REVIEW_AUTHORING_QUESTIONS = [
  "What initially looked correct about this change?",
  "What made you investigate further?",
  "Which requirement or invariant was actually violated?",
  "How did you reproduce the failure?",
  "Why was the first proposed fix insufficient?",
  "How did you verify the correction?",
  "What would prevent this class of defect from recurring?",
] as const;
