use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

pub const AUDITED_PORTFOLIO_COMMIT: &str = "d943caf7e3ef61d6ea60541c499bcb5625cc2fc9";
pub const LOCAL_PORTFOLIO_COMMIT: &str = "0089d6400bbb6865fd711a1a97c0a9ec27dc4783";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HandoffProjectId {
    Racemind,
    Sentinel,
    EaFc,
    Portfolio,
}

impl HandoffProjectId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Racemind => "racemind",
            Self::Sentinel => "sentinel",
            Self::EaFc => "ea-fc",
            Self::Portfolio => "portfolio",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttributionKind {
    CandidateAuthored,
    CandidateDesigned,
    AiAssisted,
    CandidateReviewed,
    CandidateValidated,
    Collaborative,
    ThirdParty,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PublicationState {
    Draft,
    AwaitingReview,
    Approved,
    Published,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OwnershipVerificationState {
    SelfReported,
    CommitSupported,
    PullRequestSupported,
    TestSupported,
    CandidateExplained,
    CollaboratorConfirmed,
    Unverified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OnboardingStatus {
    DocumentationOnly,
    CommandsReviewed,
    CleanSetupVerified,
    PartialSetupVerified,
    Blocked,
    RequiresExternalService,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SetupCommandStatus {
    Reviewed,
    Unverified,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceKind {
    SourcePath,
    TestPath,
    DocPath,
    GitCommit,
    SourceCoreCapsule,
    PortfolioTest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffRepositoryInfo {
    pub name: String,
    pub url: String,
    pub commit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffEvidenceRef {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub kind: EvidenceKind,
    pub label: String,
    pub repository: String,
    pub commit: String,
    pub path: Option<String>,
    pub note: Option<String>,
    pub local_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryPoint {
    pub path: String,
    pub role: String,
    pub evidence_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupCommand {
    pub command: String,
    pub description: String,
    pub status: SetupCommandStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentVariable {
    pub name: String,
    pub purpose: String,
    pub required: bool,
    pub example_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestCommand {
    pub command: String,
    pub scope: String,
    pub status: SetupCommandStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureItem {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub path: String,
    pub purpose: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectHandoff {
    pub project_id: HandoffProjectId,
    pub display_name: String,
    pub repository: String,
    pub audited_commit: String,
    pub license: String,
    pub language: String,
    pub purpose: String,
    pub system_context: String,
    pub architecture: Vec<ArchitectureItem>,
    pub directories: Vec<DirectoryEntry>,
    pub entry_points: Vec<EntryPoint>,
    pub setup: Vec<SetupCommand>,
    pub environment: Vec<EnvironmentVariable>,
    pub testing: Vec<TestCommand>,
    pub limitations: Vec<String>,
    pub first_task_id: String,
    pub onboarding_status: OnboardingStatus,
    pub onboarding_status_detail: String,
    pub source_core_capsule_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnershipRecord {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub title: String,
    pub problem: String,
    pub responsibility: String,
    pub attribution: Vec<AttributionKind>,
    pub candidate_approved: bool,
    pub source_evidence_ids: Vec<String>,
    pub limitations: Vec<String>,
    pub verification_state: OwnershipVerificationState,
    pub publication_state: PublicationState,
    pub withholding_reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DecisionRationaleProvenance {
    RepositoryDocumented,
    RetrospectiveAnalysis,
    CandidateStatement,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionAlternative {
    pub id: String,
    pub title: String,
    pub advantages: Vec<String>,
    pub disadvantages: Vec<String>,
    pub risks: Vec<String>,
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineeringDecisionRecord {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub title: String,
    pub context: String,
    pub constraints: Vec<String>,
    pub alternatives: Vec<DecisionAlternative>,
    pub selected_alternative_id: String,
    pub rationale: String,
    pub rationale_provenance: DecisionRationaleProvenance,
    pub consequences: Vec<String>,
    pub reconsideration_conditions: Vec<String>,
    pub attribution_status: String,
    pub candidate_approved: bool,
    pub evidence_ids: Vec<String>,
    pub publication_state: PublicationState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReviewCaseType {
    VerifiedHistorical,
    EducationalExercise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReviewCategory {
    Correctness,
    EdgeCases,
    Performance,
    Security,
    Architecture,
    TestQuality,
    EvidenceIntegrity,
    Maintainability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeExcerpt {
    pub label: String,
    pub language: String,
    pub code: String,
    pub source_path: String,
    pub evidence_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineeringReviewCase {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub title: String,
    pub case_type: ReviewCaseType,
    pub category: ReviewCategory,
    pub requirement: String,
    pub before_commit: Option<String>,
    pub after_commit: Option<String>,
    pub source_paths: Vec<String>,
    pub findings: Vec<String>,
    pub review_reasoning: Vec<String>,
    pub corrective_approach: String,
    pub before: CodeExcerpt,
    pub after: CodeExcerpt,
    pub test_evidence_ids: Vec<String>,
    pub candidate_explanation: Option<String>,
    pub limitations: Vec<String>,
    pub publication_state: PublicationState,
    pub provenance_note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecordingStatus {
    NotRecorded,
    Draft,
    AwaitingReview,
    Published,
    Archived,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalkthroughRecord {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub title: String,
    pub subject: String,
    pub status: RecordingStatus,
    pub duration_target_seconds: u32,
    pub topics: Vec<String>,
    pub chapters: Vec<Chapter>,
    pub interview_questions: Vec<String>,
    pub source_paths: Vec<String>,
    pub video_url: Option<String>,
    pub captions_available: bool,
    pub transcript: Option<String>,
    pub recorded_on: Option<String>,
    pub audited_commit: Option<String>,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    Proposed,
    Open,
    InProgress,
    Blocked,
    ReadyForReview,
    Completed,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskProposedBy {
    CandidatePlan,
    GithubIssue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineeringTask {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub title: String,
    pub problem: String,
    pub context: String,
    pub status: TaskStatus,
    pub source_paths: Vec<String>,
    pub expected_outcome: String,
    pub acceptance_criteria: Vec<String>,
    pub dependencies: Vec<String>,
    pub scope_boundaries: Vec<String>,
    pub testing_approach: String,
    pub issue_url: Option<String>,
    pub proposed_by: TaskProposedBy,
    pub last_verified_on: String,
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FeedbackCategory {
    Installation,
    IncorrectBehaviour,
    Usability,
    Documentation,
    Performance,
    FeatureRequest,
    Accessibility,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackRecord {
    pub id: String,
    pub project_id: HandoffProjectId,
    pub category: FeedbackCategory,
    pub date: String,
    pub anonymised_context: String,
    pub reported_issue: String,
    pub response: String,
    pub related_change: String,
    pub verification: String,
    pub outcome: String,
    pub publication_consent: bool,
    pub publication_state: PublicationState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollaborationStationId {
    HandoffHub,
    HandoffOwnership,
    HandoffDecisions,
    HandoffReviews,
    HandoffWalkthroughs,
    HandoffTasks,
    HandoffAsk,
}

impl CollaborationStationId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HandoffHub => "handoff_hub",
            Self::HandoffOwnership => "handoff_ownership",
            Self::HandoffDecisions => "handoff_decisions",
            Self::HandoffReviews => "handoff_reviews",
            Self::HandoffWalkthroughs => "handoff_walkthroughs",
            Self::HandoffTasks => "handoff_tasks",
            Self::HandoffAsk => "handoff_ask",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollaborationStation {
    pub id: CollaborationStationId,
    pub label: String,
    pub sublabel: String,
    pub route: String,
    pub dialog_title: String,
    pub local_position: [f64; 3],
    pub accent: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicationDecision {
    pub publishable: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffContentProblem {
    pub scope: String,
    pub id: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffRegistryHealth {
    pub projects: usize,
    pub ownership_published: usize,
    pub ownership_withheld: usize,
    pub decisions: usize,
    pub review_cases: usize,
    pub recorded_walkthroughs: usize,
    pub proposed_tasks: usize,
    pub feedback_records: usize,
    pub evidence_refs: usize,
    pub problems: Vec<HandoffContentProblem>,
}

fn s(v: &str) -> String {
    v.to_string()
}

pub static HANDOFF_REPOSITORIES: LazyLock<BTreeMap<HandoffProjectId, HandoffRepositoryInfo>> =
    LazyLock::new(|| {
        let mut map = BTreeMap::new();
        map.insert(
            HandoffProjectId::Racemind,
            HandoffRepositoryInfo {
                name: s("RaceMind AI"),
                url: s("https://github.com/T-Bone47/RaceMind-AI"),
                commit: s("850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d"),
            },
        );
        map.insert(
            HandoffProjectId::Sentinel,
            HandoffRepositoryInfo {
                name: s("Sentinel AI"),
                url: s("https://github.com/T-Bone47/Sentinel-AI"),
                commit: s("da9583bf6c731903a77b44c84c7868c701bdccea"),
            },
        );
        map.insert(
            HandoffProjectId::EaFc,
            HandoffRepositoryInfo {
                name: s("EA FC Intelligence"),
                url: s("https://github.com/T-Bone47/EA_FC_INTELLIGENCE"),
                commit: s("0ab8cfebf00570f78b5829c6a64c873075bb8849"),
            },
        );
        map.insert(
            HandoffProjectId::Portfolio,
            HandoffRepositoryInfo {
                name: s("ASISH — The Engineering Frontier"),
                url: s("https://github.com/T-Bone47/Minecraft-folio"),
                commit: s(AUDITED_PORTFOLIO_COMMIT),
            },
        );
        map
    });

// Implement Ord/PartialOrd for HandoffProjectId so it can be a BTreeMap key.
impl Ord for HandoffProjectId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialOrd for HandoffProjectId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn ev_ref(
    id: &str,
    project_id: HandoffProjectId,
    kind: EvidenceKind,
    label: &str,
    path: Option<&str>,
) -> HandoffEvidenceRef {
    let repo = &HANDOFF_REPOSITORIES[&project_id];
    HandoffEvidenceRef {
        id: s(id),
        project_id,
        kind,
        label: s(label),
        repository: repo.url.clone(),
        commit: repo.commit.clone(),
        path: path.map(s),
        note: None,
        local_only: false,
    }
}

fn local_ref(
    id: &str,
    kind: EvidenceKind,
    label: &str,
    path: &str,
    note: &str,
) -> HandoffEvidenceRef {
    let repo = &HANDOFF_REPOSITORIES[&HandoffProjectId::Portfolio];
    HandoffEvidenceRef {
        id: s(id),
        project_id: HandoffProjectId::Portfolio,
        kind,
        label: s(label),
        repository: repo.url.clone(),
        commit: s(LOCAL_PORTFOLIO_COMMIT),
        path: Some(s(path)),
        note: Some(s(note)),
        local_only: true,
    }
}

pub static HANDOFF_EVIDENCE: LazyLock<Vec<HandoffEvidenceRef>> = LazyLock::new(|| {
    vec![
        ev_ref(
            "rm-undercut",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "Undercut evaluation module",
            Some("backend/strategy/undercut.py"),
        ),
        ev_ref(
            "rm-pitwindow",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "Pit-window decision module",
            Some("backend/strategy/pit_window.py"),
        ),
        ev_ref(
            "rm-tyre",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "Tyre modelling module",
            Some("backend/strategy/tyre.py"),
        ),
        ev_ref(
            "rm-udp",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "Asyncio UDP telemetry listener",
            Some("backend/telemetry/udp_listener.py"),
        ),
        ev_ref(
            "rm-router",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "Packet router with registered decoding stubs",
            Some("backend/telemetry/packet_router.py"),
        ),
        ev_ref(
            "rm-replay",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "Telemetry replay provider",
            Some("backend/telemetry/replay.py"),
        ),
        ev_ref(
            "rm-api",
            HandoffProjectId::Racemind,
            EvidenceKind::SourcePath,
            "FastAPI application entry point",
            Some("backend/api/main.py"),
        ),
        ev_ref(
            "rm-test-strategy",
            HandoffProjectId::Racemind,
            EvidenceKind::TestPath,
            "Upstream strategy test suite",
            Some("backend/tests/test_strategy_engine.py"),
        ),
        ev_ref(
            "rm-backend-readme",
            HandoffProjectId::Racemind,
            EvidenceKind::DocPath,
            "Backend README, including setup and architecture-only sections",
            Some("backend/README.md"),
        ),
        ev_ref(
            "rm-docs-arch",
            HandoffProjectId::Racemind,
            EvidenceKind::DocPath,
            "Repository architecture notes",
            Some("docs/ARCHITECTURE.md"),
        ),
        ev_ref(
            "rm-pyproject",
            HandoffProjectId::Racemind,
            EvidenceKind::DocPath,
            "Backend dependency and tool configuration",
            Some("backend/pyproject.toml"),
        ),
        ev_ref(
            "sn-risk",
            HandoffProjectId::Sentinel,
            EvidenceKind::SourcePath,
            "Risk intelligence service",
            Some("sentinel-ai-backend/app/services/risk_intelligence.py"),
        ),
        ev_ref(
            "sn-evidence",
            HandoffProjectId::Sentinel,
            EvidenceKind::SourcePath,
            "Evidence intelligence service",
            Some("sentinel-ai-backend/app/services/evidence_intelligence.py"),
        ),
        ev_ref(
            "sn-rules",
            HandoffProjectId::Sentinel,
            EvidenceKind::SourcePath,
            "Deterministic detection rules",
            Some("sentinel-ai-backend/app/detections/rules.py"),
        ),
        ev_ref(
            "sn-main",
            HandoffProjectId::Sentinel,
            EvidenceKind::SourcePath,
            "FastAPI application entry point",
            Some("sentinel-ai-backend/app/main.py"),
        ),
        ev_ref(
            "sn-event-contract",
            HandoffProjectId::Sentinel,
            EvidenceKind::DocPath,
            "Immutable security-event contract",
            Some("docs/EVENT_CONTRACT.md"),
        ),
        ev_ref(
            "sn-progress",
            HandoffProjectId::Sentinel,
            EvidenceKind::DocPath,
            "Gate-by-gate progress and test counts",
            Some("docs/PROGRESS.md"),
        ),
        ev_ref(
            "sn-pyproject",
            HandoffProjectId::Sentinel,
            EvidenceKind::DocPath,
            "Backend dependency configuration",
            Some("sentinel-ai-backend/pyproject.toml"),
        ),
        ev_ref(
            "ea-golden-tests",
            HandoffProjectId::EaFc,
            EvidenceKind::TestPath,
            "Frozen V3.2.1 golden fixture tests",
            Some("backend/tests/test_golden_fixtures_v3_2.py"),
        ),
        ev_ref(
            "ea-arch",
            HandoffProjectId::EaFc,
            EvidenceKind::DocPath,
            "Architecture documentation",
            Some("docs/ARCHITECTURE.md"),
        ),
        ev_ref(
            "ea-limits",
            HandoffProjectId::EaFc,
            EvidenceKind::DocPath,
            "Declared limitations",
            Some("docs/KNOWN_LIMITATIONS.md"),
        ),
        ev_ref(
            "ea-requirements",
            HandoffProjectId::EaFc,
            EvidenceKind::DocPath,
            "Backend dependency list",
            Some("backend/requirements.txt"),
        ),
        ev_ref(
            "ea-readme",
            HandoffProjectId::EaFc,
            EvidenceKind::DocPath,
            "Implemented / experimental / planned capability table",
            Some("README.md"),
        ),
        local_ref(
            "pf-sourcecore-arch",
            EvidenceKind::DocPath,
            "SourceCore architecture",
            "docs/SOURCECORE_ARCHITECTURE.md",
            "Local commit 0089d64; not pushed, so no public URL exists.",
        ),
        local_ref(
            "pf-sourcecore-report",
            EvidenceKind::DocPath,
            "SourceCore implementation report",
            "docs/SOURCECORE_IMPLEMENTATION_REPORT.md",
            "Local commit 0089d64; not pushed, so no public URL exists.",
        ),
        local_ref(
            "pf-sourcecore-tests",
            EvidenceKind::PortfolioTest,
            "SourceCore conformance tests",
            "tests/sourcecore.test.ts",
            "Local commit 0089d64; not pushed, so no public URL exists.",
        ),
        ev_ref(
            "pf-mission-compiler",
            HandoffProjectId::Portfolio,
            EvidenceKind::SourcePath,
            "RoleForge mission compiler",
            Some("lib/roleforge/missionCompiler.ts"),
        ),
        ev_ref(
            "pf-roleforge-tests",
            HandoffProjectId::Portfolio,
            EvidenceKind::PortfolioTest,
            "RoleForge mission compiler tests",
            Some("tests/roleforge.test.ts"),
        ),
        ev_ref(
            "pf-dossier",
            HandoffProjectId::Portfolio,
            EvidenceKind::SourcePath,
            "Hiring dossier data",
            Some("lib/dossier/dossierData.ts"),
        ),
        ev_ref(
            "pf-dossier-tests",
            HandoffProjectId::Portfolio,
            EvidenceKind::PortfolioTest,
            "Hiring dossier tests",
            Some("tests/dossier.test.ts"),
        ),
        ev_ref(
            "pf-handoff-policy",
            HandoffProjectId::Portfolio,
            EvidenceKind::SourcePath,
            "Handoff publication policy",
            Some("lib/handoff/publicationPolicy.ts"),
        ),
        ev_ref(
            "pf-handoff-tests",
            HandoffProjectId::Portfolio,
            EvidenceKind::PortfolioTest,
            "Handoff registry validation tests",
            Some("tests/handoff.test.ts"),
        ),
    ]
});

pub fn get_evidence_ref(id: &str) -> Option<&'static HandoffEvidenceRef> {
    HANDOFF_EVIDENCE.iter().find(|item| item.id == id)
}

pub fn get_evidence_for_project(project_id: HandoffProjectId) -> Vec<&'static HandoffEvidenceRef> {
    HANDOFF_EVIDENCE
        .iter()
        .filter(|item| item.project_id == project_id)
        .collect()
}

pub fn evidence_permalink(evidence: &HandoffEvidenceRef) -> String {
    match &evidence.path {
        Some(path) => format!("{}/blob/{}/{}", evidence.repository, evidence.commit, path),
        None => format!("{}/commit/{}", evidence.repository, evidence.commit),
    }
}

pub fn evidence_href(evidence: &HandoffEvidenceRef) -> Option<String> {
    if evidence.local_only {
        None
    } else {
        Some(evidence_permalink(evidence))
    }
}

pub fn missing_evidence_ids(ids: &[String]) -> Vec<String> {
    ids.iter()
        .filter(|id| get_evidence_ref(id).is_none())
        .cloned()
        .collect()
}

pub static PROJECT_HANDOFFS: LazyLock<Vec<ProjectHandoff>> = LazyLock::new(|| {
    let racemind = &HANDOFF_REPOSITORIES[&HandoffProjectId::Racemind];
    let sentinel = &HANDOFF_REPOSITORIES[&HandoffProjectId::Sentinel];
    let eafc = &HANDOFF_REPOSITORIES[&HandoffProjectId::EaFc];
    vec![
        ProjectHandoff {
            project_id: HandoffProjectId::Racemind,
            display_name: s("RaceMind AI"),
            repository: racemind.url.clone(),
            audited_commit: racemind.commit.clone(),
            license: s("MIT (LICENSE present at the pinned commit)"),
            language: s("Python 3.11+ backend (FastAPI), TypeScript desktop shell"),
            purpose: s(
                "A race-engineering assistant for sim racing: it normalises game telemetry behind one provider-agnostic abstraction, then runs a rule-based strategy engine (pit windows, undercut/overcut, tyre and weather models) with an LLM-driven engineer for radio-style questions.",
            ),
            system_context: s(
                "One monorepo. `backend/` is the implemented service. `apps/desktop/` contains an Electron shell that talks to a local backend. `packages/` is a workspace skeleton. The pin used here is the repository default branch at audit time, whose README still describes the website and desktop app as unbuilt even though desktop source exists — a documentation/reality mismatch the handover reports rather than smooths over.",
            ),
            architecture: vec![
                ArchitectureItem {
                    name: s("Telemetry transport"),
                    description: s(
                        "A real asyncio UDP listener feeds a queue, and `packet_router.py` dispatches by game. Per-year byte layouts are registered stubs, not guesses.",
                    ),
                },
                ArchitectureItem {
                    name: s("Strategy engine"),
                    description: s(
                        "Small, deterministic modules under `backend/strategy/` calculate pit windows, undercut and overcut deltas, traffic, weather, fuel and tyre behaviour.",
                    ),
                },
                ArchitectureItem {
                    name: s("API and persistence"),
                    description: s(
                        "FastAPI routes sit above a service layer, with async SQLAlchemy 2.0 models, Alembic migrations and PostgreSQL; JWT auth guards the API.",
                    ),
                },
                ArchitectureItem {
                    name: s("AI Engineer"),
                    description: s(
                        "An LLM client with prompts and session memory. It fails closed with a clear 503 when no API key is configured rather than pretending to answer.",
                    ),
                },
            ],
            directories: vec![
                DirectoryEntry {
                    path: s("backend/api"),
                    purpose: s("FastAPI app, routes, schemas and dependency wiring"),
                },
                DirectoryEntry {
                    path: s("backend/auth"),
                    purpose: s("Password hashing and JWT issuance/validation"),
                },
                DirectoryEntry {
                    path: s("backend/telemetry"),
                    purpose: s("UDP listener, replay, recorder and per-year parsers"),
                },
                DirectoryEntry {
                    path: s("backend/strategy"),
                    purpose: s(
                        "Pit window, undercut/overcut, traffic, weather, tyre and fuel logic",
                    ),
                },
                DirectoryEntry {
                    path: s("backend/database"),
                    purpose: s("Declarative base, async sessions, ORM models and repositories"),
                },
                DirectoryEntry {
                    path: s("backend/tests"),
                    purpose: s("Pytest suite (in-memory SQLite by default)"),
                },
                DirectoryEntry {
                    path: s("apps/desktop"),
                    purpose: s("Electron shell and local backend packaging"),
                },
                DirectoryEntry {
                    path: s("docs"),
                    purpose: s("Architecture and database notes"),
                },
            ],
            entry_points: vec![
                EntryPoint {
                    path: s("backend/api/main.py"),
                    role: s("FastAPI application object and router registration"),
                    evidence_id: s("rm-api"),
                },
                EntryPoint {
                    path: s("backend/strategy/undercut.py"),
                    role: s(
                        "The undercut calculation that SourceCore also executes in the browser",
                    ),
                    evidence_id: s("rm-undercut"),
                },
                EntryPoint {
                    path: s("backend/strategy/pit_window.py"),
                    role: s("Pit-window evaluation and re-entry logic"),
                    evidence_id: s("rm-pitwindow"),
                },
                EntryPoint {
                    path: s("backend/telemetry/udp_listener.py"),
                    role: s("Asyncio UDP socket listener and packet queue"),
                    evidence_id: s("rm-udp"),
                },
                EntryPoint {
                    path: s("backend/telemetry/packet_router.py"),
                    role: s(
                        "Transport dispatch plus the deliberately unimplemented per-year decoders",
                    ),
                    evidence_id: s("rm-router"),
                },
                EntryPoint {
                    path: s("backend/tests/test_strategy_engine.py"),
                    role: s(
                        "Strategy test suite — note that no upstream test imports `undercut.py`",
                    ),
                    evidence_id: s("rm-test-strategy"),
                },
            ],
            setup: vec![
                SetupCommand {
                    command: s("docker compose up postgres -d"),
                    description: s("Start the PostgreSQL service defined at the repository root."),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s(
                        "Documented in the root README. Not executed during this audit, which had no Docker daemon.",
                    )),
                },
                SetupCommand {
                    command: s("cd backend && pip install -r requirements-dev.txt"),
                    description: s("Install runtime and development dependencies."),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s("requirements-dev.txt exists at the pinned commit.")),
                },
                SetupCommand {
                    command: s("cp .env.example .env"),
                    description: s("Create local configuration from the shipped example."),
                    status: SetupCommandStatus::Blocked,
                    note: Some(s(
                        "No `.env.example` exists at the pinned commit — the root and `backend/` paths both return 404. The documented command cannot succeed. Create the file by hand using the variable table below.",
                    )),
                },
                SetupCommand {
                    command: s("cd backend && alembic upgrade head"),
                    description: s("Apply database migrations."),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("cd backend && uvicorn api.main:app --reload"),
                    description: s("Run the API with interactive docs at /docs."),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
            ],
            environment: vec![
                EnvironmentVariable {
                    name: s("DATABASE_URL"),
                    purpose: s("Async SQLAlchemy connection string used by the API and Alembic"),
                    required: true,
                    example_value: s("postgresql+asyncpg://USER:PASSWORD@localhost:5432/racemind"),
                },
                EnvironmentVariable {
                    name: s("SECRET_KEY"),
                    purpose: s("JWT signing key"),
                    required: true,
                    example_value: s("<generate a local random value>"),
                },
                EnvironmentVariable {
                    name: s("ANTHROPIC_API_KEY"),
                    purpose: s(
                        "Enables the AI Engineer; without it the endpoint returns 503 by design",
                    ),
                    required: false,
                    example_value: s("<your own key, never committed>"),
                },
                EnvironmentVariable {
                    name: s("TEST_DATABASE_URL"),
                    purpose: s(
                        "Runs the same pytest suite against real PostgreSQL instead of SQLite",
                    ),
                    required: false,
                    example_value: s(
                        "postgresql+asyncpg://USER:PASSWORD@localhost:5432/racemind_test",
                    ),
                },
            ],
            testing: vec![
                TestCommand {
                    command: s("cd backend && pytest"),
                    scope: s("Full backend suite, in-memory SQLite, no external services"),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s(
                        "The repository documents this command and its SQLite default. This portfolio did not run it.",
                    )),
                },
                TestCommand {
                    command: s("cd backend && ruff check ."),
                    scope: s("Lint"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                TestCommand {
                    command: s("cd backend && mypy ."),
                    scope: s("Static types"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
            ],
            limitations: vec![
                s(
                    "Per-game-year UDP packet decoding is deliberately unimplemented: the transport is real and tested, the byte layouts are registered stubs.",
                ),
                s(
                    "Local STT/TTS provider interfaces exist, but no local speech model is plugged in.",
                ),
                s("The AI Engineer requires an external API key and fails closed without one."),
                s(
                    "No `.env.example` exists at the pinned commit, so the documented setup command is broken.",
                ),
                s(
                    "The root README says the desktop app is not built, while `apps/desktop/` contains Electron source. Documentation and tree disagree.",
                ),
            ],
            first_task_id: s("task-racemind-undercut-boundary-test"),
            onboarding_status: OnboardingStatus::CommandsReviewed,
            onboarding_status_detail: s(
                "Commands and paths were read from the repository at the pinned commit and each file path was confirmed to resolve. Nothing was installed or executed here, and one documented command is blocked because its input file is missing.",
            ),
            source_core_capsule_ids: vec![s("racemind-undercut")],
            evidence_ids: vec![
                s("rm-api"),
                s("rm-undercut"),
                s("rm-pitwindow"),
                s("rm-tyre"),
                s("rm-udp"),
                s("rm-router"),
                s("rm-replay"),
                s("rm-test-strategy"),
                s("rm-backend-readme"),
                s("rm-docs-arch"),
                s("rm-pyproject"),
            ],
        },
        ProjectHandoff {
            project_id: HandoffProjectId::Sentinel,
            display_name: s("Sentinel AI"),
            repository: sentinel.url.clone(),
            audited_commit: sentinel.commit.clone(),
            license: s("Apache-2.0 (LICENSE present at the pinned commit)"),
            language: s("Python 3.11+ backend (FastAPI), React + TypeScript frontend"),
            purpose: s(
                "A governance, risk and compliance platform for AI systems: authentication and record-level permissions, an immutable security-event store, deterministic identity detection rules, and a transparent trust score built from live queries.",
            ),
            system_context: s(
                "The pinned README calls this a defensive security research project, not production software, and reports its own negative evaluation result. The backend owns all state; the React app is an integration client with no runtime data fallback.",
            ),
            architecture: vec![
                ArchitectureItem {
                    name: s("Identity and permissions"),
                    description: s(
                        "JWT sessions plus role and record-level permissions enforced in the API.",
                    ),
                },
                ArchitectureItem {
                    name: s("Immutable event store"),
                    description: s(
                        "Security events carry provenance and are append-only by contract, documented in docs/EVENT_CONTRACT.md.",
                    ),
                },
                ArchitectureItem {
                    name: s("Detection rules"),
                    description: s(
                        "Five identity rules with pre-registered contracts, evaluated against synthetic fixtures.",
                    ),
                },
                ArchitectureItem {
                    name: s("Deterministic reporting"),
                    description: s(
                        "The trust score exposes its components, weights and formula and is labelled deterministic_phase1; no LLM is configured and every AI response declares llm_used: false.",
                    ),
                },
            ],
            directories: vec![
                DirectoryEntry {
                    path: s("sentinel-ai-backend/app"),
                    purpose: s("FastAPI app, models, ingestion, services and routers"),
                },
                DirectoryEntry {
                    path: s("sentinel-ai-backend/app/detections"),
                    purpose: s("Deterministic detection rules"),
                },
                DirectoryEntry {
                    path: s("sentinel-ai-backend/datasets"),
                    purpose: s("Fictional demo CSVs with their own provenance note"),
                },
                DirectoryEntry {
                    path: s("sentinel-ai-backend/migrations"),
                    purpose: s("Alembic migrations"),
                },
                DirectoryEntry {
                    path: s("sentinel-ai-backend/tests"),
                    purpose: s("Backend integration tests"),
                },
                DirectoryEntry {
                    path: s("src"),
                    purpose: s("React integration layer, hooks, components and 21 screens"),
                },
                DirectoryEntry {
                    path: s("docs"),
                    purpose: s("Event contract, threat model, data provenance and progress"),
                },
            ],
            entry_points: vec![
                EntryPoint {
                    path: s("sentinel-ai-backend/app/main.py"),
                    role: s("FastAPI application entry point"),
                    evidence_id: s("sn-main"),
                },
                EntryPoint {
                    path: s("sentinel-ai-backend/app/detections/rules.py"),
                    role: s("Deterministic identity detection rules"),
                    evidence_id: s("sn-rules"),
                },
                EntryPoint {
                    path: s("sentinel-ai-backend/app/services/risk_intelligence.py"),
                    role: s("Risk evaluation service"),
                    evidence_id: s("sn-risk"),
                },
                EntryPoint {
                    path: s("sentinel-ai-backend/app/services/evidence_intelligence.py"),
                    role: s("Evidence coverage and intelligence service"),
                    evidence_id: s("sn-evidence"),
                },
                EntryPoint {
                    path: s("docs/EVENT_CONTRACT.md"),
                    role: s("The security-event contract new code must satisfy"),
                    evidence_id: s("sn-event-contract"),
                },
            ],
            setup: vec![
                SetupCommand {
                    command: s("cd sentinel-ai-backend && bash scripts/setup_postgres.sh"),
                    description: s("Create a local PostgreSQL 16 database"),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s(
                        "Platform-specific shell script; written for a Unix-like shell and not reviewed line by line.",
                    )),
                },
                SetupCommand {
                    command: s("pip install -e \".[dev]\""),
                    description: s("Install the backend and its development extras"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("cp .env.example .env"),
                    description: s("Create local configuration"),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s(
                        "`.env.example` exists in `sentinel-ai-backend/` at the pinned commit.",
                    )),
                },
                SetupCommand {
                    command: s("alembic upgrade head"),
                    description: s("Create the 18 schema tables"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("python -m app.ingestion.run"),
                    description: s("Load the 15 fictional datasets idempotently"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("uvicorn app.main:app --reload"),
                    description: s("Run the API"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
            ],
            environment: vec![
                EnvironmentVariable {
                    name: s("DATABASE_URL"),
                    purpose: s("PostgreSQL connection string"),
                    required: true,
                    example_value: s(
                        "postgresql+psycopg://USER:PASSWORD@localhost:5432/sentinel_ai",
                    ),
                },
                EnvironmentVariable {
                    name: s("JWT_SECRET"),
                    purpose: s("Session token signing key"),
                    required: true,
                    example_value: s("<generate a local random value>"),
                },
            ],
            testing: vec![
                TestCommand {
                    command: s("cd sentinel-ai-backend && pytest"),
                    scope: s(
                        "Backend integration tests; the README reports 628 passed / 2 skipped in CI",
                    ),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s(
                        "The counts are the repository's claim, not a result reproduced by this portfolio.",
                    )),
                },
                TestCommand {
                    command: s("TEST_DATABASE_URL=postgresql://... pytest"),
                    scope: s("Same suite against PostgreSQL 16"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
            ],
            limitations: vec![
                s(
                    "Requires PostgreSQL and seeded datasets; a clean local setup was not executed in this audit.",
                ),
                s(
                    "Detection rules are tested on synthetic fixtures; the README reports a documented negative result on real red-team data.",
                ),
                s("The investigation workflow and grounded AI answers are declared not built yet."),
                s("All datasets are fictional demo data and must be treated as such."),
            ],
            first_task_id: s("task-sentinel-event-contract-test"),
            onboarding_status: OnboardingStatus::RequiresExternalService,
            onboarding_status_detail: s(
                "Repository paths and commands were verified to exist at the pinned commit. A clean setup requires PostgreSQL 16 and seeded demo data, which this audit did not provision, so setup is not claimed as verified.",
            ),
            source_core_capsule_ids: Vec::new(),
            evidence_ids: vec![
                s("sn-main"),
                s("sn-rules"),
                s("sn-risk"),
                s("sn-evidence"),
                s("sn-event-contract"),
                s("sn-progress"),
                s("sn-pyproject"),
            ],
        },
        ProjectHandoff {
            project_id: HandoffProjectId::EaFc,
            display_name: s("EA FC Intelligence"),
            repository: eafc.url.clone(),
            audited_commit: eafc.commit.clone(),
            license: s(
                "Not resolved during this audit — check the repository before redistributing",
            ),
            language: s("Python 3.12+ backend (FastAPI), React 18 + Vite frontend"),
            purpose: s(
                "A tactical analysis and squad-optimisation platform for EA SPORTS FC. A frozen deterministic recommendation engine decomposes player suitability into explicit weighted components, while an optional AI coach is restricted to verified tool calls and explanation.",
            ),
            system_context: s(
                "Deterministic football engines own the maths; the LLM layer is retrievable and explainable but not authoritative. The repository publishes an implemented/experimental/planned table and treats that table as the contract.",
            ),
            architecture: vec![
                ArchitectureItem {
                    name: s("Frozen recommendation engine"),
                    description: s(
                        "V3.2.1 scores players through named components (overall, position, attribute, tactical, playstyle, team fit) rather than an opaque model, with strict FC26/FC27 isolation.",
                    ),
                },
                ArchitectureItem {
                    name: s("Squad and decision engines"),
                    description: s(
                        "Lineup solving, cohesion rules, counterfactual replay with hindsight stripped, and bounded uncertainty.",
                    ),
                },
                ArchitectureItem {
                    name: s("Computer vision baseline"),
                    description: s(
                        "PyAV decoding, pitch homography and ByteTrack association, with a classical HSV contour baseline and no bundled ONNX detector weights.",
                    ),
                },
                ArchitectureItem {
                    name: s("Hybrid coach"),
                    description: s(
                        "Typed tool handlers over validated data, with deterministic offline fallbacks and circuit breakers around free-tier providers.",
                    ),
                },
            ],
            directories: vec![
                DirectoryEntry {
                    path: s("backend"),
                    purpose: s("FastAPI application, engines, CV training harness and tests"),
                },
                DirectoryEntry {
                    path: s("backend/tests"),
                    purpose: s("Golden fixtures, phase suites, security and integration tests"),
                },
                DirectoryEntry {
                    path: s("backend/cv_training"),
                    purpose: s("Dataset manifest, evaluation and YOLOX export harness"),
                },
                DirectoryEntry {
                    path: s("frontend"),
                    purpose: s("React 18 + Vite workspace"),
                },
                DirectoryEntry {
                    path: s("docs"),
                    purpose: s("Architecture, known limitations, roadmap and security notes"),
                },
                DirectoryEntry {
                    path: s("scripts"),
                    purpose: s("Database setup and dataset ingestion scripts"),
                },
            ],
            entry_points: vec![
                EntryPoint {
                    path: s("backend/tests/test_golden_fixtures_v3_2.py"),
                    role: s("Pins the frozen recommendation engine's expected outputs"),
                    evidence_id: s("ea-golden-tests"),
                },
                EntryPoint {
                    path: s("docs/ARCHITECTURE.md"),
                    role: s("System topology and the frozen V3.2.1 maths"),
                    evidence_id: s("ea-arch"),
                },
                EntryPoint {
                    path: s("docs/KNOWN_LIMITATIONS.md"),
                    role: s("Declared engineering and data constraints"),
                    evidence_id: s("ea-limits"),
                },
                EntryPoint {
                    path: s("backend/requirements.txt"),
                    role: s(
                        "Backend dependency list (NumPy, Pandas, SciPy, scikit-learn, OpenCV, PyAV)",
                    ),
                    evidence_id: s("ea-requirements"),
                },
            ],
            setup: vec![
                SetupCommand {
                    command: s("cp .env.example .env"),
                    description: s(
                        "Create local configuration, then set JWT_SECRET and DATABASE_URL",
                    ),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s(
                        "`.env.example` exists at the repository root at the pinned commit. Secrets must never be committed.",
                    )),
                },
                SetupCommand {
                    command: s("pip install -r backend/requirements.txt"),
                    description: s("Install backend dependencies"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("DATABASE_URL=postgresql://... python scripts/setup_database.py"),
                    description: s(
                        "Create the schema, apply migrations 002–018 and seed reference data",
                    ),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("uvicorn backend.api.main:app --port 8000"),
                    description: s("Run the API"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
                SetupCommand {
                    command: s("cd frontend && npm install && npm run dev"),
                    description: s("Run the Vite frontend on :5173 with /api proxied to :8000"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
            ],
            environment: vec![
                EnvironmentVariable {
                    name: s("DATABASE_URL"),
                    purpose: s("PostgreSQL 16 connection string"),
                    required: true,
                    example_value: s("postgresql://USER:PASSWORD@localhost:5432/eafc_intelligence"),
                },
                EnvironmentVariable {
                    name: s("JWT_SECRET"),
                    purpose: s("Session token signing key"),
                    required: true,
                    example_value: s("<generate a local random value>"),
                },
                EnvironmentVariable {
                    name: s("GEMINI_API_KEY"),
                    purpose: s("Optional free-tier AI coach provider"),
                    required: false,
                    example_value: s("<your own key, never committed>"),
                },
                EnvironmentVariable {
                    name: s("REDIS_URL"),
                    purpose: s("Optional shared multi-worker rate limiting"),
                    required: false,
                    example_value: s("redis://localhost:6379/0"),
                },
            ],
            testing: vec![
                TestCommand {
                    command: s(
                        "pytest -p no:cacheprovider -q backend/tests/test_golden_fixtures_v3_2.py backend/tests/test_security.py",
                    ),
                    scope: s("Golden recommendation fixtures and security regressions"),
                    status: SetupCommandStatus::Reviewed,
                    note: Some(s("Documented command set; not executed during this audit.")),
                },
                TestCommand {
                    command: s("cd frontend && npx tsc --noEmit && npx vitest run --run"),
                    scope: s("Frontend types and unit tests"),
                    status: SetupCommandStatus::Reviewed,
                    note: None,
                },
            ],
            limitations: vec![
                s(
                    "Requires PostgreSQL 16 and (optionally) Redis; setup was reviewed, not executed here.",
                ),
                s(
                    "No trained `fc_detector.onnx` weights are bundled, so the DNN detector path is unavailable offline.",
                ),
                s(
                    "Quantitative CV proxy metrics come from a calibrated synthetic geometry sequence, not human-annotated broadcast footage.",
                ),
                s(
                    "The README declares one pre-existing test failure on databases lacking the FC27 staging schema.",
                ),
                s(
                    "No licence file was confirmed at the pinned commit, so redistribution rights are unresolved.",
                ),
            ],
            first_task_id: s("task-eafc-identity-conflict"),
            onboarding_status: OnboardingStatus::RequiresExternalService,
            onboarding_status_detail: s(
                "Documented commands and paths were read at the pinned commit. A clean setup needs PostgreSQL 16 and migration state that this audit did not provision, so setup is not claimed as verified.",
            ),
            source_core_capsule_ids: Vec::new(),
            evidence_ids: vec![
                s("ea-golden-tests"),
                s("ea-arch"),
                s("ea-limits"),
                s("ea-requirements"),
                s("ea-readme"),
            ],
        },
    ]
});

pub fn get_project_handoff(project_id: HandoffProjectId) -> Option<&'static ProjectHandoff> {
    PROJECT_HANDOFFS.iter().find(|p| p.project_id == project_id)
}

const WITHHOLD_REASON: &str = "Withheld: no candidate-authored statement and no approval on file.";

pub static OWNERSHIP_RECORDS: LazyLock<Vec<OwnershipRecord>> = LazyLock::new(|| {
    vec![
        OwnershipRecord {
            id: s("own-racemind-strategy"),
            project_id: HandoffProjectId::Racemind,
            title: s("Pit-window and undercut strategy surface"),
            problem: String::new(),
            responsibility: String::new(),
            attribution: vec![AttributionKind::Unknown],
            candidate_approved: false,
            source_evidence_ids: vec![s("rm-pitwindow"), s("rm-undercut"), s("rm-test-strategy")],
            limitations: vec![
                s(
                    "The pinned repository description declares the software is AI-assisted. That is repository metadata, not a per-contribution disclosure.",
                ),
                s(
                    "No upstream test imports `backend/strategy/undercut.py`, so test existence cannot support authorship here.",
                ),
            ],
            verification_state: OwnershipVerificationState::CommitSupported,
            publication_state: PublicationState::AwaitingReview,
            withholding_reason: s(WITHHOLD_REASON),
        },
        OwnershipRecord {
            id: s("own-racemind-telemetry"),
            project_id: HandoffProjectId::Racemind,
            title: s("UDP telemetry transport and packet-routing boundary"),
            problem: String::new(),
            responsibility: String::new(),
            attribution: vec![AttributionKind::Unknown],
            candidate_approved: false,
            source_evidence_ids: vec![s("rm-udp"), s("rm-router"), s("rm-replay")],
            limitations: vec![s(
                "The transport is real; per-year byte decoding is an explicit stub. A record must not imply live game decoding.",
            )],
            verification_state: OwnershipVerificationState::CommitSupported,
            publication_state: PublicationState::AwaitingReview,
            withholding_reason: s(WITHHOLD_REASON),
        },
        OwnershipRecord {
            id: s("own-sentinel-detection"),
            project_id: HandoffProjectId::Sentinel,
            title: s("Deterministic identity detection rules and event contract"),
            problem: String::new(),
            responsibility: String::new(),
            attribution: vec![AttributionKind::Unknown],
            candidate_approved: false,
            source_evidence_ids: vec![s("sn-rules"), s("sn-event-contract"), s("sn-risk")],
            limitations: vec![s(
                "Rules are evaluated on synthetic fixtures; the repository reports a documented negative result on real red-team data.",
            )],
            verification_state: OwnershipVerificationState::CommitSupported,
            publication_state: PublicationState::AwaitingReview,
            withholding_reason: s(WITHHOLD_REASON),
        },
        OwnershipRecord {
            id: s("own-eafc-engine"),
            project_id: HandoffProjectId::EaFc,
            title: s("Frozen V3.2.1 player suitability engine"),
            problem: String::new(),
            responsibility: String::new(),
            attribution: vec![AttributionKind::Unknown],
            candidate_approved: false,
            source_evidence_ids: vec![s("ea-golden-tests"), s("ea-arch"), s("ea-limits")],
            limitations: vec![s(
                "Golden fixtures prove the engine's outputs are pinned; they do not prove who authored the scoring weights.",
            )],
            verification_state: OwnershipVerificationState::TestSupported,
            publication_state: PublicationState::AwaitingReview,
            withholding_reason: s(WITHHOLD_REASON),
        },
        OwnershipRecord {
            id: s("own-portfolio-sourcecore"),
            project_id: HandoffProjectId::Portfolio,
            title: s("SourceCore pinned-source execution vault"),
            problem: String::new(),
            responsibility: String::new(),
            attribution: vec![AttributionKind::Unknown],
            candidate_approved: false,
            source_evidence_ids: vec![
                s("pf-sourcecore-arch"),
                s("pf-sourcecore-report"),
                s("pf-sourcecore-tests"),
            ],
            limitations: vec![
                s(
                    "Conformance tests prove the browser runtime matches native CPython for two modules. They prove nothing about personal authorship.",
                ),
                s(
                    "Development tooling used to build this feature has not been disclosed by the candidate.",
                ),
            ],
            verification_state: OwnershipVerificationState::TestSupported,
            publication_state: PublicationState::AwaitingReview,
            withholding_reason: s(WITHHOLD_REASON),
        },
    ]
});

pub fn evaluate_ownership_publication(record: &OwnershipRecord) -> PublicationDecision {
    let mut reasons = Vec::new();
    if record.publication_state != PublicationState::Published {
        reasons.push(format!(
            "publication state is {:?}",
            record.publication_state
        ));
    }
    if !record.candidate_approved {
        reasons.push(s("candidate approval is missing"));
    }
    if record.responsibility.trim().is_empty() {
        reasons.push(s("no candidate-authored responsibility statement"));
    }
    if record.problem.trim().is_empty() {
        reasons.push(s("no candidate-authored problem statement"));
    }
    if record.attribution.is_empty() {
        reasons.push(s("no attribution classification"));
    }
    if record.attribution.contains(&AttributionKind::Unknown) {
        reasons.push(s(
            "attribution is still UNKNOWN, so no authorship may be claimed",
        ));
    }
    if record.source_evidence_ids.is_empty() {
        reasons.push(s("no revision-pinned evidence"));
    }
    PublicationDecision {
        publishable: reasons.is_empty(),
        reasons,
    }
}

pub fn is_renderable_ownership(record: &OwnershipRecord) -> bool {
    evaluate_ownership_publication(record).publishable
}

pub fn get_ownership_record(id: &str) -> Option<&'static OwnershipRecord> {
    OWNERSHIP_RECORDS.iter().find(|r| r.id == id)
}

pub fn get_published_ownership_records() -> Vec<&'static OwnershipRecord> {
    OWNERSHIP_RECORDS
        .iter()
        .filter(|r| is_renderable_ownership(r))
        .collect()
}

pub fn get_withheld_ownership_records() -> Vec<(&'static OwnershipRecord, Vec<String>)> {
    OWNERSHIP_RECORDS
        .iter()
        .filter(|r| !is_renderable_ownership(r))
        .map(|r| (r, evaluate_ownership_publication(r).reasons))
        .collect()
}

pub static DECISION_RECORDS: LazyLock<Vec<EngineeringDecisionRecord>> = LazyLock::new(|| {
    vec![
        EngineeringDecisionRecord {
            id: s("decision-racemind-packet-decoding"),
            project_id: HandoffProjectId::Racemind,
            title: s("Fail closed on unknown telemetry byte layouts"),
            context: s(
                "RaceMind ingests UDP packets from several Codemasters F1 titles. Each game year changes the binary packet layout, and the transport layer is shared across all of them.",
            ),
            constraints: vec![
                s(
                    "A wrong byte offset does not throw — it silently produces plausible but incorrect telemetry.",
                ),
                s("No packet captures existed for every supported title and year."),
                s(
                    "The transport, queue and dispatch path had to remain usable without the per-year decoders.",
                ),
            ],
            alternatives: vec![
                DecisionAlternative {
                    id: s("guess-layouts"),
                    title: s("Implement plausible byte layouts for each title/year"),
                    advantages: vec![
                        s(
                            "Would make live ingestion appear complete for every advertised provider.",
                        ),
                        s("No additional hardware or capture files required to start."),
                    ],
                    disadvantages: vec![
                        s(
                            "Unverifiable offsets would pass arbitrary values into the strategy engine.",
                        ),
                        s(
                            "Failures would surface as bad strategy calls rather than as a clear unsupported-format error.",
                        ),
                    ],
                    risks: vec![
                        s(
                            "Silent numerical corruption is the worst failure mode in a race-strategy tool.",
                        ),
                        s("Future contributors would assume the decoders had been validated."),
                    ],
                    evidence_ids: vec![s("rm-router"), s("rm-backend-readme")],
                },
                DecisionAlternative {
                    id: s("registered-stubs"),
                    title: s(
                        "Register explicit NotImplementedError stubs and keep the transport real",
                    ),
                    advantages: vec![
                        s("Unsupported formats fail loudly and immediately."),
                        s("The tested transport, replay and recorder paths remain usable today."),
                        s("Documents exactly what is missing for the next engineer."),
                    ],
                    disadvantages: vec![
                        s("Live per-year ingestion is unavailable until captures exist."),
                        s("The project looks less complete than a guessed implementation would."),
                    ],
                    risks: vec![s(
                        "A stub can be mistaken for a bug by someone who has not read `packet_router.py`.",
                    )],
                    evidence_ids: vec![s("rm-router"), s("rm-backend-readme"), s("rm-udp")],
                },
            ],
            selected_alternative_id: s("registered-stubs"),
            rationale: s(
                "The repository README states that per-year byte decoding was intentionally left as a registered NotImplementedError stub rather than a guess, and points at `telemetry/packet_router.py` for the reasoning. A loudly unsupported format is preferable to silently wrong telemetry in a system whose outputs are numerical strategy calls.",
            ),
            rationale_provenance: DecisionRationaleProvenance::RepositoryDocumented,
            consequences: vec![
                s("Transport, replay and recording are independently testable and tested."),
                s(
                    "The project cannot claim live support for a game year until a capture-backed decoder is written.",
                ),
                s(
                    "The boundary is discoverable in one file instead of being spread across decoders.",
                ),
            ],
            reconsideration_conditions: vec![
                s("A reviewed packet capture exists for a specific title and year."),
                s("A decoder can be checked field-by-field against recorded session data."),
                s(
                    "The strategy engine can reject implausible telemetry ranges as a second line of defence.",
                ),
            ],
            attribution_status: s(
                "Rationale quoted from committed repository documentation. It is not a candidate statement and no authorship is claimed.",
            ),
            candidate_approved: false,
            evidence_ids: vec![s("rm-router"), s("rm-backend-readme"), s("rm-udp")],
            publication_state: PublicationState::Published,
        },
        EngineeringDecisionRecord {
            id: s("decision-racemind-pit-loss"),
            project_id: HandoffProjectId::Racemind,
            title: s("Cancel pit-lane loss instead of modelling it per circuit"),
            context: s(
                "The undercut comparison asks whether stopping first gains enough lap time before the rival stops. Pit-lane transit loss differs by circuit, safety-car state and pit-box position.",
            ),
            constraints: vec![
                s("The module must be a small, deterministic function with inspectable inputs."),
                s(
                    "Both cars are assumed to stop within the comparison window, so both pay a stop.",
                ),
                s("Per-circuit pit-loss data was not available as a verified table."),
            ],
            alternatives: vec![
                DecisionAlternative {
                    id: s("per-circuit-loss"),
                    title: s("Model pit-lane loss explicitly per circuit and flag state"),
                    advantages: vec![
                        s(
                            "Would capture real differences between circuits and safety-car conditions.",
                        ),
                        s("Could be calibrated from timing data where available."),
                    ],
                    disadvantages: vec![
                        s("Adds inputs that cannot be verified from the repository alone."),
                        s("A single uncalibrated constant can dominate the entire comparison."),
                    ],
                    risks: vec![s(
                        "False precision: a modelled loss that looks authoritative but is guessed.",
                    )],
                    evidence_ids: vec![s("rm-undercut"), s("rm-pitwindow")],
                },
                DecisionAlternative {
                    id: s("cancel-loss"),
                    title: s("Compare the fresh-tyre margin and state that pit loss cancels"),
                    advantages: vec![
                        s("Keeps the function honest about what it actually computes."),
                        s("The assumption is explicit and can be tested at its boundary."),
                        s(
                            "Pit-stop timing remains a separate concern rather than a hidden constant.",
                        ),
                    ],
                    disadvantages: vec![
                        s("Cannot answer questions where one car stops and the other does not."),
                        s("Understates differences on circuits with unusual pit lanes."),
                    ],
                    risks: vec![s(
                        "A reader may assume the function models the whole pit decision when it models one component.",
                    )],
                    evidence_ids: vec![s("rm-undercut"), s("rm-pitwindow")],
                },
            ],
            selected_alternative_id: s("cancel-loss"),
            rationale: s(
                "This is a retrospective reading of the implementation and its published contract, not a recorded design meeting. The executed module compares the accumulated fresh-tyre advantage against the current gap; because both cars are assumed to stop, pit loss cancels out. The SourceCore capsule manifest states the same assumption as a limitation.",
            ),
            rationale_provenance: DecisionRationaleProvenance::RetrospectiveAnalysis,
            consequences: vec![
                s(
                    "The function is small enough to execute in a browser runtime and compare against native CPython.",
                ),
                s("Its result is a strategy component, not a complete pit call."),
                s(
                    "The limitation is visible at the point of use rather than buried in documentation.",
                ),
            ],
            reconsideration_conditions: vec![
                s("Verified per-circuit pit-loss data becomes available."),
                s("The model needs to represent a one-stop-versus-no-stop comparison."),
                s("Safety-car pit loss must be distinguished from green-flag loss."),
            ],
            attribution_status: s(
                "Retrospective analysis assembled from code and the SourceCore capsule contract. Not a candidate statement.",
            ),
            candidate_approved: false,
            evidence_ids: vec![s("rm-undercut"), s("rm-pitwindow")],
            publication_state: PublicationState::Published,
        },
        EngineeringDecisionRecord {
            id: s("decision-portfolio-original-execution"),
            project_id: HandoffProjectId::Portfolio,
            title: s("Execute the pinned original Python instead of porting it to JavaScript"),
            context: s(
                "The portfolio wanted to prove that algorithm demonstrations run real engineering code. A JavaScript re-implementation would be easier to ship and impossible to distinguish from a mock-up.",
            ),
            constraints: vec![
                s("No server-side execution: the portfolio is statically hosted."),
                s("No arbitrary visitor code, no repository fetching and no package installation."),
                s("The runtime payload must not affect initial page load."),
                s(
                    "Only standard-library modules can be executed without an audited package layer.",
                ),
            ],
            alternatives: vec![
                DecisionAlternative {
                    id: s("js-port"),
                    title: s("Port the algorithm to TypeScript and label it verified"),
                    advantages: vec![
                        s("Small payload and instant execution on every device."),
                        s("Full control of the implementation."),
                    ],
                    disadvantages: vec![
                        s("The executed code is no longer the original source."),
                        s("A port can silently diverge while still producing plausible numbers."),
                    ],
                    risks: vec![s(
                        "The strongest possible claim would rest on the weakest possible evidence.",
                    )],
                    evidence_ids: vec![s("pf-sourcecore-arch")],
                },
                DecisionAlternative {
                    id: s("recorded-replay"),
                    title: s("Ship recorded outputs and a replay player"),
                    advantages: vec![
                        s("Cheapest option and no runtime risk."),
                        s("Already a legitimate provenance tag elsewhere in the portfolio."),
                    ],
                    disadvantages: vec![
                        s("Cannot respond to new inputs."),
                        s("A replay is not execution and must be labelled as such."),
                    ],
                    risks: vec![s(
                        "Visitors may read a replay as a live run if the label is weak.",
                    )],
                    evidence_ids: vec![s("pf-sourcecore-report")],
                },
                DecisionAlternative {
                    id: s("pyodide"),
                    title: s("Run the pinned module in a WebAssembly CPython runtime"),
                    advantages: vec![
                        s("The bytes that execute are the audited bytes."),
                        s(
                            "Native reference vectors can be generated from the same commit and compared field by field.",
                        ),
                        s("No JavaScript re-implementation exists to drift."),
                    ],
                    disadvantages: vec![
                        s("A cold start of several seconds and a multi-megabyte lazy payload."),
                        s("Standard-library-only unless a package layer is audited and added."),
                    ],
                    risks: vec![
                        s("A digest stored in the same bundle is not independent proof of origin."),
                        s("One function does not demonstrate the whole repository."),
                    ],
                    evidence_ids: vec![
                        s("pf-sourcecore-arch"),
                        s("pf-sourcecore-report"),
                        s("pf-sourcecore-tests"),
                    ],
                },
            ],
            selected_alternative_id: s("pyodide"),
            rationale: s(
                "The committed SourceCore architecture and implementation report state the trade-off explicitly: execution is lazy-loaded only on an explicit run, the worker ignores source sent over the message channel, and output is compared to native CPython vectors at 1e-9. Where execution is unavailable, the portfolio shows a source link and a labelled reference result instead.",
            ),
            rationale_provenance: DecisionRationaleProvenance::RepositoryDocumented,
            consequences: vec![
                s(
                    "Two capsules are executable; Sentinel and VyaparPulse remain SOURCE_ONLY with no run button.",
                ),
                s("Cold start is measured in seconds; warm execution is tens of milliseconds."),
                s("Conformance is verified for 13 approved fixtures, not for arbitrary input."),
            ],
            reconsideration_conditions: vec![
                s("The runtime payload proves too costly on mid-range mobile devices."),
                s("A capsule requires a third-party package such as NumPy."),
                s("Subresource integrity can be added to the CDN runtime assets."),
            ],
            attribution_status: s(
                "Rationale quoted from this portfolio's committed SourceCore documentation. Candidate approval of the personal framing is not on file.",
            ),
            candidate_approved: false,
            evidence_ids: vec![
                s("pf-sourcecore-arch"),
                s("pf-sourcecore-report"),
                s("pf-sourcecore-tests"),
            ],
            publication_state: PublicationState::Published,
        },
        EngineeringDecisionRecord {
            id: s("decision-handoff-withhold-claims"),
            project_id: HandoffProjectId::Portfolio,
            title: s("Withhold ownership claims until the candidate writes and approves them"),
            context: s(
                "Git history shows what changed and when. It cannot show who decided, who reviewed, or which parts were AI-assisted. A portfolio that infers authorship from commits would be inventing the very evidence it claims to provide.",
            ),
            constraints: vec![
                s(
                    "The feature must ship without the candidate's participation package being complete.",
                ),
                s("Recruiters still need something useful to inspect now."),
                s("AI assistance, where disclosed, must be representable without penalty."),
            ],
            alternatives: vec![
                DecisionAlternative {
                    id: s("infer-from-git"),
                    title: s(
                        "Infer contribution narratives from commit authorship and publish them",
                    ),
                    advantages: vec![
                        s("Produces a rich, immediate ownership story."),
                        s("Requires no candidate work."),
                    ],
                    disadvantages: vec![
                        s(
                            "Commit authorship is not a statement about design responsibility or review.",
                        ),
                        s("Directly conflicts with the feature's own integrity rules."),
                    ],
                    risks: vec![s(
                        "One challenged claim would invalidate every other claim on the page.",
                    )],
                    evidence_ids: vec![s("pf-handoff-policy")],
                },
                DecisionAlternative {
                    id: s("withhold"),
                    title: s(
                        "Publish verified source facts; withhold personal claims until approved",
                    ),
                    advantages: vec![
                        s("Every rendered statement is defensible under inspection."),
                        s(
                            "The withholding is itself visible, so absence is not mistaken for evidence.",
                        ),
                        s(
                            "The candidate can add statements later without changing the architecture.",
                        ),
                    ],
                    disadvantages: vec![
                        s("The ledger launches with zero published personal claims."),
                        s("The experience is less persuasive until the candidate participates."),
                    ],
                    risks: vec![s(
                        "A visitor may read the empty ledger as a lack of contribution rather than a policy.",
                    )],
                    evidence_ids: vec![s("pf-handoff-policy"), s("pf-handoff-tests")],
                },
            ],
            selected_alternative_id: s("withhold"),
            rationale: s(
                "The publication policy and its tests enforce this mechanically: a record is renderable only when it is PUBLISHED, candidate-approved, carries a non-UNKNOWN attribution and has revision-pinned evidence. The ledger therefore shows an evidence inventory plus an explicit explanation of what is withheld and why.",
            ),
            rationale_provenance: DecisionRationaleProvenance::RepositoryDocumented,
            consequences: vec![
                s("The ownership ledger reports zero published claims at launch."),
                s("Recruiters can still inspect paths, commits and executable capsules."),
                s("Candidate participation is a documented dependency, not a hidden one."),
            ],
            reconsideration_conditions: vec![
                s("The candidate supplies and approves statements for a project."),
                s("A collaborator consents to being named."),
                s("A dispute process exists for challenged attributions."),
            ],
            attribution_status: s(
                "This portfolio's own publication rule, documented in code and tests. It is a policy decision, not a claim about the candidate's past work.",
            ),
            candidate_approved: false,
            evidence_ids: vec![s("pf-handoff-policy"), s("pf-handoff-tests")],
            publication_state: PublicationState::Published,
        },
    ]
});

pub fn get_decision_record(id: &str) -> Option<&'static EngineeringDecisionRecord> {
    DECISION_RECORDS.iter().find(|r| r.id == id)
}

pub fn get_decisions_for_project(
    project_id: HandoffProjectId,
) -> Vec<&'static EngineeringDecisionRecord> {
    DECISION_RECORDS
        .iter()
        .filter(|r| r.project_id == project_id)
        .collect()
}

pub fn get_selected_alternative(
    record: &EngineeringDecisionRecord,
) -> Option<&DecisionAlternative> {
    record
        .alternatives
        .iter()
        .find(|a| a.id == record.selected_alternative_id)
}

pub static REVIEW_CASES: LazyLock<Vec<EngineeringReviewCase>> = LazyLock::new(|| {
    vec![
        EngineeringReviewCase {
            id: s("review-mission-budget"),
            project_id: HandoffProjectId::Portfolio,
            title: s("The mission compiler could breach the visitor's time budget"),
            case_type: ReviewCaseType::EducationalExercise,
            category: ReviewCategory::TestQuality,
            requirement: s(
                "A compiled RoleForge mission must fit inside the visitor's selected budget: 90 s, 300 s or 600 s. The budget is the promise that makes the mission usable.",
            ),
            before_commit: None,
            after_commit: None,
            source_paths: vec![
                s("lib/roleforge/missionCompiler.ts"),
                s("tests/roleforge.test.ts"),
            ],
            findings: vec![
                s(
                    "The greedy selector used `willFit || selectedSteps.length === 0`, so the highest-scoring step was always taken even when it alone exceeded the budget.",
                ),
                s(
                    "The regression test asserted `totalDurationSeconds <= budget * 1.15`, which tolerates a 15% overshoot — exactly the defect it was meant to catch.",
                ),
                s(
                    "A test that passes with the bug present is test-quality evidence, not correctness evidence.",
                ),
            ],
            review_reasoning: vec![
                s(
                    "The requirement is a hard ceiling, not a target, so a tolerance multiplier is the first warning sign.",
                ),
                s(
                    "Reading the selection loop showed two independent escape hatches: the `length === 0` clause and the tolerant assertion.",
                ),
                s(
                    "The fix has to remove the compiler's escape hatch and tighten the assertion, otherwise either one alone leaves the promise unenforced.",
                ),
            ],
            corrective_approach: s(
                "Take a candidate only when it fits the remaining budget. Keep deterministic ordering so behaviour is reproducible. Replace the 1.15 tolerance with a strict ceiling and add a regression test that fails if any step is selected past the budget.",
            ),
            before: CodeExcerpt {
                label: s("Selection loop — the first step always bypasses the budget"),
                language: s("typescript"),
                source_path: s("lib/roleforge/missionCompiler.ts"),
                evidence_id: s("pf-mission-compiler"),
                code: s(
                    "const willFit = accumulatedTime + item.candidate.estimatedDurationSeconds <= budgetSeconds;\n\n// Always take at least the highest-scoring step\nif (willFit || selectedSteps.length === 0) {\n  selectedSteps.push({ /* ...step... */ });\n  accumulatedTime += item.candidate.estimatedDurationSeconds;\n}",
                ),
            },
            after: CodeExcerpt {
                label: s("Selection loop — a step that does not fit is never selected"),
                language: s("typescript"),
                source_path: s("lib/roleforge/missionCompiler.ts"),
                evidence_id: s("pf-mission-compiler"),
                code: s(
                    "const willFit = accumulatedTime + item.candidate.estimatedDurationSeconds <= budgetSeconds;\n\n// A mission that breaches its budget is worse than a shorter mission.\nif (willFit) {\n  selectedSteps.push({ /* ...step... */ });\n  accumulatedTime += item.candidate.estimatedDurationSeconds;\n}",
                ),
            },
            test_evidence_ids: vec![s("pf-roleforge-tests")],
            candidate_explanation: None,
            limitations: vec![
                s(
                    "Duration estimates are authored constants per step, not measured walk times; the budget can only be as accurate as those estimates.",
                ),
                s(
                    "The UI does not currently warn when zero steps fit a hypothetical budget below 25 seconds.",
                ),
            ],
            publication_state: PublicationState::Published,
            provenance_note: s(
                "Reproduced from the audited working tree at d943caf, where the defect was live. Corrected on this feature branch. Not labelled VERIFIED_HISTORICAL because no commit pair isolates the change and no pre-fix failing test was recorded.",
            ),
        },
        EngineeringReviewCase {
            id: s("review-dossier-commit-references"),
            project_id: HandoffProjectId::Portfolio,
            title: s("The hiring dossier cited commits and repositories that did not exist"),
            case_type: ReviewCaseType::EducationalExercise,
            category: ReviewCategory::EvidenceIntegrity,
            requirement: s(
                "Every repository link and commit SHA in a recruiter-facing document must resolve. A verification badge must correspond to evidence a reviewer can inspect.",
            ),
            before_commit: None,
            after_commit: None,
            source_paths: vec![s("lib/dossier/dossierData.ts"), s("tests/dossier.test.ts")],
            findings: vec![
                s(
                    "Commit references were 15-character hex strings such as `8f1a2c4e6b9d0f3`, which are not valid Git object names.",
                ),
                s(
                    "The dossier linked `https://github.com/T-Bone47/Live-F1-Telemetry`, which is not the canonical repository (`live-f1-intelligence`).",
                ),
                s(
                    "Likewise `VyaparPulse` was used where the canonical repository is `vyaparpulse-ai`.",
                ),
                s(
                    "Metrics carried `PRODUCTION_VERIFIED` and `BENCHMARK_PROVED` labels without any linked execution evidence or measurement record.",
                ),
                s(
                    "The existing test only checked the shape `/^[0-9a-f]{7,40}$/i`, which every fabricated string satisfied.",
                ),
            ],
            review_reasoning: vec![
                s(
                    "A regex that accepts 7–40 hex characters cannot distinguish a commit from a random string; the check was structural, not evidential.",
                ),
                s(
                    "The repository URL was inconsistent with the canonical registry used elsewhere in the same codebase — a cross-file contradiction.",
                ),
                s(
                    "A verification label is a claim, so the label set itself has to distinguish measured, documented and unverified values.",
                ),
            ],
            corrective_approach: s(
                "Derive every repository URL and commit SHA from the canonical project registry. Replace production/benchmark labels with an honest evidence scale (portfolio-measured, repository-documented, unverified). Strengthen the tests to require full 40-character SHAs, canonical repository URLs and a declared evidence level on every metric.",
            ),
            before: CodeExcerpt {
                label: s("A fabricated commit and a non-canonical repository"),
                language: s("typescript"),
                source_path: s("lib/dossier/dossierData.ts"),
                evidence_id: s("pf-dossier"),
                code: s(
                    "repoUrl: \"https://github.com/T-Bone47/Live-F1-Telemetry\",\ncommitSha: \"8f1a2c4e6b9d0f3\",\n// ...\nverificationLevel: \"PRODUCTION_VERIFIED\",",
                ),
            },
            after: CodeExcerpt {
                label: s("Canonical repository, full audited SHA, honest evidence level"),
                language: s("typescript"),
                source_path: s("lib/dossier/dossierData.ts"),
                evidence_id: s("pf-dossier"),
                code: s(
                    "repoUrl: \"https://github.com/T-Bone47/live-f1-intelligence\",\ncommitSha: \"975836a2df0e50f9d8be25005ad010168241f985\",\n// ...\nverificationLevel: \"REPOSITORY_DOCUMENTED\",",
                ),
            },
            test_evidence_ids: vec![s("pf-dossier-tests")],
            candidate_explanation: None,
            limitations: vec![
                s(
                    "Repository-documented metrics are still claims made by another repository; this portfolio has not reproduced them.",
                ),
                s(
                    "The audit verified URLs, commits and paths, not the numerical accuracy of the external projects' own reported figures.",
                ),
            ],
            publication_state: PublicationState::Published,
            provenance_note: s(
                "Observed directly in the audited working tree and corrected on this feature branch. Published as an educational exercise because the corrected state is not yet an isolated upstream commit.",
            ),
        },
        EngineeringReviewCase {
            id: s("review-onboarding-env-command"),
            project_id: HandoffProjectId::Portfolio,
            title: s("A handover instructed developers to copy a file that does not exist"),
            case_type: ReviewCaseType::EducationalExercise,
            category: ReviewCategory::Maintainability,
            requirement: s(
                "A developer handover must contain instructions a new engineer can actually execute. A command copied from a README is not verified until its inputs are checked.",
            ),
            before_commit: None,
            after_commit: None,
            source_paths: vec![
                s("backend/README.md"),
                s("docs/HANDOFF_RACEMIND_ONBOARDING.md"),
                s("lib/handoff/projectHandoffRegistry.ts"),
            ],
            findings: vec![
                s("RaceMind's README instructs `cp .env.example .env` during backend setup."),
                s(
                    "At the pinned commit neither the repository root nor `backend/` contains `.env.example`: both paths return HTTP 404 from raw.githubusercontent.com.",
                ),
                s(
                    "The README also declares the desktop app unbuilt while `apps/desktop/` contains Electron source, so the documentation and the tree already disagree.",
                ),
            ],
            review_reasoning: vec![
                s(
                    "Copying setup commands from documentation is how unverified instructions propagate.",
                ),
                s(
                    "The correct response is not to invent an example file in the handover: it is to mark the command blocked and publish the variables it needs.",
                ),
                s(
                    "This is a defect in an external repository. The portfolio must not 'fix' another project silently; it should describe the gap and propose the change as a task.",
                ),
            ],
            corrective_approach: s(
                "Classify the command BLOCKED in the handover, list the required environment variables with placeholder values, and add an upstream task to ship a real `.env.example` with no secrets. The handover's setup status stays COMMANDS_REVIEWED rather than claiming a clean setup.",
            ),
            before: CodeExcerpt {
                label: s("Documented command with a missing input"),
                language: s("bash"),
                source_path: s("backend/README.md"),
                evidence_id: s("rm-backend-readme"),
                code: s(
                    "cp .env.example .env   # then edit DATABASE_URL / SECRET_KEY for your machine",
                ),
            },
            after: CodeExcerpt {
                label: s("Handover marks the command blocked and publishes the variable contract"),
                language: s("typescript"),
                source_path: s("lib/handoff/projectHandoffRegistry.ts"),
                evidence_id: s("pf-handoff-policy"),
                code: s(
                    "{\n  command: \"cp .env.example .env\",\n  status: \"BLOCKED\",\n  note: \"No .env.example exists at the pinned commit. Create the file by hand using the variable table below.\",\n}",
                ),
            },
            test_evidence_ids: vec![s("pf-handoff-tests")],
            candidate_explanation: None,
            limitations: vec![
                s(
                    "The variable list was assembled from the README, pyproject and application configuration; it may be incomplete for optional integrations.",
                ),
                s(
                    "No upstream fix was made: modifying another repository was outside this task's authority.",
                ),
            ],
            publication_state: PublicationState::Published,
            provenance_note: s(
                "The broken command and the missing file were verified at the pinned external commit during this audit. The handover correction is part of this branch.",
            ),
        },
    ]
});

pub fn evaluate_review_case_publication(record: &EngineeringReviewCase) -> PublicationDecision {
    let mut reasons = Vec::new();
    if matches!(
        record.publication_state,
        PublicationState::Draft | PublicationState::Archived
    ) {
        reasons.push(format!(
            "publication state is {:?}",
            record.publication_state
        ));
    }
    if record.case_type == ReviewCaseType::VerifiedHistorical {
        if record.before_commit.is_none() || record.after_commit.is_none() {
            reasons.push(s(
                "verified historical case is missing a resolvable before/after commit",
            ));
        }
        if record.test_evidence_ids.is_empty() {
            reasons.push(s("verified historical case cites no test evidence"));
        }
    }
    if record.findings.is_empty() || record.corrective_approach.trim().is_empty() {
        reasons.push(s("case lacks findings or a corrective approach"));
    }
    if record.case_type == ReviewCaseType::EducationalExercise
        && record.provenance_note.trim().is_empty()
    {
        reasons.push(s("educational case must explain its provenance"));
    }
    PublicationDecision {
        publishable: reasons.is_empty(),
        reasons,
    }
}

pub fn get_review_case(id: &str) -> Option<&'static EngineeringReviewCase> {
    REVIEW_CASES.iter().find(|r| r.id == id)
}

pub static WALKTHROUGHS: LazyLock<Vec<WalkthroughRecord>> = LazyLock::new(|| {
    vec![
        WalkthroughRecord {
            id: s("walk-racemind-telemetry"),
            project_id: HandoffProjectId::Racemind,
            title: s("How RaceMind turns a UDP packet into a pit call"),
            subject: s("Telemetry pipeline and strategy engine, end to end"),
            status: RecordingStatus::NotRecorded,
            duration_target_seconds: 240,
            topics: vec![
                s("Telemetry transport"),
                s("Packet routing boundary"),
                s("Strategy inputs"),
                s("Known limitations"),
            ],
            chapters: vec![
                Chapter {
                    title: s("The provider abstraction"),
                    summary: s("Why one telemetry model sits in front of several game titles."),
                },
                Chapter {
                    title: s("Transport versus decoding"),
                    summary: s(
                        "What the UDP listener really guarantees, and where decoding stops.",
                    ),
                },
                Chapter {
                    title: s("From gap to decision"),
                    summary: s(
                        "How gap, fresh-tyre advantage and laps-to-stop become an undercut margin.",
                    ),
                },
                Chapter {
                    title: s("What the model cannot see"),
                    summary: s("Traffic, warm-up, safety cars and per-circuit pit loss."),
                },
            ],
            interview_questions: vec![
                s(
                    "How do you distinguish a transport defect from a decoder that was never implemented?",
                ),
                s("Which input would you instrument first if a strategy call looked wrong?"),
                s("Why is a stub preferable to a guessed byte layout here?"),
            ],
            source_paths: vec![
                s("backend/telemetry/udp_listener.py"),
                s("backend/strategy/undercut.py"),
                s("backend/strategy/pit_window.py"),
            ],
            video_url: None,
            captions_available: false,
            transcript: None,
            recorded_on: None,
            audited_commit: None,
            limitations: vec![s(
                "No recording supplied. The outline is not a substitute for the candidate's explanation.",
            )],
        },
        WalkthroughRecord {
            id: s("walk-sentinel-boundaries"),
            project_id: HandoffProjectId::Sentinel,
            title: s("Security boundaries and deterministic detection in Sentinel AI"),
            subject: s("Event contract, detection rules and evidence coverage"),
            status: RecordingStatus::NotRecorded,
            duration_target_seconds: 210,
            topics: vec![
                s("Security boundaries"),
                s("Event contract"),
                s("Detection rules"),
                s("Evidence coverage"),
            ],
            chapters: vec![
                Chapter {
                    title: s("Who can see what"),
                    summary: s("Per-record permissions and why the client is never trusted."),
                },
                Chapter {
                    title: s("The event contract"),
                    summary: s("What an event must carry before a rule may evaluate it."),
                },
                Chapter {
                    title: s("Deterministic rules"),
                    summary: s("Pre-registered contracts and synthetic fixtures."),
                },
                Chapter {
                    title: s("Negative results"),
                    summary: s(
                        "What the real-data evaluation did not catch, and why that is published.",
                    ),
                },
            ],
            interview_questions: vec![
                s("Which failure would be worse: a missed detection or an unreproducible one?"),
                s(
                    "How do you keep an append-only evidence store honest when an administrator has database access?",
                ),
                s("What would you need before trusting these rules on production identity data?"),
            ],
            source_paths: vec![
                s("sentinel-ai-backend/app/detections/rules.py"),
                s("docs/EVENT_CONTRACT.md"),
                s("docs/PROGRESS.md"),
            ],
            video_url: None,
            captions_available: false,
            transcript: None,
            recorded_on: None,
            audited_commit: None,
            limitations: vec![s(
                "No recording supplied. Sentinel's own README describes it as research software, not production.",
            )],
        },
        WalkthroughRecord {
            id: s("walk-eafc-identity"),
            project_id: HandoffProjectId::EaFc,
            title: s("Player identity, provenance and the frozen suitability engine"),
            subject: s("Canonical player identity and deterministic recommendation"),
            status: RecordingStatus::NotRecorded,
            duration_target_seconds: 240,
            topics: vec![
                s("Player identity"),
                s("Data provenance"),
                s("Weighted suitability"),
                s("Version isolation"),
            ],
            chapters: vec![
                Chapter {
                    title: s("Identity before ranking"),
                    summary: s("Why a player must resolve to one entity before scoring."),
                },
                Chapter {
                    title: s("Six explicit components"),
                    summary: s("Walking the frozen V3.2.1 weights instead of a black box."),
                },
                Chapter {
                    title: s("Version walls"),
                    summary: s("Keeping FC26 and FC27 data from contaminating each other."),
                },
                Chapter {
                    title: s("Licensing and data limits"),
                    summary: s(
                        "What may not be redistributed, and what the CV baseline can and cannot claim.",
                    ),
                },
            ],
            interview_questions: vec![
                s(
                    "How do you detect that two records are the same player without a shared identifier?",
                ),
                s(
                    "Which component weight would you challenge first, and what evidence would change your mind?",
                ),
                s("How do you keep a 'frozen' engine frozen while data keeps arriving?"),
            ],
            source_paths: vec![
                s("backend/tests/test_golden_fixtures_v3_2.py"),
                s("docs/ARCHITECTURE.md"),
                s("docs/KNOWN_LIMITATIONS.md"),
            ],
            video_url: None,
            captions_available: false,
            transcript: None,
            recorded_on: None,
            audited_commit: None,
            limitations: vec![
                s("No recording supplied."),
                s("Restricted game datasets must not be redistributed in any recording."),
            ],
        },
        WalkthroughRecord {
            id: s("walk-portfolio-evidence"),
            project_id: HandoffProjectId::Portfolio,
            title: s("Separating execution, simulation and evidence in the Engineering Frontier"),
            subject: s("How this portfolio avoids pretending"),
            status: RecordingStatus::NotRecorded,
            duration_target_seconds: 300,
            topics: vec![
                s("Execution modes"),
                s("SourceCore"),
                s("Conformance"),
                s("Ownership ethics"),
            ],
            chapters: vec![
                Chapter {
                    title: s("Three kinds of demonstration"),
                    summary: s("Live execution, recorded replay and educational reconstruction."),
                },
                Chapter {
                    title: s("Pinned source execution"),
                    summary: s(
                        "Why the browser runs the original Python and compares to native CPython.",
                    ),
                },
                Chapter {
                    title: s("What conformance does not prove"),
                    summary: s("Digests, coverage and the limits of self-attestation."),
                },
                Chapter {
                    title: s("Ownership and AI disclosure"),
                    summary: s("Why this handover withholds claims it cannot support."),
                },
            ],
            interview_questions: vec![
                s("Where is the line between a demonstration and a claim?"),
                s("How would you attack this portfolio's evidence model?"),
                s("What should a recruiter distrust here?"),
            ],
            source_paths: vec![
                s("docs/SOURCECORE_ARCHITECTURE.md"),
                s("lib/handoff/publicationPolicy.ts"),
            ],
            video_url: None,
            captions_available: false,
            transcript: None,
            recorded_on: None,
            audited_commit: None,
            limitations: vec![s(
                "No recording supplied. The written architecture documents are the current substitute.",
            )],
        },
    ]
});

pub fn evaluate_walkthrough_publication(record: &WalkthroughRecord) -> PublicationDecision {
    let mut reasons = Vec::new();
    if record.status != RecordingStatus::Published {
        reasons.push(format!("recording status is {:?}", record.status));
    }
    if record.video_url.is_none() {
        reasons.push(s("no video asset supplied by the candidate"));
    }
    if !record.captions_available {
        reasons.push(s("no captions supplied or approved"));
    }
    if record.transcript.is_none() {
        reasons.push(s("no transcript supplied or approved"));
    }
    if record.recorded_on.is_none() || record.audited_commit.is_none() {
        reasons.push(s("recording is not tied to a date and audited revision"));
    }
    PublicationDecision {
        publishable: reasons.is_empty(),
        reasons,
    }
}

pub fn get_walkthrough(id: &str) -> Option<&'static WalkthroughRecord> {
    WALKTHROUGHS.iter().find(|r| r.id == id)
}

pub static ENGINEERING_TASKS: LazyLock<Vec<EngineeringTask>> = LazyLock::new(|| {
    vec![
        EngineeringTask {
            id: s("task-racemind-undercut-boundary-test"),
            project_id: HandoffProjectId::Racemind,
            title: s("Pin the undercut boundary with a real unit test"),
            problem: s(
                "`backend/strategy/undercut.py` computes a strategy margin, but no upstream test imports it. SourceCore had to generate its own native reference vectors because the module was untested.",
            ),
            context: s(
                "The function is small and deterministic: gap to the rival, fresh-tyre advantage per lap, and assumed laps until the rival stops. Its rounding to two decimals makes the zero-margin boundary the interesting case.",
            ),
            status: TaskStatus::Proposed,
            source_paths: vec![
                s("backend/strategy/undercut.py"),
                s("backend/tests/test_strategy_engine.py"),
            ],
            expected_outcome: s(
                "A new pytest module that imports the real `analyze()` function and asserts its documented contract at the boundaries, without reimplementing the maths in the test.",
            ),
            acceptance_criteria: vec![
                s(
                    "The test imports `backend.strategy.undercut` directly rather than calling an HTTP endpoint.",
                ),
                s(
                    "The zero-margin case asserts the exact returned fields, including the two-decimal rounding.",
                ),
                s(
                    "A zero-lap accumulator and a zero fresh-tyre advantage each have an explicit expectation.",
                ),
                s(
                    "Running `pytest` from `backend/` passes locally, and the new test fails if the comparison operator is inverted.",
                ),
            ],
            dependencies: vec![s("Python 3.11+"), s("backend/requirements-dev.txt")],
            scope_boundaries: vec![
                s("Do not change the strategy formula in the same change."),
                s("Do not add a test that duplicates the implementation arithmetic."),
            ],
            testing_approach: s(
                "Run `cd backend && pytest -k undercut` and then the full suite to confirm no regressions.",
            ),
            issue_url: None,
            proposed_by: TaskProposedBy::CandidatePlan,
            last_verified_on: s("2026-11-28"),
            evidence_ids: vec![s("rm-undercut"), s("rm-test-strategy")],
        },
        EngineeringTask {
            id: s("task-racemind-env-example"),
            project_id: HandoffProjectId::Racemind,
            title: s("Ship a real .env.example for backend setup"),
            problem: s(
                "The README instructs `cp .env.example .env`, but no such file exists at the pinned commit, so a new developer's first setup step fails.",
            ),
            context: s(
                "The backend requires DATABASE_URL and SECRET_KEY, and optionally an Anthropic key for the AI Engineer. A safe example file documents the shape of each value without containing one.",
            ),
            status: TaskStatus::Proposed,
            source_paths: vec![
                s("backend/README.md"),
                s("backend/pyproject.toml"),
                s("backend/config"),
            ],
            expected_outcome: s(
                "A committed `backend/.env.example` containing placeholders only, plus a README correction if the documented path changes.",
            ),
            acceptance_criteria: vec![
                s("Every required variable appears with a placeholder value."),
                s("No real credential, host or token is present."),
                s(
                    "`cp .env.example .env` followed by editing the placeholders is sufficient to start the app against a local database.",
                ),
                s("The handover's setup command can move from BLOCKED to REVIEWED."),
            ],
            dependencies: vec![s("A running PostgreSQL instance to confirm the app starts")],
            scope_boundaries: vec![
                s("Do not change configuration loading behaviour."),
                s("Do not commit any filled-in .env file."),
            ],
            testing_approach: s(
                "Start the API with the example file and confirm the health endpoint responds.",
            ),
            issue_url: None,
            proposed_by: TaskProposedBy::CandidatePlan,
            last_verified_on: s("2026-11-28"),
            evidence_ids: vec![s("rm-backend-readme"), s("rm-pyproject")],
        },
        EngineeringTask {
            id: s("task-sentinel-event-contract-test"),
            project_id: HandoffProjectId::Sentinel,
            title: s("Add a malformed-event rejection test for the detection boundary"),
            problem: s(
                "Detection rules are only meaningful if malformed events cannot reach them. The event contract is documented, but a reader has to trust that the boundary is exercised.",
            ),
            context: s(
                "`docs/EVENT_CONTRACT.md` is the contract. The rules live in `sentinel-ai-backend/app/detections/rules.py`. Synthetic fixtures keep the test free of any real incident data.",
            ),
            status: TaskStatus::Proposed,
            source_paths: vec![
                s("sentinel-ai-backend/app/detections/rules.py"),
                s("docs/EVENT_CONTRACT.md"),
            ],
            expected_outcome: s(
                "A test that submits an event missing a contract-required field and asserts a deterministic rejection rather than a rule evaluation.",
            ),
            acceptance_criteria: vec![
                s("The fixture is synthetic and contains no real identity data."),
                s("The assertion distinguishes rejection from 'no detection'."),
                s("The test fails if validation is removed from the boundary."),
                s("No credentials, seeded demo passwords or private datasets appear in the test."),
            ],
            dependencies: vec![s("PostgreSQL 16 for the full backend suite")],
            scope_boundaries: vec![
                s("Do not add a new detection rule in the same change."),
                s("Do not use the LANL evaluation dataset."),
            ],
            testing_approach: s(
                "Run the backend pytest suite against SQLite, then repeat against PostgreSQL 16.",
            ),
            issue_url: None,
            proposed_by: TaskProposedBy::CandidatePlan,
            last_verified_on: s("2026-11-28"),
            evidence_ids: vec![s("sn-rules"), s("sn-event-contract")],
        },
        EngineeringTask {
            id: s("task-eafc-identity-conflict"),
            project_id: HandoffProjectId::EaFc,
            title: s("Reproduce and document one player identity conflict"),
            problem: s(
                "Player suitability depends on resolving records to one canonical player. The failure mode — two records for one player, or one record for two — is not currently demonstrated by a minimal reproduction.",
            ),
            context: s(
                "The frozen engine scores players after identity resolution. A conflict investigation should start from a synthetic pair of records and make the resolution decision inspectable.",
            ),
            status: TaskStatus::Proposed,
            source_paths: vec![
                s("backend/tests/test_golden_fixtures_v3_2.py"),
                s("docs/KNOWN_LIMITATIONS.md"),
            ],
            expected_outcome: s(
                "A deterministic reproduction using synthetic player records, a written explanation of the resolution rule, and a test that pins the expected outcome.",
            ),
            acceptance_criteria: vec![
                s(
                    "The reproduction uses synthetic attributes only; no licensed dataset is redistributed.",
                ),
                s("The test states which signal (identifier, name, attributes) decides the merge."),
                s("The behaviour is identical across two runs."),
                s(
                    "The finding is recorded in the handover's limitations, even if the resolution is judged acceptable.",
                ),
            ],
            dependencies: vec![s("PostgreSQL 16"), s("Backend dependencies installed")],
            scope_boundaries: vec![
                s("Do not tune recommendation weights while investigating identity."),
                s(
                    "Do not publish any real player dataset or screenshot containing licensed UI assets.",
                ),
            ],
            testing_approach: s(
                "Add the reproduction to the golden-fixture suite and run it twice to confirm determinism.",
            ),
            issue_url: None,
            proposed_by: TaskProposedBy::CandidatePlan,
            last_verified_on: s("2026-11-28"),
            evidence_ids: vec![s("ea-golden-tests"), s("ea-limits")],
        },
    ]
});

pub fn get_engineering_task(id: &str) -> Option<&'static EngineeringTask> {
    ENGINEERING_TASKS.iter().find(|t| t.id == id)
}

pub fn get_tasks_for_project(project_id: HandoffProjectId) -> Vec<&'static EngineeringTask> {
    ENGINEERING_TASKS
        .iter()
        .filter(|t| t.project_id == project_id)
        .collect()
}

pub static FEEDBACK_RECORDS: LazyLock<Vec<FeedbackRecord>> = LazyLock::new(Vec::new);

pub fn evaluate_feedback_publication(record: &FeedbackRecord) -> PublicationDecision {
    let mut reasons = Vec::new();
    if !record.publication_consent {
        reasons.push(s("no consent to publish"));
    }
    if record.publication_state != PublicationState::Published {
        reasons.push(format!(
            "publication state is {:?}",
            record.publication_state
        ));
    }
    if record.anonymised_context.trim().len() < 8 {
        reasons.push(s("context is not meaningfully anonymised"));
    }
    if record.response.trim().is_empty() || record.outcome.trim().is_empty() {
        reasons.push(s("no response or outcome recorded"));
    }
    PublicationDecision {
        publishable: reasons.is_empty(),
        reasons,
    }
}

pub fn get_published_feedback() -> Vec<&'static FeedbackRecord> {
    FEEDBACK_RECORDS
        .iter()
        .filter(|r| evaluate_feedback_publication(r).publishable)
        .collect()
}

pub const COLLABORATION_CENTRE_ID: &str = "collaboration";

pub static COLLABORATION_STATIONS: LazyLock<Vec<CollaborationStation>> = LazyLock::new(|| {
    vec![
        CollaborationStation {
            id: CollaborationStationId::HandoffHub,
            label: s("PROJECT HANDOVER TERMINAL"),
            sublabel: s("Select a project and join it as an engineer"),
            route: s("/handoff"),
            dialog_title: s("Project handover terminal"),
            local_position: [0.0, 1.05, 3.1],
            accent: s("#f9cf59"),
        },
        CollaborationStation {
            id: CollaborationStationId::HandoffOwnership,
            label: s("OWNERSHIP ARCHIVE"),
            sublabel: s("Withheld contribution records and their reasons"),
            route: s("/handoff/ownership"),
            dialog_title: s("Engineering ownership archive"),
            local_position: [-4.4, 1.35, -2.7],
            accent: s("#ef4444"),
        },
        CollaborationStation {
            id: CollaborationStationId::HandoffDecisions,
            label: s("DECISION COURT"),
            sublabel: s("Alternatives, trade-offs and reopening conditions"),
            route: s("/handoff/decisions"),
            dialog_title: s("Engineering Decision Court"),
            local_position: [-3.1, 1.35, 0.4],
            accent: s("#22d3ee"),
        },
        CollaborationStation {
            id: CollaborationStationId::HandoffReviews,
            label: s("CODE REVIEW WORKBENCH"),
            sublabel: s("Before, after, reasoning and the pinning test"),
            route: s("/handoff/reviews"),
            dialog_title: s("Code review workbench"),
            local_position: [-0.6, 1.05, 0.4],
            accent: s("#34d399"),
        },
        CollaborationStation {
            id: CollaborationStationId::HandoffWalkthroughs,
            label: s("WALKTHROUGH LIBRARY"),
            sublabel: s("Planned personal recordings — none exist yet"),
            route: s("/handoff/walkthroughs"),
            dialog_title: s("Technical walkthrough library"),
            local_position: [2.0, 1.35, 0.4],
            accent: s("#a78bfa"),
        },
        CollaborationStation {
            id: CollaborationStationId::HandoffTasks,
            label: s("WORK ORDER BOARD"),
            sublabel: s("Bounded tasks with acceptance criteria"),
            route: s("/handoff/tasks"),
            dialog_title: s("Engineering work order board"),
            local_position: [4.4, 1.35, -2.7],
            accent: s("#fb923c"),
        },
        CollaborationStation {
            id: CollaborationStationId::HandoffAsk,
            label: s("TECHNICAL DISCUSSION DESK"),
            sublabel: s("Prepare a question — nothing is sent automatically"),
            route: s("/handoff"),
            dialog_title: s("Technical discussion desk"),
            local_position: [1.9, 1.05, -3.0],
            accent: s("#60a5fa"),
        },
    ]
});

pub fn get_collaboration_station(id: &str) -> Option<&'static CollaborationStation> {
    COLLABORATION_STATIONS
        .iter()
        .find(|st| st.id.as_str() == id)
}

pub fn is_handoff_station(id: &str) -> bool {
    id.starts_with("handoff_")
}

fn is_full_sha(value: &str) -> bool {
    value.len() == 40
        && value
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn looks_like_secret(value: &str) -> bool {
    value.starts_with("sk-")
        || value.starts_with("AIza")
        || value.starts_with("ghp_")
        || value.starts_with("xoxb-")
        || value.starts_with("xoxa-")
        || value.starts_with("xoxp-")
        || value.starts_with("xoxr-")
        || value.starts_with("xoxs-")
}

fn find_duplicates<'a>(ids: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut dupes = Vec::new();
    for id in ids {
        if !seen.insert(id) && !dupes.iter().any(|d| d == id) {
            dupes.push(id.to_string());
        }
    }
    dupes
}

pub fn validate_handoff_content() -> Vec<HandoffContentProblem> {
    let mut problems = Vec::new();
    let mut add = |scope: &str, id: &str, message: String| {
        problems.push(HandoffContentProblem {
            scope: scope.to_string(),
            id: id.to_string(),
            message,
        });
    };

    for id in find_duplicates(HANDOFF_EVIDENCE.iter().map(|e| e.id.as_str())) {
        add("evidence", &id, s("duplicate evidence id"));
    }
    for ev in HANDOFF_EVIDENCE.iter() {
        if !ev.repository.starts_with("https://github.com/T-Bone47/") {
            add(
                "evidence",
                &ev.id,
                format!("non-canonical repository {}", ev.repository),
            );
        }
        if !is_full_sha(&ev.commit) {
            add(
                "evidence",
                &ev.id,
                s("commit is not a full 40-character SHA"),
            );
        }
        if ev.kind != EvidenceKind::GitCommit && ev.path.is_none() {
            add("evidence", &ev.id, s("path evidence has no path"));
        }
    }

    for project in PROJECT_HANDOFFS.iter() {
        let repo = &HANDOFF_REPOSITORIES[&project.project_id];
        let pid = project.project_id.as_str();
        if project.repository != repo.url {
            add(
                "handover",
                pid,
                s("repository differs from canonical registry"),
            );
        }
        if project.audited_commit != repo.commit {
            add(
                "handover",
                pid,
                s("audited commit differs from canonical registry"),
            );
        }
        if !is_full_sha(&project.audited_commit) {
            add("handover", pid, s("audited commit is not a full SHA"));
        }
        if project.onboarding_status == OnboardingStatus::CleanSetupVerified
            && !project
                .setup
                .iter()
                .all(|step| step.status == SetupCommandStatus::Reviewed)
        {
            add(
                "handover",
                pid,
                s("CLEAN_SETUP_VERIFIED requires every setup step to be REVIEWED"),
            );
        }
        for step in &project.setup {
            if step.status == SetupCommandStatus::Blocked && step.note.is_none() {
                add(
                    "handover",
                    pid,
                    format!("blocked command has no explanation: {}", step.command),
                );
            }
        }
        for variable in &project.environment {
            if looks_like_secret(&variable.example_value) {
                add(
                    "handover",
                    pid,
                    format!(
                        "environment example for {} looks like a real secret",
                        variable.name
                    ),
                );
            }
        }
        if project.limitations.is_empty() {
            add("handover", pid, s("no limitations disclosed"));
        }
        if project.onboarding_status_detail.trim().len() < 20 {
            add(
                "handover",
                pid,
                s("onboarding status needs an honest explanatory detail"),
            );
        }
        for entry in &project.entry_points {
            match get_evidence_ref(&entry.evidence_id) {
                None => add(
                    "handover",
                    pid,
                    format!(
                        "entry point {} cites unknown evidence {}",
                        entry.path, entry.evidence_id
                    ),
                ),
                Some(ev) => {
                    if ev.path.as_deref() != Some(entry.path.as_str()) {
                        add(
                            "handover",
                            pid,
                            format!(
                                "entry point {} cites evidence for {:?}",
                                entry.path, ev.path
                            ),
                        );
                    }
                    if ev.project_id != project.project_id {
                        add(
                            "handover",
                            pid,
                            format!(
                                "entry point {} cites evidence from another project",
                                entry.path
                            ),
                        );
                    }
                }
            }
        }
        for id in missing_evidence_ids(&project.evidence_ids) {
            add("handover", pid, format!("unknown evidence id {id}"));
        }
        match ENGINEERING_TASKS
            .iter()
            .find(|t| t.id == project.first_task_id)
        {
            None => add(
                "handover",
                pid,
                format!("first task {} does not exist", project.first_task_id),
            ),
            Some(task) if task.project_id != project.project_id => {
                add(
                    "handover",
                    pid,
                    s("first task belongs to a different project"),
                );
            }
            _ => {}
        }
    }

    for id in find_duplicates(OWNERSHIP_RECORDS.iter().map(|r| r.id.as_str())) {
        add("ownership", &id, s("duplicate ownership id"));
    }
    for record in OWNERSHIP_RECORDS.iter() {
        for id in missing_evidence_ids(&record.source_evidence_ids) {
            add("ownership", &record.id, format!("unknown evidence id {id}"));
        }
        for evidence_id in &record.source_evidence_ids {
            if let Some(ev) = get_evidence_ref(evidence_id)
                && record.project_id != HandoffProjectId::Portfolio
                && ev.project_id != record.project_id
            {
                add(
                    "ownership",
                    &record.id,
                    format!(
                        "evidence {evidence_id} belongs to {}",
                        ev.project_id.as_str()
                    ),
                );
            }
        }
        let decision = evaluate_ownership_publication(record);
        if record.publication_state == PublicationState::Published && !decision.publishable {
            add(
                "ownership",
                &record.id,
                format!(
                    "published but not renderable: {}",
                    decision.reasons.join("; ")
                ),
            );
        }
        if record.publication_state == PublicationState::Approved && !record.candidate_approved {
            add(
                "ownership",
                &record.id,
                s("APPROVED without candidate approval"),
            );
        }
        if record.attribution.is_empty() {
            add("ownership", &record.id, s("no attribution classification"));
        }
        if record.withholding_reason.trim().is_empty() {
            add(
                "ownership",
                &record.id,
                s("withheld record must explain why"),
            );
        }
    }

    for id in find_duplicates(DECISION_RECORDS.iter().map(|r| r.id.as_str())) {
        add("decision", &id, s("duplicate decision id"));
    }
    for record in DECISION_RECORDS.iter() {
        if record.alternatives.len() < 2 {
            add("decision", &record.id, s("fewer than two alternatives"));
        }
        if get_selected_alternative(record).is_none() {
            add(
                "decision",
                &record.id,
                format!(
                    "selected alternative {} does not exist",
                    record.selected_alternative_id
                ),
            );
        }
        for id in missing_evidence_ids(&record.evidence_ids) {
            add("decision", &record.id, format!("unknown evidence id {id}"));
        }
        for alt in &record.alternatives {
            for id in missing_evidence_ids(&alt.evidence_ids) {
                add(
                    "decision",
                    &record.id,
                    format!("alternative {} cites unknown evidence {id}", alt.id),
                );
            }
        }
        if record.rationale_provenance == DecisionRationaleProvenance::CandidateStatement
            && !record.candidate_approved
        {
            add(
                "decision",
                &record.id,
                s("candidate statement is not approved"),
            );
        }
        if record.reconsideration_conditions.is_empty() {
            add("decision", &record.id, s("no reconsideration conditions"));
        }
    }

    for id in find_duplicates(REVIEW_CASES.iter().map(|r| r.id.as_str())) {
        add("review", &id, s("duplicate review id"));
    }
    for record in REVIEW_CASES.iter() {
        if record.findings.is_empty() {
            add("review", &record.id, s("case has no findings"));
        }
        if record.source_paths.is_empty() {
            add("review", &record.id, s("case cites no source paths"));
        }
        if !record.source_paths.contains(&record.before.source_path) {
            add(
                "review",
                &record.id,
                s("before excerpt path is not in sourcePaths"),
            );
        }
        let mut refs = vec![
            record.before.evidence_id.clone(),
            record.after.evidence_id.clone(),
        ];
        refs.extend(record.test_evidence_ids.iter().cloned());
        for id in missing_evidence_ids(&refs) {
            add("review", &record.id, format!("unknown evidence id {id}"));
        }
        if record.case_type == ReviewCaseType::VerifiedHistorical {
            if record.before_commit.is_none() || record.after_commit.is_none() {
                add(
                    "review",
                    &record.id,
                    s("historical case lacks a commit pair"),
                );
            }
            if record.test_evidence_ids.is_empty() {
                add(
                    "review",
                    &record.id,
                    s("historical case has no test evidence"),
                );
            }
        }
        if record.case_type == ReviewCaseType::EducationalExercise
            && record.provenance_note.trim().is_empty()
        {
            add(
                "review",
                &record.id,
                s("educational case must state its provenance"),
            );
        }
        for excerpt in [&record.before, &record.after] {
            if excerpt.code.trim().is_empty() {
                add("review", &record.id, format!("empty {}", excerpt.label));
            }
        }
        if !evaluate_review_case_publication(record).publishable {
            add(
                "review",
                &record.id,
                s("case is not publishable under policy"),
            );
        }
    }

    for id in find_duplicates(WALKTHROUGHS.iter().map(|r| r.id.as_str())) {
        add("walkthrough", &id, s("duplicate walkthrough id"));
    }
    for record in WALKTHROUGHS.iter() {
        if record.status != RecordingStatus::Published && record.video_url.is_some() {
            add(
                "walkthrough",
                &record.id,
                s("unpublished recording must not expose a video asset"),
            );
        }
        if record.status == RecordingStatus::Published {
            let decision = evaluate_walkthrough_publication(record);
            if !decision.publishable {
                add(
                    "walkthrough",
                    &record.id,
                    format!("published but incomplete: {}", decision.reasons.join("; ")),
                );
            }
        }
        if record.chapters.is_empty() {
            add("walkthrough", &record.id, s("no chapter outline"));
        }
    }

    for id in find_duplicates(ENGINEERING_TASKS.iter().map(|t| t.id.as_str())) {
        add("task", &id, s("duplicate task id"));
    }
    for task in ENGINEERING_TASKS.iter() {
        let Some(project) = PROJECT_HANDOFFS
            .iter()
            .find(|p| p.project_id == task.project_id)
        else {
            add(
                "task",
                &task.id,
                format!("unknown project {}", task.project_id.as_str()),
            );
            continue;
        };
        if task.acceptance_criteria.is_empty() {
            add("task", &task.id, s("no acceptance criteria"));
        }
        if task.status == TaskStatus::Proposed && task.issue_url.is_some() {
            add(
                "task",
                &task.id,
                s("a proposed exercise must not claim an issue URL"),
            );
        }
        if task.proposed_by == TaskProposedBy::GithubIssue {
            match &task.issue_url {
                None => add("task", &task.id, s("GitHub-derived task has no issue URL")),
                Some(url) if !url.starts_with(&project.repository) => {
                    add(
                        "task",
                        &task.id,
                        s("issue URL is outside the project repository"),
                    );
                }
                _ => {}
            }
        }
        for id in missing_evidence_ids(&task.evidence_ids) {
            add("task", &task.id, format!("unknown evidence id {id}"));
        }
    }

    for record in FEEDBACK_RECORDS.iter() {
        if record.publication_state == PublicationState::Published
            && !evaluate_feedback_publication(record).publishable
        {
            add(
                "feedback",
                &record.id,
                s("feedback is published without consent or enough context"),
            );
        }
    }

    problems
}

pub fn get_handoff_registry_health() -> HandoffRegistryHealth {
    let published = OWNERSHIP_RECORDS
        .iter()
        .filter(|r| evaluate_ownership_publication(r).publishable)
        .count();
    HandoffRegistryHealth {
        projects: PROJECT_HANDOFFS.len(),
        ownership_published: published,
        ownership_withheld: OWNERSHIP_RECORDS.len() - published,
        decisions: DECISION_RECORDS.len(),
        review_cases: REVIEW_CASES.len(),
        recorded_walkthroughs: WALKTHROUGHS
            .iter()
            .filter(|r| r.status == RecordingStatus::Published)
            .count(),
        proposed_tasks: ENGINEERING_TASKS.len(),
        feedback_records: FEEDBACK_RECORDS.len(),
        evidence_refs: HANDOFF_EVIDENCE.len(),
        problems: validate_handoff_content(),
    }
}

pub fn summarise_ownership() -> HashMap<String, (usize, usize)> {
    let mut by_project: HashMap<String, (usize, usize)> = HashMap::new();
    for record in OWNERSHIP_RECORDS.iter() {
        let entry = by_project
            .entry(record.project_id.as_str().to_string())
            .or_insert((0, 0));
        entry.0 += 1;
        if is_renderable_ownership(record) {
            entry.1 += 1;
        }
    }
    by_project
}
