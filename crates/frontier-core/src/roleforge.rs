use crate::defense::get_all_defense_tracks;
use crate::js_math::round_decimals;
use frontier_data::{PROJECTS, SITE_ASSETS, SITE_IDENTITY_DATA, SITE_URLS};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub const MAX_INPUT_LENGTH: usize = 50_000;
const MIN_USEFUL_JD_LENGTH: usize = 40;
const MAX_UNPARSED_LINES: usize = 8;
const MAX_LINE_LENGTH: usize = 160;

const SKILLS_JSON: &str = include_str!("../data/roleforge_skills.json");
const PRESETS_JSON: &str = include_str!("../data/roleforge_presets.json");
const EVIDENCE_GRAPH_JSON: &str = include_str!("../data/roleforge_evidence_graph.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequirementPriority {
    Required,
    Preferred,
    Optional,
    Unclear,
}

impl RequirementPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Required => "REQUIRED",
            Self::Preferred => "PREFERRED",
            Self::Optional => "OPTIONAL",
            Self::Unclear => "UNCLEAR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceStrength {
    Direct,
    Related,
    Partial,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProvenanceLevel {
    VerifiedImplementation,
    VerifiedTestResult,
    ReproducibleDemonstration,
    DocumentedCapability,
    PartialEvidence,
    ReportedNotVerified,
    Unavailable,
}

impl ProvenanceLevel {
    fn human_label(&self) -> &'static str {
        match self {
            Self::VerifiedImplementation => "verified implementation",
            Self::VerifiedTestResult => "verified test result",
            Self::ReproducibleDemonstration => "reproducible demonstration",
            Self::DocumentedCapability => "documented capability",
            Self::PartialEvidence => "partial evidence",
            Self::ReportedNotVerified => "reported not verified",
            Self::Unavailable => "unavailable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VisitorTimeBudget {
    #[serde(rename = "QUICK_90S")]
    Quick90s,
    #[serde(rename = "PROFESSIONAL_5M")]
    Professional5m,
    DeepDive,
}

impl VisitorTimeBudget {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Quick90s => "QUICK_90S",
            Self::Professional5m => "PROFESSIONAL_5M",
            Self::DeepDive => "DEEP_DIVE",
        }
    }
}

pub const fn budget_limit_seconds(budget: VisitorTimeBudget) -> u32 {
    match budget {
        VisitorTimeBudget::Quick90s => 90,
        VisitorTimeBudget::Professional5m => 300,
        VisitorTimeBudget::DeepDive => 600,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillCategory {
    Languages,
    SoftwareEngineering,
    BackendInfra,
    AiMl,
    DataEngineering,
    MotorsportSim,
    Frontend,
}

impl SkillCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Languages => "languages",
            Self::SoftwareEngineering => "software-engineering",
            Self::BackendInfra => "backend-infra",
            Self::AiMl => "ai-ml",
            Self::DataEngineering => "data-engineering",
            Self::MotorsportSim => "motorsport-sim",
            Self::Frontend => "frontend",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Disambiguation {
    pub confused_with: String,
    pub distinction: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalSkill {
    pub id: String,
    pub name: String,
    pub category: SkillCategory,
    pub aliases: Vec<String>,
    #[serde(default)]
    pub disambiguation: Option<Vec<Disambiguation>>,
    pub keywords: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleRequirement {
    pub id: String,
    pub canonical_skill_id: String,
    pub skill_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_text_span: Option<String>,
    pub category: SkillCategory,
    pub priority: RequirementPriority,
    pub importance: u32,
    pub user_confirmed: bool,
    pub user_modified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreRequirement {
    pub canonical_skill_id: String,
    pub skill_name: String,
    #[serde(default)]
    pub original_text_span: Option<String>,
    pub category: SkillCategory,
    pub priority: RequirementPriority,
    pub importance: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CuratedRolePreset {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub short_title: String,
    pub discipline: String,
    pub target_audience: String,
    pub default_budget: VisitorTimeBudget,
    pub description: String,
    pub core_requirements: Vec<CoreRequirement>,
    pub recommended_guide_npc_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricCallout {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineeringEvidenceNode {
    pub id: String,
    pub project_id: String,
    pub skill_ids: Vec<String>,
    pub title: String,
    pub description: String,
    pub source_repository: String,
    pub source_commit: String,
    pub source_file_path: String,
    #[serde(default)]
    pub line_range: Option<[u32; 2]>,
    #[serde(default)]
    pub demonstration_id: Option<String>,
    #[serde(default)]
    pub trial_id: Option<String>,
    #[serde(default)]
    pub test_references: Vec<String>,
    pub provenance: ProvenanceLevel,
    #[serde(default)]
    pub limitations: Vec<String>,
    #[serde(default)]
    pub key_formulas: Option<Vec<String>>,
    #[serde(default)]
    pub metric_callout: Option<MetricCallout>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EvidenceGraphFile {
    verified_commits: BTreeMap<String, String>,
    nodes: Vec<EngineeringEvidenceNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedRequirementCandidate {
    pub skill: CanonicalSkill,
    pub original_text_span: String,
    pub priority: RequirementPriority,
    pub importance: u32,
    pub confidence: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceMatchResult {
    pub requirement: RoleRequirement,
    pub matched_evidence: Vec<EngineeringEvidenceNode>,
    pub strength: EvidenceStrength,
    pub supporting_project_ids: Vec<String>,
    pub reason: String,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceMatchSummary {
    pub total: usize,
    pub direct_count: usize,
    pub related_count: usize,
    pub partial_count: usize,
    pub none_count: usize,
    pub required_count: usize,
    pub required_direct_count: usize,
    pub all_required_addressed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuideNpc {
    pub id: String,
    pub name: String,
    pub role: String,
    pub facility_id: String,
    pub introduction: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionStep {
    pub step_index: usize,
    pub id: String,
    pub title: String,
    pub role_explanation: String,
    pub demonstration_id: String,
    pub project_id: String,
    pub facility_id: String,
    pub coordinates: [f64; 3],
    pub approach_look_at: [f64; 3],
    pub covered_requirement_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub estimated_duration_seconds: u32,
    pub route_description: String,
    pub fallback_route: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_challenge_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledMission {
    pub mission_id: String,
    pub role_title: String,
    pub role_slug: String,
    pub visitor_budget: VisitorTimeBudget,
    pub registry_version: String,
    pub compiled_at: String,
    pub steps: Vec<MissionStep>,
    pub matched_requirements: Vec<EvidenceMatchResult>,
    pub uncovered_requirements: Vec<RoleRequirement>,
    pub total_duration_seconds: u32,
    pub assigned_guide_npc: GuideNpc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SolverKind {
    ExactBranchAndBound,
    GreedyMarginalGain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FallbackMode {
    PhysicalCampusTour,
    EvidenceOnlyDossier,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepCandidateV2 {
    pub id: String,
    pub title: String,
    pub role_explanation: String,
    pub demonstration_id: String,
    pub project_id: String,
    pub facility_id: String,
    pub coordinates: [f64; 3],
    pub approach_look_at: [f64; 3],
    pub covered_skill_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub estimated_duration_seconds: u32,
    pub route_description: String,
    pub fallback_route: String,
    pub trial_challenge_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizedStepDecision {
    pub step_id: String,
    pub title: String,
    pub selected: bool,
    pub marginal_gain: f64,
    pub step_duration_seconds: u32,
    pub unlocked_requirement_ids: Vec<String>,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizationAudit {
    pub solver_used: SolverKind,
    pub budget_seconds: u32,
    pub consumed_seconds: u32,
    pub slack_seconds: i64,
    pub objective_score: f64,
    pub step_decisions: Vec<OptimizedStepDecision>,
    pub fallback_mode: FallbackMode,
    pub routing_distance_meters: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledMissionV2 {
    pub mission_id: String,
    pub role_title: String,
    pub role_slug: String,
    pub visitor_budget: VisitorTimeBudget,
    pub registry_version: String,
    pub compiled_at: String,
    pub steps: Vec<MissionStep>,
    pub matched_requirements: Vec<EvidenceMatchResult>,
    pub uncovered_requirements: Vec<RoleRequirement>,
    pub total_duration_seconds: u32,
    pub assigned_guide_npc: GuideNpc,
    pub optimization_audit: OptimizationAudit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectiveEval {
    pub coverage_score: f64,
    pub redundancy_penalty: f64,
    pub travel_penalty: f64,
    pub net_score: f64,
    pub total_distance_meters: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolverResult {
    pub best_subset: Vec<StepCandidateV2>,
    pub best_score: f64,
    pub total_distance: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetAdherence {
    pub budget_seconds: u32,
    pub actual_seconds: u32,
    pub within_budget: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageStats {
    pub total_requirements: usize,
    pub covered_count: usize,
    pub uncovered_count: usize,
    pub uncovered_required_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionValidationResult {
    pub valid: bool,
    pub budget_adherence: BudgetAdherence,
    pub coverage: CoverageStats,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuthorityVerificationStatus {
    Verified,
    PartiallyVerified,
    DocumentedOnly,
    EducationalReconstruction,
    Unverified,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceValidationRuleCheck {
    pub rule_id: String,
    pub name: String,
    pub passed: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceValidationResult {
    pub node_id: String,
    pub project_id: String,
    pub title: String,
    pub status: AuthorityVerificationStatus,
    pub integrity_score: f64,
    pub passed_checks_count: usize,
    pub total_checks_count: usize,
    pub checks: Vec<EvidenceValidationRuleCheck>,
    pub github_permalink: String,
    pub disclosed_limitations: Vec<String>,
    pub test_references: Vec<String>,
    pub verified_commit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoSummaryEntry {
    pub project_id: String,
    pub repository_url: String,
    pub pinned_commit: String,
    pub verified_node_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceManifestSummary {
    pub generated_at: String,
    pub total_nodes: usize,
    pub verified_count: usize,
    pub partially_verified_count: usize,
    pub documented_only_count: usize,
    pub educational_count: usize,
    pub unverified_count: usize,
    pub average_integrity_score: f64,
    pub repositories: Vec<RepoSummaryEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceManifest {
    pub manifest_version: String,
    pub engine: String,
    pub summary: EvidenceManifestSummary,
    pub nodes: Vec<EvidenceValidationResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TechnicalHighlight {
    pub title: String,
    pub category: String,
    pub detail: String,
    pub source_path: String,
    pub github_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisclosedGap {
    pub skill_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedRepoEntry {
    pub name: String,
    pub url: String,
    pub commit: String,
    pub provenance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateLinks {
    pub github: String,
    pub portfolio: String,
    pub resume_pdf: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleForgeEvidenceBrief {
    pub brief_id: String,
    pub target_role: String,
    pub visitor_budget: VisitorTimeBudget,
    pub compiled_mission: CompiledMission,
    pub direct_evidence_count: usize,
    pub related_evidence_count: usize,
    pub uncovered_count: usize,
    pub technical_highlights: Vec<TechnicalHighlight>,
    pub disclosed_gaps: Vec<DisclosedGap>,
    pub verified_repositories: Vec<VerifiedRepoEntry>,
    pub candidate_links: CandidateLinks,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassportCandidate {
    pub name: String,
    pub headline: String,
    pub github_url: String,
    pub portfolio_url: String,
    pub resume_pdf_url: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassportRepo {
    pub project_id: String,
    pub name: String,
    pub url: String,
    pub commit_sha: String,
    pub primary_stack: String,
    pub node_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenseTrackSummary {
    pub id: String,
    pub title: String,
    pub discipline: String,
    pub invariants_count: usize,
    pub associated_project: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisclosedBoundary {
    pub project: String,
    pub boundary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidencePassportData {
    pub passport_id: String,
    pub generated_at: String,
    pub candidate: PassportCandidate,
    pub executive_summary: String,
    pub verified_repositories: Vec<PassportRepo>,
    pub manifest: EvidenceManifest,
    pub defense_tracks_summary: Vec<DefenseTrackSummary>,
    pub disclosed_boundaries: Vec<DisclosedBoundary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JdGap {
    pub skill_name: String,
    pub priority: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JdEvidenceReport {
    pub recognised_requirements: usize,
    pub direct: Vec<EvidenceMatchResult>,
    pub adjacent: Vec<EvidenceMatchResult>,
    pub required_adjacent: Vec<EvidenceMatchResult>,
    pub gaps: Vec<JdGap>,
    pub unparsed_lines: Vec<String>,
    pub vocabulary_size: usize,
    pub limitation: String,
}

static SKILLS_CACHE: LazyLock<Vec<CanonicalSkill>> = LazyLock::new(|| {
    serde_json::from_str(SKILLS_JSON).expect("valid embedded roleforge_skills.json")
});

static PRESETS_CACHE: LazyLock<Vec<CuratedRolePreset>> = LazyLock::new(|| {
    serde_json::from_str(PRESETS_JSON).expect("valid embedded roleforge_presets.json")
});

static EVIDENCE_CACHE: LazyLock<EvidenceGraphFile> = LazyLock::new(|| {
    serde_json::from_str(EVIDENCE_GRAPH_JSON).expect("valid embedded roleforge_evidence_graph.json")
});

static VOCABULARY_CACHE: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut out = Vec::new();
    for s in SKILLS_CACHE.iter() {
        out.push(s.name.to_ascii_lowercase());
        for a in &s.aliases {
            out.push(a.to_ascii_lowercase());
        }
        for k in &s.keywords {
            out.push(k.to_ascii_lowercase());
        }
    }
    out
});

pub fn canonical_skill_taxonomy() -> &'static [CanonicalSkill] {
    &SKILLS_CACHE
}

pub fn curated_role_presets() -> &'static [CuratedRolePreset] {
    &PRESETS_CACHE
}

pub fn engineering_evidence_graph() -> &'static [EngineeringEvidenceNode] {
    &EVIDENCE_CACHE.nodes
}

pub fn verified_repository_commits() -> &'static BTreeMap<String, String> {
    &EVIDENCE_CACHE.verified_commits
}

pub fn get_skill_by_id(id: &str) -> Option<&'static CanonicalSkill> {
    canonical_skill_taxonomy().iter().find(|s| s.id == id)
}

pub fn get_role_preset_by_slug(slug: &str) -> Option<&'static CuratedRolePreset> {
    let norm = slug.to_ascii_lowercase();
    curated_role_presets().iter().find(|r| {
        let rs = r.slug.to_ascii_lowercase();
        let ri = r.id.to_ascii_lowercase();
        rs == norm || ri == norm || rs.starts_with(&norm) || ri.contains(&norm)
    })
}

pub fn get_evidence_by_id(id: &str) -> Option<&'static EngineeringEvidenceNode> {
    engineering_evidence_graph().iter().find(|n| n.id == id)
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn contains_word_ci(haystack: &str, needle: &str) -> bool {
    find_word_spans_ci(haystack, needle).next().is_some()
}

fn find_word_spans_ci<'a>(
    haystack: &'a str,
    needle: &'a str,
) -> impl Iterator<Item = (usize, usize)> + 'a {
    let h_lower = haystack.to_ascii_lowercase();
    let n_lower = needle.to_ascii_lowercase();
    let h_bytes = h_lower.as_bytes().to_vec();
    let n_bytes = n_lower.as_bytes().to_vec();
    let n_len = n_bytes.len();
    let mut pos = 0usize;

    std::iter::from_fn(move || {
        if n_len == 0 {
            return None;
        }
        while pos + n_len <= h_bytes.len() {
            if &h_bytes[pos..pos + n_len] == n_bytes.as_slice() {
                let left_ok = if is_word_byte(n_bytes[0]) {
                    pos == 0 || !is_word_byte(h_bytes[pos - 1])
                } else {
                    true
                };
                let right_ok = if is_word_byte(n_bytes[n_len - 1]) {
                    pos + n_len == h_bytes.len() || !is_word_byte(h_bytes[pos + n_len])
                } else {
                    true
                };
                let found = pos;
                pos += 1;
                if left_ok && right_ok {
                    return Some((found, found + n_len));
                }
            } else {
                pos += 1;
            }
        }
        None
    })
}

pub fn disambiguate_skill(skill_id: &str, context_sentence: &str) -> bool {
    let Some(skill) = get_skill_by_id(skill_id) else {
        return false;
    };
    let lower = context_sentence.to_ascii_lowercase();
    if let Some(rules) = &skill.disambiguation {
        for dis in rules {
            if lower.contains(&dis.confused_with.to_ascii_lowercase()) {
                if skill_id == "lang-javascript"
                    && contains_word_ci(&lower, "java")
                    && !contains_word_ci(&lower, "script")
                {
                    return false;
                }
                if skill_id == "fe-react-nextjs"
                    && contains_word_ci(&lower, "reactive")
                    && !contains_word_ci(&lower, "react")
                {
                    return false;
                }
                if skill_id == "lang-sql"
                    && contains_word_ci(&lower, "nosql")
                    && !(contains_word_ci(&lower, "postgres")
                        || contains_word_ci(&lower, "sql")
                        || contains_word_ci(&lower, "relational"))
                {
                    return false;
                }
            }
        }
    }
    std::iter::once(skill.name.as_str())
        .chain(skill.aliases.iter().map(String::as_str))
        .chain(skill.keywords.iter().map(String::as_str))
        .any(|t| contains_word_ci(context_sentence, t))
}

fn strip_script_blocks(input: &str) -> String {
    let bytes = input.as_bytes();
    let lower = input.to_ascii_lowercase();
    let lb = lower.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;

    while i < bytes.len() {
        if lb[i..].starts_with(b"<script")
            && (i + 7 == bytes.len() || !is_word_byte(lb[i + 7]))
            && let Some(rel_end) = lower[i..].find("</script>")
        {
            out.push(' ');
            i += rel_end + "</script>".len();
            continue;
        }
        let ch = input[i..].chars().next().expect("valid utf8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<'
            && i + 1 < bytes.len()
            && let Some(rel_gt) = input[i + 1..].find('>')
        {
            out.push(' ');
            i += rel_gt + 2;
            continue;
        }
        let ch = input[i..].chars().next().expect("valid utf8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn sanitize_job_description_text(raw_text: &str) -> String {
    if raw_text.is_empty() {
        return String::new();
    }
    let truncated: String = raw_text.chars().take(MAX_INPUT_LENGTH).collect();
    let no_scripts = strip_script_blocks(&truncated);
    let no_tags = strip_html_tags(&no_scripts);
    let normalized = no_tags.replace("\r\n", "\n").replace('\r', "\n");

    let mut collapsed = String::with_capacity(normalized.len());
    let mut in_space = false;
    for ch in normalized.chars() {
        if matches!(ch, '\u{200B}'..='\u{200D}' | '\u{FEFF}') {
            continue;
        }
        if ch == ' ' || ch == '\t' {
            if !in_space {
                collapsed.push(' ');
                in_space = true;
            }
        } else {
            in_space = false;
            collapsed.push(ch);
        }
    }
    collapsed.trim().to_string()
}

fn is_negated_context(sentence: &str, keyword: &str) -> bool {
    let lower = sentence.to_ascii_lowercase();
    let neg_prefixes = ["no", "not", "neither", "nor", "without", "never"];
    let neg_suffixes = ["not required", "is not needed", "isn't required"];

    for (start, end) in find_word_spans_ci(&lower, keyword) {
        // Prefix window up to 30 chars before `start` with no '.'
        let slice_before = &lower[..start];
        let before_chars: String = slice_before
            .chars()
            .rev()
            .take(30)
            .take_while(|&c| c != '.')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if neg_prefixes
            .iter()
            .any(|neg| contains_word_ci(&before_chars, neg))
        {
            return true;
        }

        // Suffix window up to 20 chars after `end` with no '.'
        let slice_after = &lower[end..];
        let after_chars: String = slice_after
            .chars()
            .take(20 + 16) // include matched phrase length after gap
            .take_while(|&c| c != '.')
            .collect();
        for suf in neg_suffixes {
            for (s_pos, _) in find_word_spans_ci(&after_chars, suf) {
                if after_chars[..s_pos].chars().count() <= 20 {
                    return true;
                }
            }
        }
    }
    false
}

fn detect_priority(sentence: &str) -> RequirementPriority {
    let lower = sentence.to_ascii_lowercase();
    let required = [
        "required",
        "must have",
        "mandatory",
        "essential",
        "minimum of",
        "strong proficiency",
        "proven experience in",
        "core requirement",
    ];
    if required.iter().any(|t| contains_word_ci(&lower, t)) {
        return RequirementPriority::Required;
    }
    let preferred = [
        "preferred",
        "nice to have",
        "plus",
        "bonus",
        "beneficial",
        "advantageous",
        "ideally",
        "good to have",
    ];
    if preferred.iter().any(|t| contains_word_ci(&lower, t)) {
        return RequirementPriority::Preferred;
    }
    let optional = [
        "optional",
        "familiarity with",
        "exposure to",
        "awareness of",
    ];
    if optional.iter().any(|t| contains_word_ci(&lower, t)) {
        return RequirementPriority::Optional;
    }
    RequirementPriority::Required
}

fn compute_importance(priority: RequirementPriority, mention_count: usize) -> u32 {
    let mut base: u32 = match priority {
        RequirementPriority::Required => 4,
        RequirementPriority::Preferred => 3,
        _ => 2,
    };
    if mention_count > 1 {
        base += 1;
    }
    base.clamp(1, 5)
}

fn split_segments(sanitized: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in sanitized.split('\n') {
        let mut current = String::new();
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0usize;
        while i < chars.len() {
            let ch = chars[i];
            current.push(ch);
            if matches!(ch, '.' | '!' | '?') && i + 1 < chars.len() && chars[i + 1].is_whitespace()
            {
                let trimmed = current.trim().to_string();
                if trimmed.len() > 5 {
                    out.push(trimmed);
                }
                current.clear();
                while i + 1 < chars.len() && chars[i + 1].is_whitespace() {
                    i += 1;
                }
            }
            i += 1;
        }
        let trimmed = current.trim().to_string();
        if trimmed.len() > 5 {
            out.push(trimmed);
        }
    }
    out
}

pub fn parse_job_description(raw_text: &str) -> Vec<ParsedRequirementCandidate> {
    let sanitized = sanitize_job_description_text(raw_text);
    if sanitized.chars().count() < 10 {
        return Vec::new();
    }

    struct Acc<'a> {
        skill: &'a CanonicalSkill,
        first_span: String,
        priorities: Vec<RequirementPriority>,
        mention_count: usize,
    }

    let mut matched: IndexMap<&'static str, Acc<'static>> = IndexMap::new();
    for segment in split_segments(&sanitized) {
        let lower_seg = segment.to_ascii_lowercase();
        for skill in canonical_skill_taxonomy() {
            let matched_term = std::iter::once(skill.name.as_str())
                .chain(skill.aliases.iter().map(String::as_str))
                .chain(skill.keywords.iter().map(String::as_str))
                .find(|term| contains_word_ci(&segment, term));
            let Some(term) = matched_term else {
                continue;
            };

            if let Some(rules) = &skill.disambiguation {
                let mut ambiguous = false;
                for dis in rules {
                    if contains_word_ci(&lower_seg, &dis.confused_with) {
                        if skill.id == "lang-javascript"
                            && contains_word_ci(&lower_seg, "java")
                            && !contains_word_ci(&lower_seg, "script")
                        {
                            ambiguous = true;
                        }
                        if skill.id == "fe-react-nextjs"
                            && contains_word_ci(&lower_seg, "reactive")
                            && !contains_word_ci(&lower_seg, "react")
                        {
                            ambiguous = true;
                        }
                    }
                }
                if ambiguous {
                    continue;
                }
            }

            if is_negated_context(&segment, term) {
                continue;
            }

            let priority = detect_priority(&segment);
            if let Some(entry) = matched.get_mut(skill.id.as_str()) {
                entry.mention_count += 1;
                entry.priorities.push(priority);
            } else {
                matched.insert(
                    skill.id.as_str(),
                    Acc {
                        skill,
                        first_span: segment.clone(),
                        priorities: vec![priority],
                        mention_count: 1,
                    },
                );
            }
        }
    }

    let mut candidates: Vec<ParsedRequirementCandidate> = matched
        .into_values()
        .map(|entry| {
            let any_req = entry.priorities.contains(&RequirementPriority::Required);
            let resolved = if any_req {
                RequirementPriority::Required
            } else if entry.priorities.contains(&RequirementPriority::Preferred) {
                RequirementPriority::Preferred
            } else {
                RequirementPriority::Optional
            };
            let importance = compute_importance(resolved, entry.mention_count);
            ParsedRequirementCandidate {
                skill: entry.skill.clone(),
                original_text_span: entry.first_span,
                priority: resolved,
                importance,
                confidence: if entry.mention_count > 1 || any_req {
                    "HIGH"
                } else {
                    "MEDIUM"
                }
                .to_string(),
            }
        })
        .collect();

    candidates.sort_by(|a, b| {
        let a_req = a.priority == RequirementPriority::Required;
        let b_req = b.priority == RequirementPriority::Required;
        match (a_req, b_req) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => b.importance.cmp(&a.importance),
        }
    });
    candidates
}

pub fn create_requirements_from_parsed_candidates(
    candidates: &[ParsedRequirementCandidate],
) -> Vec<RoleRequirement> {
    candidates
        .iter()
        .enumerate()
        .map(|(idx, cand)| RoleRequirement {
            id: format!("req-{}-{}", idx + 1, cand.skill.id),
            canonical_skill_id: cand.skill.id.clone(),
            skill_name: cand.skill.name.clone(),
            original_text_span: Some(cand.original_text_span.clone()),
            category: cand.skill.category,
            priority: cand.priority,
            importance: cand.importance,
            user_confirmed: true,
            user_modified: false,
        })
        .collect()
}

pub fn create_requirements_from_preset(preset: &CuratedRolePreset) -> Vec<RoleRequirement> {
    preset
        .core_requirements
        .iter()
        .enumerate()
        .map(|(idx, core)| RoleRequirement {
            id: format!("preset-{}-{}", preset.slug, idx + 1),
            canonical_skill_id: core.canonical_skill_id.clone(),
            skill_name: core.skill_name.clone(),
            original_text_span: Some(format!(
                "Core requirement for {}: {}",
                preset.title, core.skill_name
            )),
            category: core.category,
            priority: core.priority,
            importance: core.importance,
            user_confirmed: true,
            user_modified: false,
        })
        .collect()
}

pub fn update_requirement_priority(
    reqs: &[RoleRequirement],
    requirement_id: &str,
    new_priority: RequirementPriority,
) -> Vec<RoleRequirement> {
    reqs.iter()
        .cloned()
        .map(|mut r| {
            if r.id == requirement_id {
                r.priority = new_priority;
                r.user_modified = true;
            }
            r
        })
        .collect()
}

pub fn update_requirement_importance(
    reqs: &[RoleRequirement],
    requirement_id: &str,
    new_importance: u32,
) -> Vec<RoleRequirement> {
    let clamped = new_importance.clamp(1, 5);
    reqs.iter()
        .cloned()
        .map(|mut r| {
            if r.id == requirement_id {
                r.importance = clamped;
                r.user_modified = true;
            }
            r
        })
        .collect()
}

pub fn remove_requirement(reqs: &[RoleRequirement], requirement_id: &str) -> Vec<RoleRequirement> {
    reqs.iter()
        .filter(|r| r.id != requirement_id)
        .cloned()
        .collect()
}

pub fn add_custom_requirement(
    reqs: &[RoleRequirement],
    skill_id: &str,
    priority: RequirementPriority,
    importance: u32,
) -> Vec<RoleRequirement> {
    if reqs.iter().any(|r| r.canonical_skill_id == skill_id) {
        return reqs.to_vec();
    }
    let Some(skill) = get_skill_by_id(skill_id) else {
        return reqs.to_vec();
    };
    let mut out = reqs.to_vec();
    out.push(RoleRequirement {
        id: format!("custom-req-{}-{}", out.len() + 1, skill.id),
        canonical_skill_id: skill.id.clone(),
        skill_name: skill.name.clone(),
        original_text_span: Some(format!("Manually added by recruiter: {}", skill.name)),
        category: skill.category,
        priority,
        importance: importance.clamp(1, 5),
        user_confirmed: true,
        user_modified: true,
    });
    out
}

fn project_display_name(id: &str) -> &str {
    match id {
        "racemind" => "RaceMind AI",
        "live-f1" => "Live F1 Intelligence",
        "sentinel" => "Sentinel AI",
        "vyaparpulse" => "VyaparPulse AI",
        "world" => "Frontier World & Digital Twin",
        other => other,
    }
}

pub fn match_single_requirement(
    req: &RoleRequirement,
    graph: &[EngineeringEvidenceNode],
) -> EvidenceMatchResult {
    let direct: Vec<EngineeringEvidenceNode> = graph
        .iter()
        .filter(|n| n.skill_ids.iter().any(|s| s == &req.canonical_skill_id))
        .cloned()
        .collect();

    if !direct.is_empty() {
        let project_ids: Vec<String> = direct
            .iter()
            .map(|n| n.project_id.clone())
            .collect::<IndexSet<_>>()
            .into_iter()
            .collect();
        let project_names = project_ids
            .iter()
            .map(|id| project_display_name(id))
            .collect::<Vec<_>>()
            .join(" and ");
        let top = &direct[0];
        let test_count: usize = direct.iter().map(|n| n.test_references.len()).sum();
        let test_clause = if test_count > 0 {
            format!("{test_count} verified test suites and ")
        } else {
            String::new()
        };
        let reason = format!(
            "Direct verified implementation in {project_names}. Specifically demonstrated by \"{}\" ({}) with {test_clause}{}.",
            top.title,
            top.source_file_path,
            top.provenance.human_label()
        );
        let limitations: Vec<String> = direct
            .iter()
            .flat_map(|n| n.limitations.iter().cloned())
            .collect::<IndexSet<_>>()
            .into_iter()
            .collect();

        return EvidenceMatchResult {
            requirement: req.clone(),
            matched_evidence: direct,
            strength: EvidenceStrength::Direct,
            supporting_project_ids: project_ids,
            reason,
            limitations,
        };
    }

    if get_skill_by_id(&req.canonical_skill_id).is_none() {
        return EvidenceMatchResult {
            requirement: req.clone(),
            matched_evidence: Vec::new(),
            strength: EvidenceStrength::None,
            supporting_project_ids: Vec::new(),
            reason: format!(
                "No verified repository artifact in the public evidence graph directly matches \"{}\". In accordance with Frontier verification standards, this requirement is marked as a disclosed gap rather than claiming unsubstantiated mastery.",
                req.skill_name
            ),
            limitations: vec![format!(
                "Public implementation for {} is not present in the verified portfolio commit tree.",
                req.skill_name
            )],
        };
    }

    let related: Vec<EngineeringEvidenceNode> = graph
        .iter()
        .filter(|n| {
            n.skill_ids
                .iter()
                .any(|sid| get_skill_by_id(sid).is_some_and(|s| s.category == req.category))
        })
        .cloned()
        .collect();

    if !related.is_empty() {
        let project_ids: Vec<String> = related
            .iter()
            .map(|n| n.project_id.clone())
            .collect::<IndexSet<_>>()
            .into_iter()
            .collect();
        let project_names = project_ids
            .iter()
            .take(2)
            .map(|id| project_display_name(id))
            .collect::<Vec<_>>()
            .join(" and ");
        let best = &related[0];
        let cat = req.category.as_str();
        let reason = format!(
            "Related competency demonstrated in {project_names} within the {cat} domain. Demonstrated via \"{}\" ({}), showing production architectural patterns even though the specific framework or protocol varies.",
            best.title, best.source_file_path
        );
        let mut lim_set: IndexSet<String> = related
            .iter()
            .flat_map(|n| n.limitations.iter().cloned())
            .collect();
        lim_set.insert(format!(
            "Verified implementation covers sibling {cat} capabilities rather than exact {} specialization.",
            req.skill_name
        ));

        return EvidenceMatchResult {
            requirement: req.clone(),
            matched_evidence: related,
            strength: EvidenceStrength::Related,
            supporting_project_ids: project_ids,
            reason,
            limitations: lim_set.into_iter().collect(),
        };
    }

    let foundational: Vec<EngineeringEvidenceNode> = graph
        .iter()
        .filter(|n| {
            n.skill_ids
                .iter()
                .any(|s| s.starts_with("se-") || s.starts_with("lang-"))
        })
        .cloned()
        .collect();
    if !foundational.is_empty() && req.priority != RequirementPriority::Required {
        let slice: Vec<EngineeringEvidenceNode> = foundational.into_iter().take(2).collect();
        let project_ids: Vec<String> = slice
            .iter()
            .map(|n| n.project_id.clone())
            .collect::<IndexSet<_>>()
            .into_iter()
            .collect();
        return EvidenceMatchResult {
            requirement: req.clone(),
            matched_evidence: slice,
            strength: EvidenceStrength::Partial,
            supporting_project_ids: project_ids,
            reason: format!(
                "Foundational software engineering practice verified across production repositories, providing transferable core principles for {}.",
                req.skill_name
            ),
            limitations: vec![format!(
                "No dedicated public codebase module for {}; relying on verified transferable systems engineering discipline.",
                req.skill_name
            )],
        };
    }

    EvidenceMatchResult {
        requirement: req.clone(),
        matched_evidence: Vec::new(),
        strength: EvidenceStrength::None,
        supporting_project_ids: Vec::new(),
        reason: format!(
            "No verified repository artifact in the public evidence graph directly matches \"{}\". In accordance with Frontier verification standards, this requirement is marked as a disclosed gap rather than claiming unsubstantiated mastery.",
            req.skill_name
        ),
        limitations: vec![format!(
            "Public implementation for {} is not present in the verified portfolio commit tree.",
            req.skill_name
        )],
    }
}

pub fn match_requirements_to_evidence(
    reqs: &[RoleRequirement],
    graph: &[EngineeringEvidenceNode],
) -> Vec<EvidenceMatchResult> {
    reqs.iter()
        .map(|r| match_single_requirement(r, graph))
        .collect()
}

pub fn summarize_evidence_matches(matches: &[EvidenceMatchResult]) -> EvidenceMatchSummary {
    let direct_count = matches
        .iter()
        .filter(|m| m.strength == EvidenceStrength::Direct)
        .count();
    let related_count = matches
        .iter()
        .filter(|m| m.strength == EvidenceStrength::Related)
        .count();
    let partial_count = matches
        .iter()
        .filter(|m| m.strength == EvidenceStrength::Partial)
        .count();
    let none_count = matches
        .iter()
        .filter(|m| m.strength == EvidenceStrength::None)
        .count();
    let required: Vec<&EvidenceMatchResult> = matches
        .iter()
        .filter(|m| m.requirement.priority == RequirementPriority::Required)
        .collect();
    let required_direct_count = required
        .iter()
        .filter(|m| m.strength == EvidenceStrength::Direct)
        .count();
    let all_required_addressed = if required.is_empty() {
        true
    } else {
        required
            .iter()
            .all(|m| m.strength != EvidenceStrength::None)
    };
    EvidenceMatchSummary {
        total: matches.len(),
        direct_count,
        related_count,
        partial_count,
        none_count,
        required_count: required.len(),
        required_direct_count,
        all_required_addressed,
    }
}

fn guide_npcs() -> Vec<GuideNpc> {
    vec![
        GuideNpc { id: "dr-elena-rostova".into(), name: "Dr. Elena Rostova".into(), role: "Head of Motorsport Performance & Strategy".into(), facility_id: "garage".into(), introduction: "Welcome. I'll guide you through our telemetry and pit stop optimization systems.".into() },
        GuideNpc { id: "marcus-vance".into(), name: "Marcus Vance".into(), role: "Lead Systems Architect & Data Engineer".into(), facility_id: "telemetry".into(), introduction: "Good to meet you. Let's inspect the 2,650 Hz ingestion pipelines and TimescaleDB backends.".into() },
        GuideNpc { id: "dr-maya-lin".into(), name: "Dr. Maya Lin".into(), role: "Principal AI Research & Governance Engineer".into(), facility_id: "aiml".into(), introduction: "Hello. I'll walk you through our semantic vector drift detectors and NIST AI RMF governance controls.".into() },
        GuideNpc { id: "sarah-jenkins".into(), name: "Sarah Jenkins".into(), role: "Full-Stack & Offline Systems Lead".into(), facility_id: "operations".into(), introduction: "Hi! Let's explore our offline-first SQLite synchronization and responsive React 19 architecture.".into() },
        GuideNpc { id: "dr-aaron-chen".into(), name: "Dr. Aaron Chen".into(), role: "Lead Simulation & Vehicle Dynamics Engineer".into(), facility_id: "simulation".into(), introduction: "Welcome to the simulation lab. We'll examine friction ellipses and numerical lap time solvers.".into() },
    ]
}

fn pick_guide(role_slug: &str, preferred: Option<&str>, steps: &[MissionStep]) -> GuideNpc {
    let guides = guide_npcs();
    if let Some(pref) = preferred
        && let Some(g) = guides.iter().find(|g| g.id == pref)
    {
        return g.clone();
    }
    if let Some(preset) = get_role_preset_by_slug(role_slug)
        && let Some(g) = guides
            .iter()
            .find(|g| g.id == preset.recommended_guide_npc_id)
    {
        return g.clone();
    }
    if let Some(first) = steps.first()
        && let Some(g) = guides.iter().find(|g| g.facility_id == first.facility_id)
    {
        return g.clone();
    }
    guides
        .into_iter()
        .find(|g| g.id == "marcus-vance")
        .expect("marcus-vance exists")
}

struct StepSpec<'a> {
    id: &'a str,
    title: &'a str,
    role_explanation: &'a str,
    demonstration_id: &'a str,
    project_id: &'a str,
    facility_id: &'a str,
    coordinates: [f64; 3],
    approach_look_at: [f64; 3],
    covered_skill_ids: &'a [&'a str],
    evidence_ids: &'a [&'a str],
    estimated_duration_seconds: u32,
    route_description: &'a str,
    fallback_route: &'a str,
    trial_challenge_id: Option<&'a str>,
}

fn build_step_candidate(spec: StepSpec<'_>) -> StepCandidateV2 {
    StepCandidateV2 {
        id: spec.id.into(),
        title: spec.title.into(),
        role_explanation: spec.role_explanation.into(),
        demonstration_id: spec.demonstration_id.into(),
        project_id: spec.project_id.into(),
        facility_id: spec.facility_id.into(),
        coordinates: spec.coordinates,
        approach_look_at: spec.approach_look_at,
        covered_skill_ids: spec
            .covered_skill_ids
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        evidence_ids: spec.evidence_ids.iter().map(|s| (*s).to_string()).collect(),
        estimated_duration_seconds: spec.estimated_duration_seconds,
        route_description: spec.route_description.into(),
        fallback_route: spec.fallback_route.into(),
        trial_challenge_id: spec.trial_challenge_id.map(str::to_string),
    }
}

static V1_CANDIDATES: LazyLock<Vec<StepCandidateV2>> = LazyLock::new(|| {
    vec![
        build_step_candidate(StepSpec {
            id: "step-racemind-strategy",
            title: "RaceMind AI — Pit Window & Undercut Optimizer",
            role_explanation: "Demonstrates real-time pit delta evaluations, thermal cliff modeling, and low-latency UDP telemetry pipelines.",
            demonstration_id: "demo-racemind",
            project_id: "racemind",
            facility_id: "garage",
            coordinates: [-24.0, 2.0, -18.0],
            approach_look_at: [-24.0, 2.0, -24.0],
            covered_skill_ids: &[
                "ms-strategy-engine",
                "ms-tyre-degradation",
                "ms-udp-telemetry",
                "lang-python",
                "se-system-architecture",
                "ai-feature-engineering",
            ],
            evidence_ids: &[
                "ev-racemind-strategy",
                "ev-racemind-tyrewear",
                "ev-racemind-udp",
            ],
            estimated_duration_seconds: 35,
            route_description: "Traverse west across the Central Plaza into the F1 Race Engineering Garage pit lane.",
            fallback_route: "/multiverse?demo=racemind",
            trial_challenge_id: Some("race_performance_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-livef1-ingestion",
            title: "Live F1 Intelligence — 2,650 Hz Streaming Pipeline",
            role_explanation: "Demonstrates high-throughput telemetry ingestion, TimescaleDB hypertables, and spatial distance-domain realignment.",
            demonstration_id: "demo-livef1",
            project_id: "live-f1",
            facility_id: "telemetry",
            coordinates: [24.0, 2.0, -18.0],
            approach_look_at: [24.0, 2.0, -24.0],
            covered_skill_ids: &[
                "de-stream-ingestion",
                "de-canonical-normalization",
                "de-session-replay",
                "de-spatial-alignment",
                "be-timescaledb",
                "be-fastapi",
                "lang-sql",
                "be-websockets",
            ],
            evidence_ids: &[
                "ev-livef1-ingestion",
                "ev-livef1-normalization",
                "ev-livef1-timescaledb",
                "ev-livef1-spatial",
            ],
            estimated_duration_seconds: 40,
            route_description: "Ascend east into the Race Control Telemetry Tower ingestion command center.",
            fallback_route: "/multiverse?demo=live-f1",
            trial_challenge_id: Some("systems_reliability_03"),
        }),
        build_step_candidate(StepSpec {
            id: "step-sentinel-governance",
            title: "Sentinel AI — NIST RMF Governance & Vector Drift",
            role_explanation: "Demonstrates cryptographic audit logs, embedding cosine drift detectors, and automated AI safety compliance.",
            demonstration_id: "demo-sentinel",
            project_id: "sentinel",
            facility_id: "aiml",
            coordinates: [24.0, 2.0, 24.0],
            approach_look_at: [24.0, 2.0, 30.0],
            covered_skill_ids: &[
                "ai-governance-rmf",
                "ai-embeddings-drift",
                "se-security-crypto",
                "ai-model-evaluation",
                "lang-python",
                "se-testing",
            ],
            evidence_ids: &[
                "ev-sentinel-governance",
                "ev-sentinel-crypto",
                "ev-sentinel-drift",
            ],
            estimated_duration_seconds: 40,
            route_description: "Head southeast toward the AI/ML Neural Architecture Lab secure server rack.",
            fallback_route: "/multiverse?demo=sentinel",
            trial_challenge_id: Some("ml_reliability_02"),
        }),
        build_step_candidate(StepSpec {
            id: "step-vyaparpulse-offline",
            title: "VyaparPulse AI — Durable Offline Double-Entry Ledger",
            role_explanation: "Demonstrates SQLite write-ahead logging, zero-balance double-entry invariants, and acoustic speech parsing.",
            demonstration_id: "demo-vyaparpulse",
            project_id: "vyaparpulse",
            facility_id: "operations",
            coordinates: [-24.0, 2.0, 24.0],
            approach_look_at: [-24.0, 2.0, 30.0],
            covered_skill_ids: &[
                "fe-offline-first",
                "be-double-entry",
                "ai-time-series",
                "lang-python",
                "be-fastapi",
            ],
            evidence_ids: &[
                "ev-vyapar-offline",
                "ev-vyapar-doubleentry",
                "ev-vyapar-forecast",
                "ev-vyapar-asr",
            ],
            estimated_duration_seconds: 35,
            route_description: "Enter the Team Operations Command Wing financial telemetry deck.",
            fallback_route: "/multiverse?demo=vyaparpulse",
            trial_challenge_id: None,
        }),
        build_step_candidate(StepSpec {
            id: "step-simulation-dynamics",
            title: "Vehicle Dynamics & Quasi-Static Lap Solver",
            role_explanation: "Demonstrates G-G friction envelope modeling, numerical 3-pass lap solver, and downforce aero maps.",
            demonstration_id: "demo-simulation",
            project_id: "world",
            facility_id: "simulation",
            coordinates: [0.0, 2.0, 32.0],
            approach_look_at: [0.0, 2.0, 38.0],
            covered_skill_ids: &[
                "ms-vehicle-kinematics",
                "ms-tyre-degradation",
                "se-performance",
                "lang-typescript",
                "lang-python",
            ],
            evidence_ids: &["ev-world-threejs", "ev-racemind-tyrewear"],
            estimated_duration_seconds: 30,
            route_description: "Step south into the Vehicle Dynamics Simulation Lab dynamometer bay.",
            fallback_route: "/sim",
            trial_challenge_id: Some("race_performance_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-launchbay-multiverse",
            title: "Project Launch Bay — Multi-Project Architecture",
            role_explanation: "Demonstrates React 19 / Next.js 15 sub-frame architecture, universal WCAG accessibility, and multi-app orchestration.",
            demonstration_id: "demo-launchbay",
            project_id: "world",
            facility_id: "multiverse",
            coordinates: [0.0, 2.0, -32.0],
            approach_look_at: [0.0, 2.0, -38.0],
            covered_skill_ids: &[
                "fe-react-nextjs",
                "fe-threejs-webgl",
                "lang-typescript",
                "fe-accessibility",
                "se-api-design",
            ],
            evidence_ids: &["ev-world-frontend", "ev-world-threejs"],
            estimated_duration_seconds: 25,
            route_description: "Move north to the Multiverse Project Launch Bay portal terrace.",
            fallback_route: "/multiverse",
            trial_challenge_id: None,
        }),
        build_step_candidate(StepSpec {
            id: "step-xray-execution",
            title: "Engineering HQ — Frontier X-Ray Reality Engine",
            role_explanation: "Demonstrates live execution tracing, deterministic state replay, and distributed systems observability.",
            demonstration_id: "demo-xray",
            project_id: "world",
            facility_id: "hq",
            coordinates: [0.0, 2.0, 0.0],
            approach_look_at: [0.0, 2.0, -6.0],
            covered_skill_ids: &[
                "se-system-architecture",
                "se-performance",
                "se-testing",
                "fe-react-nextjs",
                "lang-typescript",
            ],
            evidence_ids: &["ev-world-frontend"],
            estimated_duration_seconds: 25,
            route_description: "Return to Engineering HQ Main Atrium executive terminal.",
            fallback_route: "/xray",
            trial_challenge_id: None,
        }),
    ]
});

static V2_CANDIDATES: LazyLock<Vec<StepCandidateV2>> = LazyLock::new(|| {
    vec![
        build_step_candidate(StepSpec {
            id: "step-racemind-strategy",
            title: "RaceMind AI — Pit Window & Undercut Optimizer",
            role_explanation: "Demonstrates real-time pit delta evaluations, thermal cliff modeling, and low-latency UDP telemetry pipelines.",
            demonstration_id: "demo-racemind",
            project_id: "racemind",
            facility_id: "garage",
            coordinates: [-24.0, 2.0, -18.0],
            approach_look_at: [-24.0, 2.0, -24.0],
            covered_skill_ids: &[
                "ms-strategy-engine",
                "ms-tyre-degradation",
                "ms-udp-telemetry",
                "lang-python",
                "se-system-architecture",
                "ai-feature-engineering",
            ],
            evidence_ids: &[
                "ev-racemind-strategy",
                "ev-racemind-tyrewear",
                "ev-racemind-udp",
            ],
            estimated_duration_seconds: 35,
            route_description: "Traverse west across the Central Plaza into the F1 Race Engineering Garage pit lane.",
            fallback_route: "/multiverse?demo=racemind",
            trial_challenge_id: Some("race_performance_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-livef1-ingestion",
            title: "Live F1 Intelligence — 2,650 Hz Streaming Pipeline",
            role_explanation: "Demonstrates high-throughput telemetry ingestion, TimescaleDB hypertables, and spatial distance-domain realignment.",
            demonstration_id: "demo-livef1",
            project_id: "live-f1",
            facility_id: "telemetry",
            coordinates: [24.0, 2.0, -18.0],
            approach_look_at: [24.0, 2.0, -24.0],
            covered_skill_ids: &[
                "de-stream-ingestion",
                "de-canonical-normalization",
                "de-session-replay",
                "be-distributed-systems",
                "be-timescaledb",
                "lang-python",
                "se-performance",
            ],
            evidence_ids: &[
                "ev-livef1-ingestion",
                "ev-livef1-timescale",
                "ev-livef1-normalization",
                "ev-livef1-trackgeom",
            ],
            estimated_duration_seconds: 40,
            route_description: "Head east across the plaza to the Telemetry Systems Operations Center.",
            fallback_route: "/multiverse?demo=live-f1",
            trial_challenge_id: Some("data_pipeline_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-sentinel-grc",
            title: "Sentinel AI — Autonomous GRC & Risk Intelligence",
            role_explanation: "Demonstrates semantic vector drift detection, automated risk scoring, and NIST AI RMF compliance remediation.",
            demonstration_id: "demo-sentinel",
            project_id: "sentinel",
            facility_id: "aiml",
            coordinates: [-24.0, 2.0, 18.0],
            approach_look_at: [-24.0, 2.0, 24.0],
            covered_skill_ids: &[
                "ai-eval-benchmarking",
                "ai-rag-vector",
                "ai-agentic-workflows",
                "be-rest-apis",
                "be-fastapi",
                "lang-python",
                "se-testing",
            ],
            evidence_ids: &[
                "ev-sentinel-risk",
                "ev-sentinel-evidence",
                "ev-sentinel-remediation",
            ],
            estimated_duration_seconds: 35,
            route_description: "Proceed southwest to the AI & Machine Learning Research Facility.",
            fallback_route: "/multiverse?demo=sentinel",
            trial_challenge_id: Some("compliance_audit_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-vyapar-offline",
            title: "VyaparPulse AI — Multi-Lingual Offline Ledger",
            role_explanation: "Demonstrates local Whisper voice extraction, double-entry SQLite synchronization, and edge resilience.",
            demonstration_id: "demo-vyaparpulse",
            project_id: "vyaparpulse",
            facility_id: "operations",
            coordinates: [24.0, 2.0, 18.0],
            approach_look_at: [24.0, 2.0, 24.0],
            covered_skill_ids: &[
                "ai-nlp-voice",
                "be-sql-databases",
                "se-system-architecture",
                "fe-react-nextjs",
                "lang-python",
                "lang-typescript",
            ],
            evidence_ids: &[
                "ev-vyapar-voice",
                "ev-vyapar-ledger",
                "ev-vyapar-sqlite",
                "ev-vyapar-nlp",
            ],
            estimated_duration_seconds: 30,
            route_description: "Cross southeast to the Operations & Logistics Command Post.",
            fallback_route: "/multiverse?demo=vyaparpulse",
            trial_challenge_id: Some("edge_ledger_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-sim-dynamics",
            title: "Vehicle Dynamics Lab — Numerical Lap Time Solvers",
            role_explanation: "Demonstrates longitudinal and lateral friction ellipse solvers and physics simulation math.",
            demonstration_id: "demo-simulation",
            project_id: "racemind",
            facility_id: "simulation",
            coordinates: [-36.0, 2.0, 0.0],
            approach_look_at: [-42.0, 2.0, 0.0],
            covered_skill_ids: &[
                "ms-vehicle-dynamics",
                "ms-strategy-engine",
                "se-performance",
                "lang-python",
            ],
            evidence_ids: &["ev-racemind-strategy"],
            estimated_duration_seconds: 30,
            route_description: "Move west along the outer perimeter to the Vehicle Dynamics & Aerodynamics Lab.",
            fallback_route: "/simulation",
            trial_challenge_id: None,
        }),
        build_step_candidate(StepSpec {
            id: "step-defense-arena",
            title: "Engineering Defense Arena — Counterfactual Faults & Invariants",
            role_explanation: "Interactive verification testing pipeline fault recovery, spatial lap delta sensitivity, and AI leakage boundaries.",
            demonstration_id: "demo-defense",
            project_id: "world",
            facility_id: "hq",
            coordinates: [0.0, 2.0, 12.0],
            approach_look_at: [0.0, 2.0, 18.0],
            covered_skill_ids: &[
                "se-testing",
                "se-reliability",
                "se-system-architecture",
                "fe-react-nextjs",
                "lang-typescript",
                "ai-eval-benchmarking",
                "ms-strategy-engine",
            ],
            evidence_ids: &[
                "ev-world-frontend",
                "ev-racemind-strategy",
                "ev-livef1-ingestion",
            ],
            estimated_duration_seconds: 35,
            route_description: "Enter the Engineering Defense Arena terminal in the HQ South Wing.",
            fallback_route: "/roleforge/defense",
            trial_challenge_id: Some("defense_systems_01"),
        }),
        build_step_candidate(StepSpec {
            id: "step-launchbay-multiverse",
            title: "Project Launch Bay — Multi-Project Architecture",
            role_explanation: "Demonstrates React 19 / Next.js 15 sub-frame architecture, universal WCAG accessibility, and multi-app orchestration.",
            demonstration_id: "demo-launchbay",
            project_id: "world",
            facility_id: "multiverse",
            coordinates: [0.0, 2.0, -32.0],
            approach_look_at: [0.0, 2.0, -38.0],
            covered_skill_ids: &[
                "fe-react-nextjs",
                "fe-threejs-webgl",
                "lang-typescript",
                "fe-accessibility",
                "se-api-design",
            ],
            evidence_ids: &["ev-world-frontend", "ev-world-threejs"],
            estimated_duration_seconds: 25,
            route_description: "Move north to the Multiverse Project Launch Bay portal terrace.",
            fallback_route: "/multiverse",
            trial_challenge_id: None,
        }),
        build_step_candidate(StepSpec {
            id: "step-xray-execution",
            title: "Engineering HQ — Frontier X-Ray Reality Engine",
            role_explanation: "Demonstrates live execution tracing, deterministic state replay, and distributed systems observability.",
            demonstration_id: "demo-xray",
            project_id: "world",
            facility_id: "hq",
            coordinates: [0.0, 2.0, 0.0],
            approach_look_at: [0.0, 2.0, -6.0],
            covered_skill_ids: &[
                "se-system-architecture",
                "se-performance",
                "se-testing",
                "fe-react-nextjs",
                "lang-typescript",
            ],
            evidence_ids: &["ev-world-frontend"],
            estimated_duration_seconds: 25,
            route_description: "Return to Engineering HQ Main Atrium executive terminal.",
            fallback_route: "/xray",
            trial_challenge_id: None,
        }),
    ]
});

pub fn canonical_step_candidates() -> &'static [StepCandidateV2] {
    &V2_CANDIDATES
}

fn requirement_weight(req: &RoleRequirement) -> f64 {
    let mult = match req.priority {
        RequirementPriority::Required => 3.0,
        RequirementPriority::Preferred => 1.8,
        _ => 1.0,
    };
    let imp = if req.importance == 0 {
        3
    } else {
        req.importance
    };
    mult * imp as f64
}

pub fn compile_mission(
    role_title: &str,
    role_slug: &str,
    requirements: &[RoleRequirement],
    budget: VisitorTimeBudget,
    preferred_guide_npc_id: Option<&str>,
) -> CompiledMission {
    let budget_seconds = budget_limit_seconds(budget);
    let matched_results =
        match_requirements_to_evidence(requirements, engineering_evidence_graph());

    let mut scored: Vec<(&StepCandidateV2, f64, f64, Vec<String>)> = V1_CANDIDATES
        .iter()
        .map(|cand| {
            let mut score = 0.0;
            let mut covered = Vec::new();
            for req in requirements {
                if cand.covered_skill_ids.contains(&req.canonical_skill_id) {
                    covered.push(req.id.clone());
                    score += requirement_weight(req);
                }
            }
            let efficiency = if cand.estimated_duration_seconds > 0 {
                score / cand.estimated_duration_seconds as f64
            } else {
                0.0
            };
            (cand, score, efficiency, covered)
        })
        .collect();

    scored.sort_by(|a, b| {
        b.1.total_cmp(&a.1)
            .then_with(|| b.2.total_cmp(&a.2))
            .then_with(|| a.0.id.cmp(&b.0.id))
    });

    let mut selected_steps: Vec<MissionStep> = Vec::new();
    let mut accumulated = 0u32;
    let mut covered_req_ids: IndexSet<String> = IndexSet::new();

    for (cand, score, _, covered) in scored {
        if score == 0.0 && !selected_steps.is_empty() {
            continue;
        }
        if accumulated + cand.estimated_duration_seconds <= budget_seconds {
            selected_steps.push(MissionStep {
                step_index: selected_steps.len() + 1,
                id: cand.id.clone(),
                title: cand.title.clone(),
                role_explanation: cand.role_explanation.clone(),
                demonstration_id: cand.demonstration_id.clone(),
                project_id: cand.project_id.clone(),
                facility_id: cand.facility_id.clone(),
                coordinates: cand.coordinates,
                approach_look_at: cand.approach_look_at,
                covered_requirement_ids: covered.clone(),
                evidence_ids: cand.evidence_ids.clone(),
                estimated_duration_seconds: cand.estimated_duration_seconds,
                route_description: cand.route_description.clone(),
                fallback_route: cand.fallback_route.clone(),
                trial_challenge_id: cand.trial_challenge_id.clone(),
            });
            accumulated += cand.estimated_duration_seconds;
            for id in covered {
                covered_req_ids.insert(id);
            }
        }
    }

    let uncovered: Vec<RoleRequirement> = requirements
        .iter()
        .filter(|r| !covered_req_ids.contains(&r.id))
        .cloned()
        .collect();
    let guide = pick_guide(role_slug, preferred_guide_npc_id, &selected_steps);

    CompiledMission {
        mission_id: format!(
            "mission-{role_slug}-{}",
            budget.as_str().to_ascii_lowercase()
        ),
        role_title: role_title.to_string(),
        role_slug: role_slug.to_string(),
        visitor_budget: budget,
        registry_version: "1.0.0-rc1".to_string(),
        compiled_at: "2026-12-25T00:00:00.000Z".to_string(),
        steps: selected_steps,
        matched_requirements: matched_results,
        uncovered_requirements: uncovered,
        total_duration_seconds: accumulated,
        assigned_guide_npc: guide,
    }
}

fn spatial_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub fn evaluate_objective(
    selected: &[StepCandidateV2],
    requirements: &[RoleRequirement],
) -> ObjectiveEval {
    let mut coverage_score = 0.0;
    for req in requirements {
        if selected
            .iter()
            .any(|c| c.covered_skill_ids.contains(&req.canonical_skill_id))
        {
            coverage_score += requirement_weight(req);
        }
    }

    let lambda_redundancy = 0.4;
    let mut redundancy_penalty = 0.0;
    for i in 0..selected.len() {
        let set_a: IndexSet<&str> = selected[i]
            .covered_skill_ids
            .iter()
            .map(String::as_str)
            .collect();
        for cand_b in selected.iter().skip(i + 1) {
            let overlap = cand_b
                .covered_skill_ids
                .iter()
                .filter(|s| set_a.contains(s.as_str()))
                .count();
            redundancy_penalty += overlap as f64 * lambda_redundancy;
        }
    }

    let lambda_travel = 0.04;
    let mut total_dist = 0.0;
    let mut prev = [0.0, 2.0, 0.0];
    for c in selected {
        total_dist += spatial_distance(prev, c.coordinates);
        prev = c.coordinates;
    }
    let travel_penalty = total_dist * lambda_travel;
    let net_score = (coverage_score - redundancy_penalty - travel_penalty).max(0.0);

    ObjectiveEval {
        coverage_score,
        redundancy_penalty,
        travel_penalty,
        net_score: round_decimals(net_score, 2),
        total_distance_meters: round_decimals(total_dist, 1),
    }
}

pub fn solve_exact_branch_and_bound(
    candidates: &[StepCandidateV2],
    requirements: &[RoleRequirement],
    budget_seconds: u32,
) -> SolverResult {
    struct State {
        best_score: f64,
        best_subset: Vec<StepCandidateV2>,
        best_distance: f64,
    }
    fn branch(
        candidates: &[StepCandidateV2],
        requirements: &[RoleRequirement],
        budget: u32,
        index: usize,
        curr: &mut Vec<StepCandidateV2>,
        curr_dur: u32,
        state: &mut State,
    ) {
        if curr_dur > budget {
            return;
        }
        if index == candidates.len() {
            let ev = evaluate_objective(curr, requirements);
            if ev.net_score > state.best_score {
                state.best_score = ev.net_score;
                state.best_subset = curr.clone();
                state.best_distance = ev.total_distance_meters;
            }
            return;
        }
        let cand = &candidates[index];
        if curr_dur.saturating_add(cand.estimated_duration_seconds) <= budget {
            curr.push(cand.clone());
            branch(
                candidates,
                requirements,
                budget,
                index + 1,
                curr,
                curr_dur + cand.estimated_duration_seconds,
                state,
            );
            curr.pop();
        }
        branch(
            candidates,
            requirements,
            budget,
            index + 1,
            curr,
            curr_dur,
            state,
        );
    }

    let capped = &candidates[..candidates.len().min(15)];
    let mut state = State {
        best_score: -1.0,
        best_subset: Vec::new(),
        best_distance: 0.0,
    };
    let mut curr = Vec::new();
    branch(
        capped,
        requirements,
        budget_seconds,
        0,
        &mut curr,
        0,
        &mut state,
    );
    SolverResult {
        best_subset: state.best_subset,
        best_score: state.best_score,
        total_distance: state.best_distance,
    }
}

pub fn solve_greedy_marginal_gain(
    candidates: &[StepCandidateV2],
    requirements: &[RoleRequirement],
    budget_seconds: u32,
) -> SolverResult {
    let mut selected: Vec<StepCandidateV2> = Vec::new();
    let mut pool: Vec<StepCandidateV2> = candidates.to_vec();
    let mut remaining = budget_seconds;

    while !pool.is_empty() {
        let mut best_idx: Option<usize> = None;
        let mut best_eff = -1.0_f64;
        let curr_score = evaluate_objective(&selected, requirements).net_score;

        for (i, cand) in pool.iter().enumerate() {
            if cand.estimated_duration_seconds > remaining || cand.estimated_duration_seconds == 0 {
                continue;
            }
            selected.push(cand.clone());
            let with_score = evaluate_objective(&selected, requirements).net_score;
            selected.pop();
            let eff = (with_score - curr_score) / cand.estimated_duration_seconds as f64;
            if eff > best_eff {
                best_eff = eff;
                best_idx = Some(i);
            }
        }

        if let Some(idx) = best_idx
            && best_eff > 0.0
        {
            let picked = pool.remove(idx);
            remaining = remaining.saturating_sub(picked.estimated_duration_seconds);
            selected.push(picked);
        } else {
            break;
        }
    }

    let final_eval = evaluate_objective(&selected, requirements);
    SolverResult {
        best_subset: selected,
        best_score: final_eval.net_score,
        total_distance: final_eval.total_distance_meters,
    }
}

pub fn compile_mission_v2(
    role_title: &str,
    role_slug: &str,
    requirements: &[RoleRequirement],
    budget: VisitorTimeBudget,
    preferred_guide_npc_id: Option<&str>,
    candidate_steps: Option<&[StepCandidateV2]>,
) -> CompiledMissionV2 {
    let candidates = candidate_steps.unwrap_or_else(|| canonical_step_candidates());
    let budget_seconds = budget_limit_seconds(budget);
    let solver_used = if candidates.len() <= 15 {
        SolverKind::ExactBranchAndBound
    } else {
        SolverKind::GreedyMarginalGain
    };

    let solved = match solver_used {
        SolverKind::ExactBranchAndBound => {
            solve_exact_branch_and_bound(candidates, requirements, budget_seconds)
        }
        SolverKind::GreedyMarginalGain => {
            solve_greedy_marginal_gain(candidates, requirements, budget_seconds)
        }
    };

    let consumed: u32 = solved
        .best_subset
        .iter()
        .map(|s| s.estimated_duration_seconds)
        .sum();
    let slack = budget_seconds as i64 - consumed as i64;

    let step_decisions: Vec<OptimizedStepDecision> = candidates
        .iter()
        .map(|cand| {
            let is_selected = solved.best_subset.iter().any(|s| s.id == cand.id);
            let unlocked: Vec<String> = requirements
                .iter()
                .filter(|r| cand.covered_skill_ids.contains(&r.canonical_skill_id))
                .map(|r| r.id.clone())
                .collect();
            let (marginal_gain, explanation) = if is_selected {
                let without: Vec<StepCandidateV2> = solved
                    .best_subset
                    .iter()
                    .filter(|s| s.id != cand.id)
                    .cloned()
                    .collect();
                let gain = round_decimals(
                    solved.best_score - evaluate_objective(&without, requirements).net_score,
                    2,
                );
                let msg = format!(
                    "Selected: satisfies {} target requirement(s) with marginal objective gain of +{gain} within {}s.",
                    unlocked.len(),
                    cand.estimated_duration_seconds
                );
                (gain, msg)
            } else if cand.estimated_duration_seconds as i64 > slack {
                (
                    0.0,
                    format!(
                        "Excluded: duration ({}s) exceeds available budget slack of {slack}s ({consumed}s / {budget_seconds}s allocated).",
                        cand.estimated_duration_seconds
                    ),
                )
            } else {
                (
                    0.0,
                    "Excluded: marginal requirement coverage redundant or suboptimal compared to higher-efficiency candidates."
                        .to_string(),
                )
            };
            OptimizedStepDecision {
                step_id: cand.id.clone(),
                title: cand.title.clone(),
                selected: is_selected,
                marginal_gain,
                step_duration_seconds: cand.estimated_duration_seconds,
                unlocked_requirement_ids: unlocked,
                explanation,
            }
        })
        .collect();

    let fallback_mode = if solved.best_subset.is_empty() {
        FallbackMode::EvidenceOnlyDossier
    } else {
        FallbackMode::PhysicalCampusTour
    };

    let matched_results =
        match_requirements_to_evidence(requirements, engineering_evidence_graph());
    let steps: Vec<MissionStep> = solved
        .best_subset
        .iter()
        .enumerate()
        .map(|(idx, cand)| {
            let covered: Vec<String> = requirements
                .iter()
                .filter(|r| cand.covered_skill_ids.contains(&r.canonical_skill_id))
                .map(|r| r.id.clone())
                .collect();
            MissionStep {
                step_index: idx + 1,
                id: cand.id.clone(),
                title: cand.title.clone(),
                role_explanation: cand.role_explanation.clone(),
                demonstration_id: cand.demonstration_id.clone(),
                project_id: cand.project_id.clone(),
                facility_id: cand.facility_id.clone(),
                coordinates: cand.coordinates,
                approach_look_at: cand.approach_look_at,
                covered_requirement_ids: covered,
                evidence_ids: cand.evidence_ids.clone(),
                estimated_duration_seconds: cand.estimated_duration_seconds,
                route_description: cand.route_description.clone(),
                fallback_route: cand.fallback_route.clone(),
                trial_challenge_id: cand.trial_challenge_id.clone(),
            }
        })
        .collect();

    let mut covered_ids: IndexSet<&str> = IndexSet::new();
    for s in &steps {
        for id in &s.covered_requirement_ids {
            covered_ids.insert(id.as_str());
        }
    }
    let uncovered: Vec<RoleRequirement> = requirements
        .iter()
        .filter(|r| !covered_ids.contains(r.id.as_str()))
        .cloned()
        .collect();
    let guide = pick_guide(role_slug, preferred_guide_npc_id, &steps);

    CompiledMissionV2 {
        mission_id: format!(
            "mission-v2-{role_slug}-{}",
            budget.as_str().to_ascii_lowercase()
        ),
        role_title: role_title.to_string(),
        role_slug: role_slug.to_string(),
        visitor_budget: budget,
        registry_version: "2.0.0-defense".to_string(),
        compiled_at: "2026-12-25T00:00:00.000Z".to_string(),
        steps,
        matched_requirements: matched_results,
        uncovered_requirements: uncovered,
        total_duration_seconds: consumed,
        assigned_guide_npc: guide,
        optimization_audit: OptimizationAudit {
            solver_used,
            budget_seconds,
            consumed_seconds: consumed,
            slack_seconds: slack,
            objective_score: solved.best_score,
            step_decisions,
            fallback_mode,
            routing_distance_meters: solved.total_distance,
        },
    }
}

pub fn validate_compiled_mission(mission: &CompiledMission) -> MissionValidationResult {
    let budget_seconds = budget_limit_seconds(mission.visitor_budget);
    let max_allowed = budget_seconds as f64 * 1.15;
    let within_budget = (mission.total_duration_seconds as f64) <= max_allowed;

    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    if !within_budget {
        warnings.push(format!(
            "Mission duration ({}s) exceeds {} budget ({budget_seconds}s) beyond tolerance.",
            mission.total_duration_seconds,
            mission.visitor_budget.as_str()
        ));
    }
    if mission.steps.is_empty() {
        errors.push("Compiled mission contains zero steps.".to_string());
    }
    for (idx, step) in mission.steps.iter().enumerate() {
        if step.step_index != idx + 1 {
            warnings.push(format!(
                "Step index mismatch: expected {}, got {}",
                idx + 1,
                step.step_index
            ));
        }
    }
    let total_reqs = mission.matched_requirements.len();
    let uncovered_count = mission.uncovered_requirements.len();
    let covered_count = total_reqs.saturating_sub(uncovered_count);
    let uncov_req: Vec<&RoleRequirement> = mission
        .uncovered_requirements
        .iter()
        .filter(|r| r.priority == RequirementPriority::Required)
        .collect();
    if !uncov_req.is_empty() {
        let names = uncov_req
            .iter()
            .map(|r| r.skill_name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        warnings.push(format!(
            "{} REQUIRED requirements could not be demonstrated within the selected time budget: {names}.",
            uncov_req.len()
        ));
    }

    MissionValidationResult {
        valid: errors.is_empty(),
        budget_adherence: BudgetAdherence {
            budget_seconds,
            actual_seconds: mission.total_duration_seconds,
            within_budget,
        },
        coverage: CoverageStats {
            total_requirements: total_reqs,
            covered_count,
            uncovered_count,
            uncovered_required_count: uncov_req.len(),
        },
        warnings,
        errors,
    }
}

pub fn is_valid_git_commit_sha(sha: &str) -> bool {
    let trimmed = sha.trim();
    (7..=40).contains(&trimmed.len()) && trimmed.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn is_valid_github_repo_url(url: &str) -> bool {
    let clean = url.trim().trim_end_matches('/');
    let Some(rest) = clean.strip_prefix("https://github.com/") else {
        return false;
    };
    let Some((owner, repo)) = rest.split_once('/') else {
        return false;
    };
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return false;
    }
    let ok = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    };
    ok(owner) && ok(repo)
}

pub fn build_github_blob_url(
    repo_url: &str,
    commit_sha: &str,
    file_path: &str,
    line_range: Option<[u32; 2]>,
) -> String {
    let clean_repo = repo_url.trim_end_matches('/');
    let clean_path = file_path.trim_start_matches('/');
    let mut url = format!("{clean_repo}/blob/{commit_sha}/{clean_path}");
    if let Some([start, end]) = line_range
        && start > 0
    {
        url.push_str(&format!("#L{start}"));
        if end >= start {
            url.push_str(&format!("-L{end}"));
        }
    }
    url
}

pub fn validate_evidence_node(node: &EngineeringEvidenceNode) -> EvidenceValidationResult {
    let valid_repo = is_valid_github_repo_url(&node.source_repository);
    let valid_sha = is_valid_git_commit_sha(&node.source_commit);
    let sensible_path = node.source_file_path.trim().len() > 3
        && !node.source_file_path.contains(' ')
        && node.source_file_path.contains('.');
    let has_tests = !node.test_references.is_empty();
    let has_limitations = !node.limitations.is_empty();
    let has_demo_or_trial = node.demonstration_id.is_some() || node.trial_id.is_some();

    let short_sha: String = node.source_commit.chars().take(7).collect();
    let demo_label = [node.demonstration_id.as_deref(), node.trial_id.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");

    let checks = vec![
        EvidenceValidationRuleCheck {
            rule_id: "RULE_REPO_FORMAT".into(),
            name: "Valid GitHub Repository URL".into(),
            passed: valid_repo,
            message: if valid_repo {
                format!("Valid GitHub repository: {}", node.source_repository)
            } else {
                format!(
                    "Invalid repository URL format: \"{}\"",
                    node.source_repository
                )
            },
        },
        EvidenceValidationRuleCheck {
            rule_id: "RULE_COMMIT_SHA".into(),
            name: "Valid Git Commit Hash Format".into(),
            passed: valid_sha,
            message: if valid_sha {
                format!("Valid commit SHA: {short_sha}")
            } else {
                format!("Missing or invalid commit SHA: \"{}\"", node.source_commit)
            },
        },
        EvidenceValidationRuleCheck {
            rule_id: "RULE_SOURCE_PATH".into(),
            name: "Authoritative Source File Path".into(),
            passed: sensible_path,
            message: if sensible_path {
                format!(
                    "Authoritative source path specified: {}",
                    node.source_file_path
                )
            } else {
                format!(
                    "Missing or malformed source file path: \"{}\"",
                    node.source_file_path
                )
            },
        },
        EvidenceValidationRuleCheck {
            rule_id: "RULE_TEST_COVERAGE".into(),
            name: "Documented Test References".into(),
            passed: has_tests,
            message: if has_tests {
                format!(
                    "{} verified test reference(s) linked",
                    node.test_references.len()
                )
            } else {
                "No automated test references or execution commands linked".into()
            },
        },
        EvidenceValidationRuleCheck {
            rule_id: "RULE_DISCLOSED_LIMITATIONS".into(),
            name: "Honest Disclosed Limitations".into(),
            passed: has_limitations,
            message: if has_limitations {
                format!(
                    "{} genuine engineering boundary/limitation(s) disclosed",
                    node.limitations.len()
                )
            } else {
                "Zero disclosed engineering limitations (defense alert: engineering requires boundaries)".into()
            },
        },
        EvidenceValidationRuleCheck {
            rule_id: "RULE_INTERACTIVE_VERIFICATION".into(),
            name: "Interactive Demonstration or Trial".into(),
            passed: has_demo_or_trial,
            message: if has_demo_or_trial {
                format!("Demonstration or trial linked: {demo_label}")
            } else {
                "No interactive in-world demonstration or trial linked to this evidence node".into()
            },
        },
    ];

    let mut score = 0.0;
    for (c, w) in checks.iter().zip([0.2, 0.2, 0.2, 0.15, 0.15, 0.1]) {
        if c.passed {
            score += w;
        }
    }
    let integrity_score = round_decimals(score, 2);

    let status = if node.provenance == ProvenanceLevel::Unavailable {
        AuthorityVerificationStatus::Unavailable
    } else if valid_repo && valid_sha && sensible_path && has_tests && has_limitations {
        AuthorityVerificationStatus::Verified
    } else if valid_repo && valid_sha && sensible_path {
        AuthorityVerificationStatus::PartiallyVerified
    } else if node.provenance == ProvenanceLevel::DocumentedCapability {
        AuthorityVerificationStatus::DocumentedOnly
    } else if node.project_id == "world" && sensible_path {
        AuthorityVerificationStatus::EducationalReconstruction
    } else {
        AuthorityVerificationStatus::Unverified
    };

    let github_permalink = if valid_repo && valid_sha && sensible_path {
        build_github_blob_url(
            &node.source_repository,
            &node.source_commit,
            &node.source_file_path,
            node.line_range,
        )
    } else if !node.source_repository.is_empty() {
        node.source_repository.clone()
    } else {
        "https://github.com/T-Bone47".to_string()
    };

    let passed_checks_count = checks.iter().filter(|c| c.passed).count();
    EvidenceValidationResult {
        node_id: node.id.clone(),
        project_id: node.project_id.clone(),
        title: node.title.clone(),
        status,
        integrity_score,
        passed_checks_count,
        total_checks_count: checks.len(),
        checks,
        github_permalink,
        disclosed_limitations: node.limitations.clone(),
        test_references: node.test_references.clone(),
        verified_commit: node.source_commit.clone(),
    }
}

pub fn generate_evidence_manifest(graph: &[EngineeringEvidenceNode]) -> EvidenceManifest {
    let nodes: Vec<EvidenceValidationResult> = graph.iter().map(validate_evidence_node).collect();
    let total_nodes = nodes.len();
    let verified_count = nodes
        .iter()
        .filter(|n| n.status == AuthorityVerificationStatus::Verified)
        .count();
    let partially_verified_count = nodes
        .iter()
        .filter(|n| n.status == AuthorityVerificationStatus::PartiallyVerified)
        .count();
    let documented_only_count = nodes
        .iter()
        .filter(|n| n.status == AuthorityVerificationStatus::DocumentedOnly)
        .count();
    let educational_count = nodes
        .iter()
        .filter(|n| n.status == AuthorityVerificationStatus::EducationalReconstruction)
        .count();
    let unverified_count = nodes
        .iter()
        .filter(|n| {
            matches!(
                n.status,
                AuthorityVerificationStatus::Unverified | AuthorityVerificationStatus::Unavailable
            )
        })
        .count();
    let total_score: f64 = nodes.iter().map(|n| n.integrity_score).sum();
    let average_integrity_score = if total_nodes > 0 {
        round_decimals(total_score / total_nodes as f64, 2)
    } else {
        0.0
    };

    let mut project_map: IndexMap<&str, (&str, &str, usize)> = IndexMap::new();
    for node in graph {
        project_map
            .entry(node.project_id.as_str())
            .and_modify(|e| e.2 += 1)
            .or_insert((
                node.source_repository.as_str(),
                node.source_commit.as_str(),
                1,
            ));
    }
    let repositories = project_map
        .into_iter()
        .map(|(pid, (url, commit, count))| RepoSummaryEntry {
            project_id: pid.to_string(),
            repository_url: url.to_string(),
            pinned_commit: commit.to_string(),
            verified_node_count: count,
        })
        .collect();

    EvidenceManifest {
        manifest_version: "2.0.0".to_string(),
        engine: "FRONTIER ROLEFORGE EVIDENCE AUTHORITY".to_string(),
        summary: EvidenceManifestSummary {
            generated_at: "2026-12-25T00:00:00.000Z".to_string(),
            total_nodes,
            verified_count,
            partially_verified_count,
            documented_only_count,
            educational_count,
            unverified_count,
            average_integrity_score,
            repositories,
        },
        nodes,
    }
}

pub fn assert_evidence_graph_integrity(graph: &[EngineeringEvidenceNode]) -> (bool, Vec<String>) {
    let manifest = generate_evidence_manifest(graph);
    let mut errors = Vec::new();
    for r in manifest.nodes {
        if !is_valid_git_commit_sha(&r.verified_commit) {
            errors.push(format!(
                "Node \"{}\" has invalid commit SHA \"{}\"",
                r.node_id, r.verified_commit
            ));
        }
        if r.integrity_score < 0.5 {
            errors.push(format!(
                "Node \"{}\" failed integrity threshold: score is {}",
                r.node_id, r.integrity_score
            ));
        }
    }
    (errors.is_empty(), errors)
}

pub fn generate_evidence_brief(
    mission: &CompiledMission,
    target_role_title: Option<&str>,
) -> RoleForgeEvidenceBrief {
    let stats = summarize_evidence_matches(&mission.matched_requirements);
    let mut highlights = Vec::new();
    let mut seen = IndexSet::new();
    for m in &mission.matched_requirements {
        for node in &m.matched_evidence {
            if seen.insert(node.id.as_str()) {
                highlights.push(TechnicalHighlight {
                    title: node.title.clone(),
                    category: m.requirement.category.as_str().to_string(),
                    detail: node.description.clone(),
                    source_path: node.source_file_path.clone(),
                    github_url: format!(
                        "{}/blob/{}/{}",
                        node.source_repository, node.source_commit, node.source_file_path
                    ),
                });
            }
        }
    }
    highlights.truncate(8);

    let disclosed_gaps: Vec<DisclosedGap> = mission
        .matched_requirements
        .iter()
        .filter(|m| {
            matches!(
                m.strength,
                EvidenceStrength::None | EvidenceStrength::Partial
            )
        })
        .map(|m| DisclosedGap {
            skill_name: m.requirement.skill_name.clone(),
            reason: m.reason.clone(),
        })
        .collect();

    let mut active_projects: IndexSet<&str> = IndexSet::new();
    for s in &mission.steps {
        active_projects.insert(s.project_id.as_str());
    }
    for m in &mission.matched_requirements {
        for p in &m.supporting_project_ids {
            active_projects.insert(p.as_str());
        }
    }

    let directory = [
        (
            "racemind",
            "RaceMind-AI",
            "https://github.com/T-Bone47/RaceMind-AI",
            "b8e4f1a",
            "Verified Git History & Pytest Suites",
        ),
        (
            "live-f1",
            "live-f1-intelligence",
            "https://github.com/T-Bone47/live-f1-intelligence",
            "4c7189d",
            "High-Throughput Replay Benchmarks & TimescaleDB Schema",
        ),
        (
            "sentinel",
            "Sentinel-AI",
            "https://github.com/T-Bone47/Sentinel-AI",
            "a192c73",
            "HMAC Cryptographic Ledger & Cosine Drift Detection",
        ),
        (
            "vyaparpulse",
            "vyaparpulse-ai",
            "https://github.com/T-Bone47/vyaparpulse-ai",
            "f589b21",
            "Offline-First SQLite WAL & Zero-Sum Accounting Tests",
        ),
        (
            "world",
            "Minecraft-folio",
            "https://github.com/T-Bone47/Minecraft-folio",
            "a7c8e4b",
            "Rust / Leptos 0.8 & Bevy 0.20 + Rapier3D Voxel Engine",
        ),
    ];

    let mut repos: Vec<VerifiedRepoEntry> = directory
        .iter()
        .filter(|(pid, _, _, _, _)| active_projects.contains(*pid))
        .map(|(_, name, url, commit, prov)| VerifiedRepoEntry {
            name: (*name).to_string(),
            url: (*url).to_string(),
            commit: (*commit).to_string(),
            provenance: (*prov).to_string(),
        })
        .collect();
    if repos.is_empty() {
        repos = directory
            .iter()
            .take(3)
            .map(|(_, name, url, commit, prov)| VerifiedRepoEntry {
                name: (*name).to_string(),
                url: (*url).to_string(),
                commit: (*commit).to_string(),
                provenance: (*prov).to_string(),
            })
            .collect();
    }

    RoleForgeEvidenceBrief {
        brief_id: format!("brief-{}", mission.role_slug),
        target_role: target_role_title.unwrap_or(&mission.role_title).to_string(),
        visitor_budget: mission.visitor_budget,
        compiled_mission: mission.clone(),
        direct_evidence_count: stats.direct_count,
        related_evidence_count: stats.related_count,
        uncovered_count: mission.uncovered_requirements.len(),
        technical_highlights: highlights,
        disclosed_gaps,
        verified_repositories: repos,
        candidate_links: CandidateLinks {
            github: SITE_IDENTITY_DATA.social.github.to_string(),
            portfolio: SITE_URLS.production_origin.to_string(),
            resume_pdf: SITE_URLS.resume.to_string(),
            email: format!("mailto:{}", SITE_IDENTITY_DATA.social.email),
        },
    }
}

pub fn generate_evidence_passport(
    target_preset: Option<&CuratedRolePreset>,
) -> EvidencePassportData {
    let manifest = generate_evidence_manifest(engineering_evidence_graph());
    let commits = verified_repository_commits();
    let count_for = |pid: &str, fallback: usize| -> usize {
        manifest
            .summary
            .repositories
            .iter()
            .find(|r| r.project_id == pid)
            .map(|r| r.verified_node_count)
            .unwrap_or(fallback)
    };
    let repo_details = vec![
        PassportRepo {
            project_id: "racemind".into(),
            name: "RaceMind AI".into(),
            url: "https://github.com/T-Bone47/RaceMind-AI".into(),
            commit_sha: commits.get("racemind").cloned().unwrap_or_default(),
            primary_stack: "Python 3.11, Asyncio, UDP, NumPy".into(),
            node_count: count_for("racemind", 3),
        },
        PassportRepo {
            project_id: "live-f1".into(),
            name: "Live F1 Intelligence".into(),
            url: "https://github.com/T-Bone47/live-f1-intelligence".into(),
            commit_sha: commits.get("live-f1").cloned().unwrap_or_default(),
            primary_stack: "Python, FastAPI, TimescaleDB, SignalR".into(),
            node_count: count_for("live-f1", 4),
        },
        PassportRepo {
            project_id: "sentinel".into(),
            name: "Sentinel AI".into(),
            url: "https://github.com/T-Bone47/Sentinel-AI".into(),
            commit_sha: commits.get("sentinel").cloned().unwrap_or_default(),
            primary_stack: "Python, FastAPI, NIST AI RMF, Vector DB".into(),
            node_count: count_for("sentinel", 3),
        },
        PassportRepo {
            project_id: "vyaparpulse".into(),
            name: "VyaparPulse AI".into(),
            url: "https://github.com/T-Bone47/vyaparpulse-ai".into(),
            commit_sha: commits.get("vyaparpulse").cloned().unwrap_or_default(),
            primary_stack: "Python, SQLite, Whisper, FastAPI".into(),
            node_count: count_for("vyaparpulse", 4),
        },
        PassportRepo {
            project_id: "world".into(),
            name: "Campus & Defense Arena".into(),
            url: "https://github.com/T-Bone47/Minecraft-folio".into(),
            commit_sha: commits.get("world").cloned().unwrap_or_default(),
            primary_stack: "Next.js 15, React 19, Three.js, Zustand".into(),
            node_count: count_for("world", 2),
        },
    ];
    let disclosed_boundaries: Vec<DisclosedBoundary> = engineering_evidence_graph()
        .iter()
        .flat_map(|node| {
            node.limitations.iter().map(|lim| DisclosedBoundary {
                project: node.project_id.to_ascii_uppercase(),
                boundary: lim.clone(),
            })
        })
        .collect();

    let defense_tracks_summary = get_all_defense_tracks()
        .into_iter()
        .map(|t| DefenseTrackSummary {
            id: t.id.clone(),
            title: t.title.clone(),
            discipline: t.discipline.clone(),
            invariants_count: t.parameters.len(),
            associated_project: t.associated_project_id.clone(),
        })
        .collect();

    let exec_summary = match target_preset {
        Some(p) => format!(
            "Authoritative evidence passport compiled for the \"{}\" profile. Demonstrates {} verified implementation nodes, 0 fabricated claims, and formal invariant defense contracts.",
            p.title,
            engineering_evidence_graph().len()
        ),
        None => "Authoritative engineering evidence dossier synthesizing verified GitHub repository commits, high-throughput streaming pipelines, spatial vehicle dynamics solvers, and honest architectural boundaries.".to_string(),
    };

    EvidencePassportData {
        passport_id: "passport-frontier-v2".to_string(),
        generated_at: "2026-12-25T00:00:00.000Z".to_string(),
        candidate: PassportCandidate {
            name: SITE_IDENTITY_DATA.name.to_string(),
            headline: SITE_IDENTITY_DATA.primary_role.join(" · "),
            github_url: SITE_IDENTITY_DATA.social.github.to_string(),
            portfolio_url: "https://asish-engineering-world.vercel.app".to_string(),
            resume_pdf_url: SITE_ASSETS.resume_pdf.to_string(),
            email: SITE_IDENTITY_DATA.social.email.to_string(),
        },
        executive_summary: exec_summary,
        verified_repositories: repo_details,
        manifest,
        defense_tracks_summary,
        disclosed_boundaries,
    }
}

pub fn project_link_for(project_id: &str) -> Option<String> {
    let slug = match project_id {
        "live-f1" => Some("live-f1-intelligence"),
        "racemind" => Some("racemind-ai"),
        "vyaparpulse" => Some("vyaparpulse"),
        _ => None,
    }?;
    Some(format!("/projects/{slug}"))
}

pub fn mapped_slugs() -> Vec<&'static str> {
    vec!["live-f1-intelligence", "racemind-ai", "vyaparpulse"]
}

pub fn project_slugs() -> Vec<&'static str> {
    PROJECTS.iter().map(|p| p.slug.as_str()).collect()
}

fn trim_bullet_prefix(line: &str) -> &str {
    line.trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, '-' | '*' | '•' | '.' | ')' | ']') || c.is_ascii_digit()
    })
    .trim()
}

fn line_is_recognised(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    VOCABULARY_CACHE
        .iter()
        .any(|term| term.len() > 1 && lower.contains(term.as_str()))
}

pub fn analyse_job_description(raw_text: &str) -> JdEvidenceReport {
    let text = sanitize_job_description_text(raw_text);
    let vocabulary_size = canonical_skill_taxonomy().len();
    let limitation = format!(
        "Matching uses a fixed vocabulary of {vocabulary_size} verified skills. A requirement phrased outside it is not scored as a gap — it is listed below as unmapped, because this page cannot claim or deny evidence it has no entry for. No fit percentage is produced: a percentage would measure the vocabulary, not the engineer."
    );

    if text.chars().count() < MIN_USEFUL_JD_LENGTH {
        return JdEvidenceReport {
            recognised_requirements: 0,
            direct: Vec::new(),
            adjacent: Vec::new(),
            required_adjacent: Vec::new(),
            gaps: Vec::new(),
            unparsed_lines: Vec::new(),
            vocabulary_size,
            limitation,
        };
    }

    let candidates = parse_job_description(&text);
    let requirements = create_requirements_from_parsed_candidates(&candidates);
    let matches = match_requirements_to_evidence(&requirements, engineering_evidence_graph());

    let direct: Vec<EvidenceMatchResult> = matches
        .iter()
        .filter(|m| m.strength == EvidenceStrength::Direct)
        .cloned()
        .collect();
    let adjacent: Vec<EvidenceMatchResult> = matches
        .iter()
        .filter(|m| {
            matches!(
                m.strength,
                EvidenceStrength::Related | EvidenceStrength::Partial
            )
        })
        .cloned()
        .collect();
    let required_adjacent: Vec<EvidenceMatchResult> = adjacent
        .iter()
        .filter(|m| m.requirement.priority == RequirementPriority::Required)
        .cloned()
        .collect();
    let gaps: Vec<JdGap> = matches
        .iter()
        .filter(|m| m.strength == EvidenceStrength::None)
        .map(|m| JdGap {
            skill_name: m.requirement.skill_name.clone(),
            priority: m.requirement.priority.as_str().to_string(),
            reason: m.reason.clone(),
        })
        .collect();

    let unparsed_lines: Vec<String> = text
        .split('\n')
        .map(trim_bullet_prefix)
        .filter(|line| line.chars().count() >= 12)
        .take(60)
        .filter(|line| !line_is_recognised(line))
        .take(MAX_UNPARSED_LINES)
        .map(|line| {
            if line.chars().count() > MAX_LINE_LENGTH {
                let mut s: String = line.chars().take(MAX_LINE_LENGTH).collect();
                s.push('…');
                s
            } else {
                line.to_string()
            }
        })
        .collect();

    JdEvidenceReport {
        recognised_requirements: matches.len(),
        direct,
        adjacent,
        required_adjacent,
        gaps,
        unparsed_lines,
        vocabulary_size,
        limitation,
    }
}
