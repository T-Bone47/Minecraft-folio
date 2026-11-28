import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { DECISION_RECORDS, getSelectedAlternative } from "../lib/handoff/decisionRegistry";
import {
  HANDOFF_EVIDENCE,
  HANDOFF_REPOSITORIES,
  evidenceHref,
  evidencePermalink,
  executableCapsulesFor,
  getEvidenceRef,
  missingEvidenceIds,
  sourceOnlyReactorsFor,
} from "../lib/handoff/evidenceAdapter";
import { FEEDBACK_RECORDS, getPublishedFeedback } from "../lib/handoff/feedbackRegistry";
import { OWNERSHIP_RECORDS, getPublishedOwnershipRecords, getWithheldOwnershipRecords, summariseOwnership } from "../lib/handoff/ownershipRegistry";
import { PROJECT_HANDOFFS, getProjectHandoff } from "../lib/handoff/projectHandoffRegistry";
import {
  evaluateFeedbackPublication,
  evaluateOwnershipPublication,
  evaluateReviewCasePublication,
  evaluateWalkthroughPublication,
  isRenderableOwnership,
  OWNERSHIP_AUTHORING_QUESTIONS,
} from "../lib/handoff/publicationPolicy";
import { REVIEW_CASES } from "../lib/handoff/reviewCaseRegistry";
import { ENGINEERING_TASKS, getEngineeringTask } from "../lib/handoff/taskRegistry";
import { buildTechnicalQuestion, QUESTION_DELIVERY_NOTICE, validateQuestionInput } from "../lib/handoff/questionBuilder";
import { validateHandoffContent } from "../lib/handoff/validation";
import { WALKTHROUGHS } from "../lib/handoff/walkthroughRegistry";
import type { OwnershipRecord } from "../lib/handoff/types";

const FULL_SHA = /^[0-9a-f]{40}$/;

describe("Frontier Handoff — registry integrity", () => {
  it("passes its own content validation with zero problems", () => {
    assert.deepEqual(validateHandoffContent(), []);
  });

  it("pins every project to a canonical repository and a full commit SHA", () => {
    for (const project of PROJECT_HANDOFFS) {
      const canonical = HANDOFF_REPOSITORIES[project.projectId];
      assert.equal(project.repository, canonical.url);
      assert.equal(project.auditedCommit, canonical.commit);
      assert.match(project.auditedCommit, FULL_SHA);
      assert.ok(project.entryPoints.length >= 3, `${project.projectId} needs real entry points`);
      assert.ok(project.limitations.length >= 3, `${project.projectId} must disclose limitations`);
    }
  });

  it("points every evidence reference at a commit-pinned artefact", () => {
    for (const evidence of HANDOFF_EVIDENCE) {
      assert.match(evidence.commit, FULL_SHA, `${evidence.id} must use a full SHA`);
      assert.ok(evidence.repository.startsWith("https://github.com/T-Bone47/"));
      if (evidence.kind !== "GIT_COMMIT") assert.ok(evidence.path, `${evidence.id} needs a path`);
      assert.match(evidencePermalink(evidence), new RegExp(`/blob/${evidence.commit}/`));
      if (!evidence.localOnly) assert.equal(evidenceHref(evidence), evidencePermalink(evidence));
    }
  });

  it("never renders a dead link for artefacts on the unpushed local commit", () => {
    const local = HANDOFF_EVIDENCE.filter((evidence) => evidence.localOnly);
    assert.equal(local.length, 3);
    for (const evidence of local) {
      assert.match(evidence.commit, FULL_SHA);
      assert.equal(evidenceHref(evidence), null);
      assert.equal(evidence.projectId, "portfolio");
      assert.match(evidence.note ?? "", /not pushed/);
    }
  });

  it("never shows an entry point backed by a different path", () => {
    for (const project of PROJECT_HANDOFFS) {
      for (const entry of project.entryPoints) {
        const evidence = getEvidenceRef(entry.evidenceId);
        assert.ok(evidence, `${entry.path} cites missing evidence`);
        assert.equal(evidence?.path, entry.path);
        assert.equal(evidence?.projectId, project.projectId);
      }
      assert.deepEqual(missingEvidenceIds(project.evidenceIds), []);
    }
  });

  it("marks the broken RaceMind setup command as BLOCKED rather than hiding it", () => {
    const racemind = getProjectHandoff("racemind");
    assert.ok(racemind);
    const envStep = racemind!.setup.find((step) => step.command.includes(".env.example"));
    assert.ok(envStep, "the documented env command must be listed");
    assert.equal(envStep!.status, "BLOCKED");
    assert.match(envStep!.note ?? "", /404|No `\.env\.example`/);
    assert.equal(racemind!.onboardingStatus, "COMMANDS_REVIEWED");
  });

  it("does not claim a clean setup anywhere", () => {
    for (const project of PROJECT_HANDOFFS) {
      assert.notEqual(project.onboardingStatus, "CLEAN_SETUP_VERIFIED");
    }
  });
});

describe("Frontier Handoff — ownership publication gates", () => {
  it("publishes zero personal claims", () => {
    assert.equal(getPublishedOwnershipRecords().length, 0);
    assert.equal(summariseOwnership().published, 0);
    assert.equal(summariseOwnership().withheld, OWNERSHIP_RECORDS.length);
  });

  it("withholds every record for a stated reason", () => {
    for (const record of OWNERSHIP_RECORDS) {
      assert.equal(record.publicationState, "AWAITING_REVIEW");
      assert.equal(record.candidateApproved, false);
      assert.equal(record.responsibility, "");
      assert.ok(record.withholdingReason.length > 10);
      assert.equal(isRenderableOwnership(record), false);
      assert.ok(record.sourceEvidenceIds.length > 0);
    }
    assert.ok(getWithheldOwnershipRecords().every((entry) => entry.reasons.length > 0));
  });

  it("refuses to publish an UNKNOWN attribution even when marked PUBLISHED", () => {
    const candidate: OwnershipRecord = {
      id: "test-unknown",
      projectId: "racemind",
      title: "Test",
      problem: "A supported problem.",
      responsibility: "A supported responsibility.",
      attribution: ["UNKNOWN"],
      candidateApproved: true,
      sourceEvidenceIds: ["rm-undercut"],
      limitations: [],
      verificationState: "COMMIT_SUPPORTED",
      publicationState: "PUBLISHED",
      withholdingReason: "test",
    };
    const decision = evaluateOwnershipPublication(candidate);
    assert.equal(decision.publishable, false);
    assert.ok(decision.reasons.some((reason) => reason.includes("UNKNOWN")));
  });

  it("publishes a fully approved record with a real attribution", () => {
    const candidate: OwnershipRecord = {
      ...OWNERSHIP_RECORDS[0],
      id: "test-approved",
      problem: "A supported problem.",
      responsibility: "A supported responsibility.",
      attribution: ["CANDIDATE_AUTHORED", "AI_ASSISTED"],
      candidateApproved: true,
      publicationState: "PUBLISHED",
    };
    assert.equal(evaluateOwnershipPublication(candidate).publishable, true);
  });

  it("ships the authoring questions instead of inventing answers", () => {
    assert.ok(OWNERSHIP_AUTHORING_QUESTIONS.length >= 8);
    for (const record of OWNERSHIP_RECORDS) {
      assert.equal(record.problem, "");
      assert.equal(record.responsibility, "");
    }
  });
});

describe("Frontier Handoff — decision court", () => {
  it("has at least two alternatives and resolves the selected one", () => {
    for (const record of DECISION_RECORDS) {
      assert.ok(record.alternatives.length >= 2);
      const selected = getSelectedAlternative(record);
      assert.ok(selected, `${record.id} selected alternative must resolve`);
      assert.ok(record.alternatives.some((alt) => alt.id === record.selectedAlternativeId));
      assert.ok(record.constraints.length > 0);
      assert.ok(record.consequences.length > 0);
      assert.ok(record.reconsiderationConditions.length > 0);
    }
  });

  it("labels retrospective reasoning as retrospective", () => {
    const retrospective = DECISION_RECORDS.filter((record) => record.rationaleProvenance === "RETROSPECTIVE_ANALYSIS");
    assert.ok(retrospective.length >= 1, "at least one retrospective record must exist and be labelled");
    for (const record of retrospective) {
      assert.equal(record.candidateApproved, false);
      assert.match(record.attributionStatus, /retrospective/i);
    }
  });

  it("cites only revision-pinned evidence", () => {
    for (const record of DECISION_RECORDS) {
      assert.deepEqual(missingEvidenceIds(record.evidenceIds), []);
      for (const alternative of record.alternatives) {
        assert.deepEqual(missingEvidenceIds(alternative.evidenceIds), []);
      }
    }
  });
});

describe("Frontier Handoff — code review laboratory", () => {
  it("labels every case honestly and passes publication policy", () => {
    assert.ok(REVIEW_CASES.length >= 3);
    for (const record of REVIEW_CASES) {
      assert.equal(evaluateReviewCasePublication(record).publishable, true, `${record.id}: ${evaluateReviewCasePublication(record).reasons.join(", ")}`);
      assert.ok(record.provenanceNote.length > 20);
      assert.ok(record.findings.length >= 2);
      assert.ok(record.before.code.length > 20);
      assert.ok(record.after.code.length > 20);
      if (record.caseType === "EDUCATIONAL_EXERCISE") {
        assert.equal(record.beforeCommit, null);
        assert.equal(record.afterCommit, null);
      }
    }
  });

  it("refuses to call a case verified historical without a commit pair", () => {
    const unproven = {
      ...REVIEW_CASES[0],
      caseType: "VERIFIED_HISTORICAL" as const,
      beforeCommit: null,
      afterCommit: null,
    };
    const decision = evaluateReviewCasePublication(unproven);
    assert.equal(decision.publishable, false);
    assert.ok(decision.reasons.some((reason) => reason.includes("before/after")));
  });

  it("includes a test-quality case that identifies a tolerant assertion", () => {
    const testQuality = REVIEW_CASES.find((record) => record.category === "TEST_QUALITY");
    assert.ok(testQuality);
    assert.ok(testQuality!.findings.some((finding) => finding.includes("1.15")));
  });
});

describe("Frontier Handoff — walkthroughs, tasks and feedback", () => {
  it("never exposes a video asset that does not exist", () => {
    for (const record of WALKTHROUGHS) {
      assert.equal(record.videoUrl, null);
      assert.equal(record.transcript, null);
      assert.equal(record.captionsAvailable, false);
      assert.equal(record.status, "NOT_RECORDED");
      assert.equal(evaluateWalkthroughPublication(record).publishable, false);
      assert.ok(record.chapters.length >= 3);
    }
  });

  it("keeps every task proposed, bounded and unlinked from a fabricated issue", () => {
    for (const task of ENGINEERING_TASKS) {
      assert.equal(task.status, "PROPOSED");
      assert.equal(task.proposedBy, "CANDIDATE_PLAN");
      assert.equal(task.issueUrl, null);
      assert.ok(task.acceptanceCriteria.length >= 3);
      assert.ok(task.scopeBoundaries.length >= 1);
      assert.ok(task.testingApproach.length > 5);
      assert.ok(getProjectHandoff(task.projectId));
    }
  });

  it("resolves each project's first task", () => {
    for (const project of PROJECT_HANDOFFS) {
      const task = getEngineeringTask(project.firstTaskId);
      assert.ok(task, `${project.projectId} first task must resolve`);
      assert.equal(task?.projectId, project.projectId);
    }
  });

  it("publishes no feedback and invents no tester", () => {
    assert.equal(FEEDBACK_RECORDS.length, 0);
    assert.equal(getPublishedFeedback().length, 0);
    const fabricated = {
      id: "fake",
      projectId: "racemind" as const,
      category: "INSTALLATION" as const,
      date: "2026-01-01",
      anonymisedContext: "A developer",
      reportedIssue: "Something",
      response: "Fixed",
      relatedChange: "abc",
      verification: "tested",
      outcome: "ok",
      publicationConsent: false,
      publicationState: "PUBLISHED" as const,
    };
    assert.equal(evaluateFeedbackPublication(fabricated).publishable, false);
  });
});

describe("Frontier Handoff — execution and question boundaries", () => {
  it("exposes only approved SourceCore capsules as executable", () => {
    const racemind = executableCapsulesFor("racemind");
    assert.equal(racemind.length, 1);
    assert.equal(racemind[0].capsuleId, "racemind-undercut");
    assert.match(racemind[0].href, /^\/sourcecore\//);
    assert.equal(executableCapsulesFor("sentinel").length, 0);
    assert.equal(executableCapsulesFor("ea-fc").length, 0);
  });

  it("marks unpromoted reactors SOURCE_ONLY and never executable", () => {
    for (const reactor of sourceOnlyReactorsFor("sentinel")) {
      assert.equal(reactor.executionMode, "SOURCE_ONLY");
      assert.equal(reactor.verificationState, "UNAVAILABLE");
    }
  });

  it("builds a revision-pinned draft and states that nothing was sent", () => {
    const input = {
      projectId: "racemind" as const,
      projectName: "RaceMind AI",
      modulePath: "backend/strategy/undercut.py",
      auditedCommit: HANDOFF_REPOSITORIES.racemind.commit,
      visitorQuestion: "Why does the module ignore per-circuit pit loss?",
    };
    assert.equal(validateQuestionInput(input).ok, true);
    const built = buildTechnicalQuestion(input);
    assert.match(built.subject, /RaceMind AI/);
    assert.match(built.body, new RegExp(HANDOFF_REPOSITORIES.racemind.commit));
    assert.match(built.body, /backend\/strategy\/undercut\.py/);
    assert.ok(built.mailtoHref.startsWith("mailto:"));
    assert.equal(built.deliveryNotice, QUESTION_DELIVERY_NOTICE);
    assert.match(built.deliveryNotice, /Nothing has been sent/);
  });

  it("strips header-injection characters and rejects too-short questions", () => {
    const built = buildTechnicalQuestion({
      projectId: "sentinel",
      projectName: "Sentinel AI\r\nBcc: attacker@example.com",
      modulePath: "sentinel-ai-backend/app/detections/rules.py",
      auditedCommit: HANDOFF_REPOSITORIES.sentinel.commit,
      visitorQuestion: "How are rules pre-registered?\r\nX-Injected: true",
    });
    assert.ok(!built.subject.includes("\n"));
    assert.ok(!built.mailtoHref.includes("\n"));
    assert.equal(validateQuestionInput({
      projectId: "sentinel",
      projectName: "Sentinel AI",
      modulePath: "x.py",
      auditedCommit: HANDOFF_REPOSITORIES.sentinel.commit,
      visitorQuestion: "why?",
    }).ok, false);
  });
});

describe("Frontier Handoff — dossier evidence repair", () => {
  it("keeps the repaired dossier free of fabricated commit references", async () => {
    const { DOSSIER_PROFILES } = await import("../lib/dossier/dossierData");
    const canonicalRepos = new Set([
      "https://github.com/T-Bone47/RaceMind-AI",
      "https://github.com/T-Bone47/live-f1-intelligence",
      "https://github.com/T-Bone47/Sentinel-AI",
      "https://github.com/T-Bone47/vyaparpulse-ai",
      "https://github.com/T-Bone47/Minecraft-folio",
    ]);

    for (const profile of Object.values(DOSSIER_PROFILES)) {
      for (const metric of profile.keyMetrics) {
        assert.match(metric.verificationLevel, /^(PORTFOLIO_MEASURED|REPOSITORY_DOCUMENTED|UNVERIFIED)$/);
      }
      for (const project of profile.featuredProjects) {
        assert.match(project.commitSha, FULL_SHA, `${project.name} must use a full SHA`);
        assert.ok(canonicalRepos.has(project.repoUrl), `${project.name} must use a canonical repository`);
      }
    }
  });
});
