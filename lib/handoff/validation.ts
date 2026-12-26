/**
 * FRONTIER HANDOFF — CONTENT VALIDATION
 *
 * Runs in tests and at module load in development. A registry that would publish
 * an unapproved personal claim, a broken source link, or an unverified commit is
 * a content defect, not a cosmetic one, so it fails loudly.
 */

import { DECISION_RECORDS, getSelectedAlternative } from "./decisionRegistry";
import { HANDOFF_EVIDENCE, HANDOFF_REPOSITORIES, getEvidenceRef, missingEvidenceIds } from "./evidenceAdapter";
import { FEEDBACK_RECORDS } from "./feedbackRegistry";
import { OWNERSHIP_RECORDS } from "./ownershipRegistry";
import { PROJECT_HANDOFFS } from "./projectHandoffRegistry";
import { evaluateFeedbackPublication, evaluateOwnershipPublication, evaluateReviewCasePublication, evaluateWalkthroughPublication } from "./publicationPolicy";
import { REVIEW_CASES } from "./reviewCaseRegistry";
import { ENGINEERING_TASKS } from "./taskRegistry";
import { WALKTHROUGHS } from "./walkthroughRegistry";
import type { HandoffProjectId } from "./types";

export interface HandoffContentProblem {
  scope: string;
  id: string;
  message: string;
}

const FULL_SHA = /^[0-9a-f]{40}$/;
const PROJECT_IDS = new Set<string>(PROJECT_HANDOFFS.map((project) => project.projectId));
const SECRET_SHAPED = /^(sk-[A-Za-z0-9]|AIza[0-9A-Za-z_-]|ghp_[A-Za-z0-9]|xox[baprs]-)/;

function duplicates(ids: string[]): string[] {
  const seen = new Set<string>();
  const repeated = new Set<string>();
  for (const id of ids) {
    if (seen.has(id)) repeated.add(id);
    seen.add(id);
  }
  return [...repeated];
}

export function validateHandoffContent(): HandoffContentProblem[] {
  const problems: HandoffContentProblem[] = [];
  const add = (scope: string, id: string, message: string) => problems.push({ scope, id, message });

  // ---------------------------------------------------------------- evidence
  for (const id of duplicates(HANDOFF_EVIDENCE.map((item) => item.id))) {
    add("evidence", id, "duplicate evidence id");
  }
  for (const evidence of HANDOFF_EVIDENCE) {
    if (!evidence.repository.startsWith("https://github.com/T-Bone47/")) {
      add("evidence", evidence.id, `non-canonical repository ${evidence.repository}`);
    }
    if (!FULL_SHA.test(evidence.commit)) {
      add("evidence", evidence.id, "commit is not a full 40-character SHA");
    }
    if (evidence.kind !== "GIT_COMMIT" && !evidence.path) {
      add("evidence", evidence.id, "path evidence has no path");
    }
  }

  // ------------------------------------------------------------- handovers
  for (const project of PROJECT_HANDOFFS) {
    const repo = HANDOFF_REPOSITORIES[project.projectId];
    if (project.repository !== repo.url) add("handover", project.projectId, "repository differs from canonical registry");
    if (project.auditedCommit !== repo.commit) add("handover", project.projectId, "audited commit differs from canonical registry");
    if (!FULL_SHA.test(project.auditedCommit)) add("handover", project.projectId, "audited commit is not a full SHA");
    if (project.onboardingStatus === "CLEAN_SETUP_VERIFIED") {
      const allReviewed = project.setup.every((step) => step.status === "REVIEWED");
      if (!allReviewed) add("handover", project.projectId, "CLEAN_SETUP_VERIFIED requires every setup step to be REVIEWED");
    }
    for (const step of project.setup) {
      if (step.status === "BLOCKED" && !step.note) {
        add("handover", project.projectId, `blocked command has no explanation: ${step.command}`);
      }
    }
    for (const variable of project.environment) {
      if (SECRET_SHAPED.test(variable.exampleValue)) {
        add("handover", project.projectId, `environment example for ${variable.name} looks like a real secret`);
      }
    }
    if (!project.limitations.length) add("handover", project.projectId, "no limitations disclosed");
    if (project.onboardingStatusDetail.trim().length < 20) {
      add("handover", project.projectId, "onboarding status needs an honest explanatory detail");
    }
    for (const entry of project.entryPoints) {
      const evidence = getEvidenceRef(entry.evidenceId);
      if (!evidence) {
        add("handover", project.projectId, `entry point ${entry.path} cites unknown evidence ${entry.evidenceId}`);
        continue;
      }
      if (evidence.path !== entry.path) {
        add("handover", project.projectId, `entry point ${entry.path} cites evidence for ${evidence.path}`);
      }
      if (evidence.projectId !== project.projectId) {
        add("handover", project.projectId, `entry point ${entry.path} cites evidence from another project`);
      }
    }
    for (const id of missingEvidenceIds(project.evidenceIds)) {
      add("handover", project.projectId, `unknown evidence id ${id}`);
    }
    const firstTask = ENGINEERING_TASKS.find((task) => task.id === project.firstTaskId);
    if (!firstTask) add("handover", project.projectId, `first task ${project.firstTaskId} does not exist`);
    else if (firstTask.projectId !== project.projectId) {
      add("handover", project.projectId, "first task belongs to a different project");
    }
  }

  // -------------------------------------------------------------- ownership
  for (const id of duplicates(OWNERSHIP_RECORDS.map((record) => record.id))) {
    add("ownership", id, "duplicate ownership id");
  }
  for (const record of OWNERSHIP_RECORDS) {
    for (const id of missingEvidenceIds(record.sourceEvidenceIds)) {
      add("ownership", record.id, `unknown evidence id ${id}`);
    }
    for (const evidenceId of record.sourceEvidenceIds) {
      const evidence = getEvidenceRef(evidenceId);
      if (evidence && record.projectId !== "portfolio" && evidence.projectId !== record.projectId) {
        add("ownership", record.id, `evidence ${evidenceId} belongs to ${evidence.projectId}`);
      }
    }
    const decision = evaluateOwnershipPublication(record);
    if (record.publicationState === "PUBLISHED" && !decision.publishable) {
      add("ownership", record.id, `published but not renderable: ${decision.reasons.join("; ")}`);
    }
    if (record.publicationState === "APPROVED" && !record.candidateApproved) {
      add("ownership", record.id, "APPROVED without candidate approval");
    }
    if (!record.attribution.length) add("ownership", record.id, "no attribution classification");
    if (!record.withholdingReason.trim()) add("ownership", record.id, "withheld record must explain why");
  }

  // --------------------------------------------------------------- decisions
  for (const id of duplicates(DECISION_RECORDS.map((record) => record.id))) {
    add("decision", id, "duplicate decision id");
  }
  for (const record of DECISION_RECORDS) {
    if (record.alternatives.length < 2) add("decision", record.id, "fewer than two alternatives");
    const selected = getSelectedAlternative(record);
    if (!selected) add("decision", record.id, `selected alternative ${record.selectedAlternativeId} does not exist`);
    if (record.alternatives.length && !record.alternatives.some((alt) => alt.id === record.selectedAlternativeId)) {
      add("decision", record.id, "selected alternative is not among the alternatives");
    }
    for (const id of missingEvidenceIds(record.evidenceIds)) {
      add("decision", record.id, `unknown evidence id ${id}`);
    }
    for (const alternative of record.alternatives) {
      for (const id of missingEvidenceIds(alternative.evidenceIds)) {
        add("decision", record.id, `alternative ${alternative.id} cites unknown evidence ${id}`);
      }
    }
    if (record.rationaleProvenance === "CANDIDATE_STATEMENT" && !record.candidateApproved) {
      add("decision", record.id, "candidate statement is not approved");
    }
    if (!record.reconsiderationConditions.length) {
      add("decision", record.id, "no reconsideration conditions");
    }
  }

  // ----------------------------------------------------------------- reviews
  for (const id of duplicates(REVIEW_CASES.map((record) => record.id))) {
    add("review", id, "duplicate review id");
  }
  for (const record of REVIEW_CASES) {
    if (!record.findings.length) add("review", record.id, "case has no findings");
    if (!record.sourcePaths.length) add("review", record.id, "case cites no source paths");
    if (record.before.sourcePath !== record.sourcePaths[0] && !record.sourcePaths.includes(record.before.sourcePath)) {
      add("review", record.id, "before excerpt path is not in sourcePaths");
    }
    for (const id of missingEvidenceIds([record.before.evidenceId, record.after.evidenceId, ...record.testEvidenceIds])) {
      add("review", record.id, `unknown evidence id ${id}`);
    }
    if (record.caseType === "VERIFIED_HISTORICAL") {
      if (!record.beforeCommit || !record.afterCommit) add("review", record.id, "historical case lacks a commit pair");
      if (!record.testEvidenceIds.length) add("review", record.id, "historical case has no test evidence");
    }
    if (record.caseType === "EDUCATIONAL_EXERCISE" && !record.provenanceNote.trim()) {
      add("review", record.id, "educational case must state its provenance");
    }
    for (const excerpt of [record.before, record.after]) {
      if (!excerpt.code.trim()) add("review", record.id, `empty ${excerpt.label}`);
    }
    if (!evaluateReviewCasePublication(record).publishable) {
      add("review", record.id, "case is not publishable under policy");
    }
  }

  // ------------------------------------------------------------ walkthroughs
  for (const id of duplicates(WALKTHROUGHS.map((record) => record.id))) {
    add("walkthrough", id, "duplicate walkthrough id");
  }
  for (const record of WALKTHROUGHS) {
    if (record.status !== "PUBLISHED" && record.videoUrl) {
      add("walkthrough", record.id, "unpublished recording must not expose a video asset");
    }
    if (record.status === "PUBLISHED" && !evaluateWalkthroughPublication(record).publishable) {
      add("walkthrough", record.id, `published but incomplete: ${evaluateWalkthroughPublication(record).reasons.join("; ")}`);
    }
    if (!record.chapters.length) add("walkthrough", record.id, "no chapter outline");
  }

  // -------------------------------------------------------------- task board
  for (const id of duplicates(ENGINEERING_TASKS.map((task) => task.id))) {
    add("task", id, "duplicate task id");
  }
  for (const task of ENGINEERING_TASKS) {
    const project = PROJECT_HANDOFFS.find((item) => item.projectId === task.projectId);
    if (!project) {
      add("task", task.id, `unknown project ${task.projectId}`);
      continue;
    }
    if (!task.acceptanceCriteria.length) add("task", task.id, "no acceptance criteria");
    if (task.status === "PROPOSED" && task.issueUrl) {
      add("task", task.id, "a proposed exercise must not claim an issue URL");
    }
    if (task.proposedBy === "GITHUB_ISSUE") {
      if (!task.issueUrl) add("task", task.id, "GitHub-derived task has no issue URL");
      else if (!task.issueUrl.startsWith(project.repository)) {
        add("task", task.id, "issue URL is outside the project repository");
      }
    }
    for (const id of missingEvidenceIds(task.evidenceIds)) {
      add("task", task.id, `unknown evidence id ${id}`);
    }
  }

  // ------------------------------------------------------------------ feedback
  for (const record of FEEDBACK_RECORDS) {
    if (record.publicationState === "PUBLISHED" && !evaluateFeedbackPublication(record).publishable) {
      add("feedback", record.id, "feedback is published without consent or enough context");
    }
  }

  return problems;
}

export function assertHandoffContentIntegrity(): void {
  const problems = validateHandoffContent();
  if (problems.length) {
    throw new Error(
      `FRONTIER HANDOFF content validation failed (${problems.length}):\n` +
        problems.map((problem) => `  - [${problem.scope}:${problem.id}] ${problem.message}`).join("\n")
    );
  }
}

export interface HandoffRegistryHealth {
  projects: number;
  ownershipPublished: number;
  ownershipWithheld: number;
  decisions: number;
  reviewCases: number;
  recordedWalkthroughs: number;
  proposedTasks: number;
  feedbackRecords: number;
  evidenceRefs: number;
  problems: HandoffContentProblem[];
}

export function getHandoffRegistryHealth(): HandoffRegistryHealth {
  const published = OWNERSHIP_RECORDS.filter((record) => evaluateOwnershipPublication(record).publishable).length;
  return {
    projects: PROJECT_HANDOFFS.length,
    ownershipPublished: published,
    ownershipWithheld: OWNERSHIP_RECORDS.length - published,
    decisions: DECISION_RECORDS.length,
    reviewCases: REVIEW_CASES.length,
    recordedWalkthroughs: WALKTHROUGHS.filter((record) => record.status === "PUBLISHED").length,
    proposedTasks: ENGINEERING_TASKS.length,
    feedbackRecords: FEEDBACK_RECORDS.length,
    evidenceRefs: HANDOFF_EVIDENCE.length,
    problems: validateHandoffContent(),
  };
}

export type { HandoffProjectId };
