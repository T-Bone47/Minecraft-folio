/**
 * FRONTIER HANDOFF — TYPE-SAFE ENGINEERING OWNERSHIP CONTRACTS
 *
 * These contracts exist to stop the portfolio from turning repository contents
 * into personal claims. Every personal statement carries an explicit
 * publication state and an explicit attribution classification, and a record
 * that has not been approved by the candidate cannot be rendered as published.
 */

export type HandoffProjectId = "racemind" | "sentinel" | "ea-fc";

export type AttributionKind =
  | "CANDIDATE_AUTHORED"
  | "CANDIDATE_DESIGNED"
  | "AI_ASSISTED"
  | "CANDIDATE_REVIEWED"
  | "CANDIDATE_VALIDATED"
  | "COLLABORATIVE"
  | "THIRD_PARTY"
  | "UNKNOWN";

export type PublicationState = "DRAFT" | "AWAITING_REVIEW" | "APPROVED" | "PUBLISHED" | "ARCHIVED";

export type OwnershipVerificationState =
  | "SELF_REPORTED"
  | "COMMIT_SUPPORTED"
  | "PULL_REQUEST_SUPPORTED"
  | "TEST_SUPPORTED"
  | "CANDIDATE_EXPLAINED"
  | "COLLABORATOR_CONFIRMED"
  | "UNVERIFIED";

export type OnboardingStatus =
  | "DOCUMENTATION_ONLY"
  | "COMMANDS_REVIEWED"
  | "CLEAN_SETUP_VERIFIED"
  | "PARTIAL_SETUP_VERIFIED"
  | "BLOCKED"
  | "REQUIRES_EXTERNAL_SERVICE";

export type SetupCommandStatus = "REVIEWED" | "UNVERIFIED" | "BLOCKED";

export type EvidenceKind =
  | "SOURCE_PATH"
  | "TEST_PATH"
  | "DOC_PATH"
  | "GIT_COMMIT"
  | "SOURCE_CORE_CAPSULE"
  | "PORTFOLIO_TEST";

/**
 * A pointer to a specific artefact at a specific revision. `repository` and
 * `commit` are mandatory: a path without a revision is a moving target and is
 * rejected by lib/handoff/validation.ts.
 */
export interface HandoffEvidenceRef {
  id: string;
  projectId: HandoffProjectId | "portfolio";
  kind: EvidenceKind;
  label: string;
  repository: string;
  commit: string;
  path?: string;
  note?: string;
  /** True when the artefact exists only on an unpushed local commit, so no public URL can be offered. */
  localOnly?: boolean;
}

export interface EntryPoint {
  path: string;
  role: string;
  evidenceId: string;
}

export interface SetupCommand {
  command: string;
  description: string;
  status: SetupCommandStatus;
  note?: string;
}

export interface EnvironmentVariable {
  name: string;
  purpose: string;
  required: boolean;
  exampleValue: string;
}

export interface TestCommand {
  command: string;
  scope: string;
  status: SetupCommandStatus;
  note?: string;
}

export interface ProjectHandoff {
  projectId: HandoffProjectId;
  displayName: string;
  repository: string;
  auditedCommit: string;
  license: string;
  language: string;
  purpose: string;
  systemContext: string;
  architecture: { name: string; description: string }[];
  directories: { path: string; purpose: string }[];
  entryPoints: EntryPoint[];
  setup: SetupCommand[];
  environment: EnvironmentVariable[];
  testing: TestCommand[];
  limitations: string[];
  firstTaskId: string;
  onboardingStatus: OnboardingStatus;
  onboardingStatusDetail: string;
  sourceCoreCapsuleIds: string[];
  evidenceIds: string[];
}

export interface OwnershipRecord {
  id: string;
  projectId: HandoffProjectId | "portfolio";
  title: string;
  /** The contributor's own problem framing. Empty until the candidate writes it. */
  problem: string;
  /** What the contributor says they were responsible for. Empty until supplied. */
  responsibility: string;
  attribution: AttributionKind[];
  candidateApproved: boolean;
  sourceEvidenceIds: string[];
  limitations: string[];
  verificationState: OwnershipVerificationState;
  publicationState: PublicationState;
  /** Explains why a record is withheld, in the public UI. */
  withholdingReason: string;
}

export type DecisionRationaleProvenance =
  | "REPOSITORY_DOCUMENTED"
  | "RETROSPECTIVE_ANALYSIS"
  | "CANDIDATE_STATEMENT";

export interface DecisionAlternative {
  id: string;
  title: string;
  advantages: string[];
  disadvantages: string[];
  risks: string[];
  evidenceIds: string[];
}

export interface EngineeringDecisionRecord {
  id: string;
  projectId: HandoffProjectId | "portfolio";
  title: string;
  context: string;
  constraints: string[];
  alternatives: DecisionAlternative[];
  selectedAlternativeId: string;
  rationale: string;
  rationaleProvenance: DecisionRationaleProvenance;
  consequences: string[];
  reconsiderationConditions: string[];
  attributionStatus: string;
  candidateApproved: boolean;
  evidenceIds: string[];
  publicationState: PublicationState;
}

export type ReviewCaseType = "VERIFIED_HISTORICAL" | "EDUCATIONAL_EXERCISE";

export type ReviewCategory =
  | "CORRECTNESS"
  | "EDGE_CASES"
  | "PERFORMANCE"
  | "SECURITY"
  | "ARCHITECTURE"
  | "TEST_QUALITY"
  | "EVIDENCE_INTEGRITY"
  | "MAINTAINABILITY";

export interface CodeExcerpt {
  label: string;
  language: string;
  code: string;
  sourcePath: string;
  evidenceId: string;
}

export interface EngineeringReviewCase {
  id: string;
  projectId: HandoffProjectId | "portfolio";
  title: string;
  caseType: ReviewCaseType;
  category: ReviewCategory;
  requirement: string;
  beforeCommit: string | null;
  afterCommit: string | null;
  sourcePaths: string[];
  findings: string[];
  reviewReasoning: string[];
  correctiveApproach: string;
  before: CodeExcerpt;
  after: CodeExcerpt;
  testEvidenceIds: string[];
  candidateExplanation: string | null;
  limitations: string[];
  publicationState: PublicationState;
  provenanceNote: string;
}

export type RecordingStatus = "NOT_RECORDED" | "DRAFT" | "AWAITING_REVIEW" | "PUBLISHED" | "ARCHIVED";

export interface WalkthroughRecord {
  id: string;
  projectId: HandoffProjectId | "portfolio";
  title: string;
  subject: string;
  status: RecordingStatus;
  durationTargetSeconds: number;
  topics: string[];
  chapters: { title: string; summary: string }[];
  interviewQuestions: string[];
  sourcePaths: string[];
  videoUrl: string | null;
  captionsAvailable: boolean;
  transcript: string | null;
  recordedOn: string | null;
  auditedCommit: string | null;
  limitations: string[];
}

export type TaskStatus =
  | "PROPOSED"
  | "OPEN"
  | "IN_PROGRESS"
  | "BLOCKED"
  | "READY_FOR_REVIEW"
  | "COMPLETED"
  | "ARCHIVED";

export interface EngineeringTask {
  id: string;
  projectId: HandoffProjectId;
  title: string;
  problem: string;
  context: string;
  status: TaskStatus;
  sourcePaths: string[];
  expectedOutcome: string;
  acceptanceCriteria: string[];
  dependencies: string[];
  scopeBoundaries: string[];
  testingApproach: string;
  issueUrl: string | null;
  proposedBy: "CANDIDATE_PLAN" | "GITHUB_ISSUE";
  lastVerifiedOn: string;
  evidenceIds: string[];
}

export interface FeedbackRecord {
  id: string;
  projectId: HandoffProjectId | "portfolio";
  category:
    | "INSTALLATION"
    | "INCORRECT_BEHAVIOUR"
    | "USABILITY"
    | "DOCUMENTATION"
    | "PERFORMANCE"
    | "FEATURE_REQUEST"
    | "ACCESSIBILITY";
  date: string;
  anonymisedContext: string;
  reportedIssue: string;
  response: string;
  relatedChange: string;
  verification: string;
  outcome: string;
  publicationConsent: boolean;
  publicationState: PublicationState;
}

export interface QuestionContext {
  projectId: HandoffProjectId;
  projectName: string;
  modulePath: string;
  auditedCommit: string;
  decisionId?: string;
  experimentId?: string;
  visitorQuestion: string;
  visitorName?: string;
}

export interface BuiltQuestion {
  subject: string;
  body: string;
  mailtoHref: string;
  /** The UI must show this verbatim: building a draft never sends anything. */
  deliveryNotice: string;
}
