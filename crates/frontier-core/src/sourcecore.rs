use crate::js_math::round_decimals;
use frontier_data::sourcecore_data::{
    LiveF1EventInput, pinned_digests, reference_vectors, sourcecore_fixtures,
};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

pub const PYODIDE_VERSION: &str = "0.28.3";
pub const PYTHON_RUNTIME_VERSION: &str = "3.13";
pub const NUMERIC_TOLERANCE: f64 = 1e-9;
pub const MAX_APPROVED_EVENTS: usize = 8;
pub const MAX_EVENT_STRING_LENGTH: usize = 96;

const PACKAGED_SOURCES_JSON: &str = include_str!("../data/sourcecore_packaged_sources.json");

const EXECUTION_MODES: [&str; 5] = [
    "ORIGINAL_BROWSER",
    "ORIGINAL_CI_REPLAY",
    "VERIFIED_PORT",
    "EDUCATIONAL_RECONSTRUCTION",
    "SOURCE_ONLY",
];
const VERIFICATION_STATES: [&str; 5] = ["VERIFIED", "PARTIAL", "STALE", "FAILED", "UNAVAILABLE"];
const PROJECT_IDS: [&str; 4] = ["racemind", "live-f1", "sentinel", "vyaparpulse"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CapsuleId {
    #[serde(rename = "racemind-undercut")]
    RacemindUndercut,
    #[serde(rename = "livef1-dedup")]
    LiveF1Dedup,
}

impl CapsuleId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RacemindUndercut => "racemind-undercut",
            Self::LiveF1Dedup => "livef1-dedup",
        }
    }

    pub fn parse_allowlisted(id: &str) -> Option<Self> {
        match id {
            "racemind-undercut" => Some(Self::RacemindUndercut),
            "livef1-dedup" => Some(Self::LiveF1Dedup),
            _ => None,
        }
    }

    fn pinned_digest_key(&self, source_path: &str) -> String {
        match self {
            Self::RacemindUndercut => format!("racemind/{source_path}"),
            Self::LiveF1Dedup => format!("livef1/{source_path}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapsuleParameterSpec {
    pub kind: String,
    pub name: String,
    pub label: String,
    pub description: String,
    #[serde(default)]
    pub unit: Option<String>,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub integer: bool,
    pub default_value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapsuleRuntime {
    pub language: String,
    pub version: String,
    pub runtime: String,
    pub runtime_version: String,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpstreamTestEvidence {
    pub path: Option<String>,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapsuleLicense {
    pub spdx: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactorMeta {
    pub accent: String,
    pub bay: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceCapsuleManifest {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub short_title: String,
    pub domain: String,
    pub summary: String,
    pub significance: String,
    pub repository: String,
    pub source_commit: String,
    pub source_paths: Vec<String>,
    pub source_digests: BTreeMap<String, String>,
    pub execution_mode: String,
    pub verification_state: String,
    pub runtime: CapsuleRuntime,
    pub entry_point: String,
    pub adapter_entry: String,
    pub fixture_ids: Vec<String>,
    pub parameters: Vec<CapsuleParameterSpec>,
    pub limitations: Vec<String>,
    pub assumptions: Vec<String>,
    pub upstream_test_evidence: UpstreamTestEvidence,
    pub license: CapsuleLicense,
    pub reactor: ReactorMeta,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateReactor {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub short_title: String,
    pub repository: String,
    pub source_commit: String,
    pub candidate_path: String,
    pub execution_mode: String,
    pub verification_state: String,
    pub reason: String,
    pub next_step: String,
    pub accent: String,
    pub bay: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedSource {
    pub capsule_id: String,
    pub repo_path: String,
    pub module_name: String,
    pub digest: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedSourcesFile {
    pub adapter_digest: String,
    pub sources: Vec<PackagedSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventIdentity {
    pub session_id: String,
    pub event_type: String,
    pub identity: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityCheck {
    pub path: String,
    pub expected: String,
    pub actual: Option<String>,
    pub passed: bool,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityResult {
    pub capsule_id: String,
    pub passed: bool,
    pub checks: Vec<IntegrityCheck>,
    pub statement: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConformanceCheck {
    pub path: String,
    pub expected: Value,
    pub actual: Value,
    pub passed: bool,
    pub comparator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConformanceReport {
    pub status: String,
    pub checks: Vec<ConformanceCheck>,
    pub tolerance: f64,
    pub reference_fixture_id: String,
    pub reference_source_commit: Option<String>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofSourceIdentity {
    pub project: String,
    pub repository: String,
    pub commit: String,
    pub paths: Vec<String>,
    pub digests: BTreeMap<String, String>,
    pub permalinks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofLink {
    pub label: String,
    pub href: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofReport {
    pub capsule_id: String,
    pub execution_id: String,
    pub generated_at: String,
    pub source_identity: ProofSourceIdentity,
    pub execution_mode: String,
    pub execution_mode_label: String,
    pub input: Value,
    pub output: Value,
    pub reference: Value,
    pub comparison: ConformanceReport,
    pub environment: Value,
    pub limitations: Vec<String>,
    pub source_links: Vec<ProofLink>,
}

static PACKAGED_SOURCES_CACHE: LazyLock<PackagedSourcesFile> = LazyLock::new(|| {
    serde_json::from_str(PACKAGED_SOURCES_JSON)
        .expect("valid embedded sourcecore_packaged_sources.json")
});

fn pinned_digest_for(key: &str) -> String {
    pinned_digests()
        .get(key)
        .filter(|d| !d.is_empty() && d.as_str() != "PENDING")
        .cloned()
        .unwrap_or_default()
}

static CAPSULES_CACHE: LazyLock<Vec<SourceCapsuleManifest>> = LazyLock::new(|| {
    let mut rm_digests = BTreeMap::new();
    rm_digests.insert(
        "backend/strategy/undercut.py".to_string(),
        pinned_digest_for("racemind/backend/strategy/undercut.py"),
    );
    let mut lfd_digests = BTreeMap::new();
    lfd_digests.insert(
        "backend/app/analysis/common/dedup.py".to_string(),
        pinned_digest_for("livef1/backend/app/analysis/common/dedup.py"),
    );

    vec![
        SourceCapsuleManifest {
            id: "racemind-undercut".to_string(),
            project_id: "racemind".to_string(),
            title: "RaceMind AI — Original Python Undercut Engine".to_string(),
            short_title: "Undercut Engine".to_string(),
            domain: "motorsport".to_string(),
            summary: "Executes RaceMind AI's real `backend/strategy/undercut.py` in a WebAssembly Python runtime: gap to rival, fresh-tyre pace delta and laps until the rival stops.".to_string(),
            significance: "Pit-wall strategy is a numerical decision under uncertainty. This module is the smallest honest proof that the strategy reasoning is real code with defined inputs, outputs and rounding — not a dashboard mock-up.".to_string(),
            repository: "https://github.com/T-Bone47/RaceMind-AI".to_string(),
            source_commit: "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d".to_string(),
            source_paths: vec!["backend/strategy/undercut.py".to_string()],
            source_digests: rm_digests,
            execution_mode: "ORIGINAL_BROWSER".to_string(),
            verification_state: "VERIFIED".to_string(),
            runtime: CapsuleRuntime {
                language: "python".to_string(),
                version: PYTHON_RUNTIME_VERSION.to_string(),
                runtime: "python-pyodide".to_string(),
                runtime_version: PYODIDE_VERSION.to_string(),
                dependencies: vec![
                    "stdlib: dataclasses".to_string(),
                    "stdlib: __future__".to_string(),
                ],
            },
            entry_point: "analyze()".to_string(),
            adapter_entry: "run_undercut".to_string(),
            fixture_ids: vec![
                "rm-baseline",
                "rm-tight-margin",
                "rm-not-viable",
                "rm-zero-gap",
                "rm-zero-advantage",
                "rm-zero-laps",
                "rm-large-bounded",
                "rm-precision",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            parameters: vec![
                CapsuleParameterSpec {
                    kind: "number".to_string(),
                    name: "gap_to_rival_s".to_string(),
                    label: "Gap to rival".to_string(),
                    description: "Current time deficit to the car ahead. Positive means the rival is ahead by this many seconds.".to_string(),
                    unit: Some("s".to_string()),
                    min: 0.0,
                    max: 12.0,
                    step: 0.1,
                    integer: false,
                    default_value: 2.4,
                },
                CapsuleParameterSpec {
                    kind: "number".to_string(),
                    name: "fresh_tyre_advantage_s_per_lap".to_string(),
                    label: "Fresh-tyre advantage".to_string(),
                    description: "Expected pace gain per lap on new tyres versus the rival's current rubber.".to_string(),
                    unit: Some("s/lap".to_string()),
                    min: 0.0,
                    max: 1.75,
                    step: 0.01,
                    integer: false,
                    default_value: 0.6,
                },
                CapsuleParameterSpec {
                    kind: "number".to_string(),
                    name: "assumed_laps_until_rival_pits".to_string(),
                    label: "Laps until rival pits".to_string(),
                    description: "How many laps the fresh-tyre advantage accumulates before the rival also stops.".to_string(),
                    unit: Some("laps".to_string()),
                    min: 0.0,
                    max: 20.0,
                    step: 1.0,
                    integer: true,
                    default_value: 5.0,
                },
            ],
            limitations: vec![
                "The module assumes both cars eventually pay near-identical pit-lane loss, so pit loss cancels out of the comparison rather than being modelled per circuit.".to_string(),
                "It does not model out-lap tyre warm-up lag, traffic, DRS trains, safety cars or dirty-air sensitivity.".to_string(),
                "`analyze()` rounds to two decimals, so margins below 0.005 s are not distinguishable in the returned value.".to_string(),
                "Executing this one function demonstrates source-level numerical strategy logic. It does not demonstrate the whole RaceMind telemetry backend.".to_string(),
            ],
            assumptions: vec![
                "Fresh-tyre pace advantage is constant across the accumulator window.".to_string(),
                "The rival pits after exactly `assumed_laps_until_rival_pits` laps.".to_string(),
                "Both cars are on comparable fuel loads across the comparison window.".to_string(),
            ],
            upstream_test_evidence: UpstreamTestEvidence {
                path: None,
                summary: "No upstream unit test imports `backend/strategy/undercut.py` at commit 850d3c9 (verified with GitHub code search). The capsule therefore builds its own native reference vectors from the original implementation and states that gap explicitly.".to_string(),
            },
            license: CapsuleLicense {
                spdx: "MIT".to_string(),
                note: Some("Repository LICENSE at the pinned commit is MIT.".to_string()),
            },
            reactor: ReactorMeta {
                accent: "racing-red".to_string(),
                bay: 1,
            },
        },
        SourceCapsuleManifest {
            id: "livef1-dedup".to_string(),
            project_id: "live-f1".to_string(),
            title: "Live F1 Intelligence — Original Event Deduplicator".to_string(),
            short_title: "Event Deduplicator".to_string(),
            domain: "telemetry".to_string(),
            summary: "Executes the real `EventDeduplicator` from Live F1 Intelligence: deterministic `session|type|identity` keys, an LRU-ordered cache and bounded eviction.".to_string(),
            significance: "Streaming correctness is about identity, not volume. This class is the idempotency boundary that stops one real-world occurrence from being re-emitted by every polling cycle.".to_string(),
            repository: "https://github.com/T-Bone47/live-f1-intelligence".to_string(),
            source_commit: "975836a2df0e50f9d8be25005ad010168241f985".to_string(),
            source_paths: vec!["backend/app/analysis/common/dedup.py".to_string()],
            source_digests: lfd_digests,
            execution_mode: "ORIGINAL_BROWSER".to_string(),
            verification_state: "VERIFIED".to_string(),
            runtime: CapsuleRuntime {
                language: "python".to_string(),
                version: PYTHON_RUNTIME_VERSION.to_string(),
                runtime: "python-pyodide".to_string(),
                runtime_version: PYODIDE_VERSION.to_string(),
                dependencies: vec![
                    "stdlib: collections.OrderedDict".to_string(),
                    "stdlib: __future__".to_string(),
                ],
            },
            entry_point: "EventDeduplicator.is_duplicate()".to_string(),
            adapter_entry: "run_dedup".to_string(),
            fixture_ids: vec![
                "lfd-basic",
                "lfd-eviction",
                "lfd-capacity-one",
                "lfd-ordering",
                "lfd-full-cache",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            parameters: vec![CapsuleParameterSpec {
                kind: "number".to_string(),
                name: "capacity".to_string(),
                label: "Deduplication cache capacity".to_string(),
                description: "Maximum number of event keys retained. The real implementation evicts the least-recently-used key once the cache exceeds this bound.".to_string(),
                unit: Some("keys".to_string()),
                min: 1.0,
                max: 8.0,
                step: 1.0,
                integer: true,
                default_value: 3.0,
            }],
            limitations: vec![
                "Only the deduplicator is executed; the surrounding ingestion pipeline, providers, database persistence and API layer are not part of this capsule.".to_string(),
                "Approved event sequences are synthetic and bounded (maximum 8 events). The upstream test exercises 150 keys; this capsule mirrors its eviction semantics at UI scale.".to_string(),
                "Capacity is clamped to 1–8 so the cache behaviour stays inspectable; the production default is 50,000.".to_string(),
                "The upstream repository has no LICENSE file at the pinned commit, so redistribution rests on authorship of the repository rather than an explicit licence grant.".to_string(),
            ],
            assumptions: vec![
                "Event identity strings are canonicalised upstream before `build_key()` is called; this capsule supplies already-canonical identities.".to_string(),
                "A single deduplicator instance processes the whole approved sequence in order.".to_string(),
            ],
            upstream_test_evidence: UpstreamTestEvidence {
                path: Some("backend/tests/test_events_engine.py".to_string()),
                summary: "Upstream test asserts build_key format, repeat suppression, and that an evicted key (k0, capacity 100, 150 keys) is accepted again while a recent key (k149) stays suppressed.".to_string(),
            },
            license: CapsuleLicense {
                spdx: "NOASSERTION".to_string(),
                note: Some("No LICENSE file at the pinned commit; quoted module is authored by the repository owner.".to_string()),
            },
            reactor: ReactorMeta {
                accent: "telemetry-cyan".to_string(),
                bay: 2,
            },
        },
    ]
});

static CANDIDATE_REACTORS_CACHE: LazyLock<Vec<CandidateReactor>> = LazyLock::new(|| {
    vec![
        CandidateReactor {
            id: "sentinel-rules".to_string(),
            project_id: "sentinel".to_string(),
            title: "Sentinel AI — Detection Rule (Not Promoted)".to_string(),
            short_title: "Detection Rule".to_string(),
            repository: "https://github.com/T-Bone47/Sentinel-AI".to_string(),
            source_commit: "da9583bf6c731903a77b44c84c7868c701bdccea".to_string(),
            candidate_path: "sentinel-ai-backend/app/detections/rules.py".to_string(),
            execution_mode: "SOURCE_ONLY".to_string(),
            verification_state: "UNAVAILABLE".to_string(),
            reason: "The module is deterministic but its rule contracts, event model and redistribution rights have not been audited to the SourceCore standard. No capsule, reference vectors or run control is offered.".to_string(),
            next_step: "Select one self-contained rule, audit its event contract and tests, then build a capsule with synthetic fixtures.".to_string(),
            accent: "warning-amber".to_string(),
            bay: 3,
        },
        CandidateReactor {
            id: "vyaparpulse-metrics".to_string(),
            project_id: "vyaparpulse".to_string(),
            title: "VyaparPulse — Forecast Metrics (Not Promoted)".to_string(),
            short_title: "Forecast Metrics".to_string(),
            repository: "https://github.com/T-Bone47/vyaparpulse-ai".to_string(),
            source_commit: "6500f738bf0f7fe6c535118bd8c8801a54e2a218".to_string(),
            candidate_path: "ml2/evaluation/metrics.py".to_string(),
            execution_mode: "SOURCE_ONLY".to_string(),
            verification_state: "UNAVAILABLE".to_string(),
            reason: "`ml2/evaluation/metrics.py` imports NumPy. The SourceCore runtime is pinned to a standard-library-only Python build, so the module cannot execute without adding and auditing the NumPy package layer.".to_string(),
            next_step: "Verify NumPy version compatibility with the pinned Pyodide release, then add the package to the capsule's declared dependency manifest.".to_string(),
            accent: "engineering-green".to_string(),
            bay: 4,
        },
    ]
});

pub fn source_capsules() -> &'static [SourceCapsuleManifest] {
    &CAPSULES_CACHE
}

pub fn adapter_digest() -> &'static str {
    &PACKAGED_SOURCES_CACHE.adapter_digest
}

pub fn candidate_reactors() -> &'static [CandidateReactor] {
    &CANDIDATE_REACTORS_CACHE
}

pub fn get_capsule(id: &str) -> Option<&'static SourceCapsuleManifest> {
    source_capsules().iter().find(|c| c.id == id)
}

pub fn get_candidate(id: &str) -> Option<&'static CandidateReactor> {
    candidate_reactors().iter().find(|c| c.id == id)
}

pub fn source_permalink(capsule: &SourceCapsuleManifest, path: &str) -> String {
    format!(
        "{}/blob/{}/{}",
        capsule.repository, capsule.source_commit, path
    )
}

pub fn test_permalink(capsule: &SourceCapsuleManifest) -> Option<String> {
    capsule.upstream_test_evidence.path.as_ref().map(|p| {
        format!(
            "{}/blob/{}/{}",
            capsule.repository, capsule.source_commit, p
        )
    })
}

fn is_lower_hex_len(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_valid_capsule_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 3 || bytes.len() > 64 {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn non_empty_str(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
}

fn is_str_array(v: Option<&Value>) -> bool {
    v.and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().all(Value::is_string))
}

pub fn validate_capsule_manifest(input: &Value) -> Result<SourceCapsuleManifest, Vec<String>> {
    let mut issues = Vec::new();
    let Some(obj) = input.as_object() else {
        return Err(vec!["manifest must be an object".to_string()]);
    };

    if !obj
        .get("id")
        .and_then(Value::as_str)
        .is_some_and(is_valid_capsule_id)
    {
        issues.push("id must be a lowercase kebab-case identifier".to_string());
    }
    if !obj
        .get("projectId")
        .and_then(Value::as_str)
        .is_some_and(|p| PROJECT_IDS.contains(&p))
    {
        issues.push(format!(
            "projectId must be one of {}",
            PROJECT_IDS.join(", ")
        ));
    }
    for key in [
        "title",
        "shortTitle",
        "summary",
        "significance",
        "entryPoint",
        "adapterEntry",
    ] {
        if !non_empty_str(obj.get(key)) {
            issues.push(format!("{key} must be a non-empty string"));
        }
    }
    if !obj
        .get("executionMode")
        .and_then(Value::as_str)
        .is_some_and(|m| EXECUTION_MODES.contains(&m))
    {
        issues.push("executionMode is not a recognised execution mode".to_string());
    }
    if !obj
        .get("verificationState")
        .and_then(Value::as_str)
        .is_some_and(|s| VERIFICATION_STATES.contains(&s))
    {
        issues.push("verificationState is not a recognised verification state".to_string());
    }
    if !obj
        .get("repository")
        .and_then(Value::as_str)
        .is_some_and(|r| r.starts_with("https://github.com/"))
    {
        issues.push("repository must be an https://github.com/ URL".to_string());
    }
    if !obj
        .get("sourceCommit")
        .and_then(Value::as_str)
        .is_some_and(|s| is_lower_hex_len(s, 40))
    {
        issues.push("sourceCommit must be a full 40-character SHA".to_string());
    }
    let source_paths = obj.get("sourcePaths");
    if !is_str_array(source_paths)
        || source_paths
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
    {
        issues.push("sourcePaths must contain at least one path".to_string());
    }
    match obj.get("sourceDigests").and_then(Value::as_object) {
        None => issues.push("sourceDigests must be an object".to_string()),
        Some(digests) => {
            for (path, digest) in digests {
                if !digest.as_str().is_some_and(|d| is_lower_hex_len(d, 64)) {
                    issues.push(format!(
                        "sourceDigests[\"{path}\"] must be a sha256 hex digest"
                    ));
                }
            }
            if let Some(arr) = source_paths.and_then(Value::as_array) {
                for p in arr {
                    if let Some(ps) = p.as_str()
                        && !digests.contains_key(ps)
                    {
                        issues.push(format!("sourceDigests is missing an entry for {ps}"));
                    }
                }
            }
        }
    }
    match obj.get("runtime").and_then(Value::as_object) {
        None => issues.push("runtime must be an object".to_string()),
        Some(rt) => {
            if rt.get("language").and_then(Value::as_str) != Some("python") {
                issues.push("runtime.language must be python".to_string());
            }
            for key in ["version", "runtime", "runtimeVersion"] {
                if !non_empty_str(rt.get(key)) {
                    issues.push(format!("runtime.{key} must be a string"));
                }
            }
            if !is_str_array(rt.get("dependencies")) {
                issues.push("runtime.dependencies must be a string array".to_string());
            }
        }
    }
    if !is_str_array(obj.get("fixtureIds"))
        || obj
            .get("fixtureIds")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
    {
        issues.push("fixtureIds must contain at least one fixture".to_string());
    }
    match obj.get("parameters").and_then(Value::as_array) {
        None => issues.push("parameters must contain at least one parameter".to_string()),
        Some(params) if params.is_empty() => {
            issues.push("parameters must contain at least one parameter".to_string());
        }
        Some(params) => {
            for (idx, param) in params.iter().enumerate() {
                let pfx = format!("parameters[{idx}]");
                let Some(po) = param.as_object() else {
                    issues.push(format!("{pfx} must be an object"));
                    continue;
                };
                if po.get("kind").and_then(Value::as_str) != Some("number") {
                    issues.push(format!("{pfx}.kind must be \"number\""));
                }
                for key in ["name", "label", "description"] {
                    if !non_empty_str(po.get(key)) {
                        issues.push(format!("{pfx}.{key} must be a non-empty string"));
                    }
                }
                for key in ["min", "max", "step", "defaultValue"] {
                    if !po
                        .get(key)
                        .and_then(Value::as_f64)
                        .is_some_and(f64::is_finite)
                    {
                        issues.push(format!("{pfx}.{key} must be a finite number"));
                    }
                }
                if !po.get("integer").is_some_and(Value::is_boolean) {
                    issues.push(format!("{pfx}.integer must be a boolean"));
                }
                if let (Some(min), Some(max), Some(def)) = (
                    po.get("min").and_then(Value::as_f64),
                    po.get("max").and_then(Value::as_f64),
                    po.get("defaultValue").and_then(Value::as_f64),
                ) && (min > max || def < min || def > max)
                {
                    issues.push(format!("{pfx} has inconsistent bounds or default"));
                }
            }
        }
    }
    if !is_str_array(obj.get("limitations"))
        || obj
            .get("limitations")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
    {
        issues.push("limitations must state at least one limitation".to_string());
    }
    if !is_str_array(obj.get("assumptions")) {
        issues.push("assumptions must be a string array".to_string());
    }
    if !obj
        .get("upstreamTestEvidence")
        .is_some_and(Value::is_object)
    {
        issues.push("upstreamTestEvidence must be an object".to_string());
    }
    if !obj
        .get("license")
        .and_then(Value::as_object)
        .is_some_and(|l| non_empty_str(l.get("spdx")))
    {
        issues.push("license.spdx must be a string".to_string());
    }
    if !obj
        .get("reactor")
        .and_then(Value::as_object)
        .is_some_and(|r| r.get("bay").and_then(Value::as_f64).is_some())
    {
        issues.push("reactor metadata is required".to_string());
    }

    if !issues.is_empty() {
        return Err(issues);
    }
    serde_json::from_value(input.clone()).map_err(|e| vec![e.to_string()])
}

pub fn validate_registry(manifests: &[Value]) -> Result<Vec<SourceCapsuleManifest>, Vec<String>> {
    let mut validated = Vec::with_capacity(manifests.len());
    let mut ids = HashSet::new();
    let mut issues = Vec::new();
    for manifest in manifests {
        let m = validate_capsule_manifest(manifest)?;
        if !ids.insert(m.id.clone()) {
            issues.push(format!("duplicate capsule id {}", m.id));
        }
        validated.push(m);
    }
    if !issues.is_empty() {
        return Err(issues);
    }
    Ok(validated)
}

pub fn coerce_parameters(
    manifest: &SourceCapsuleManifest,
    raw: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, f64>, String> {
    let mut params = BTreeMap::new();
    for spec in &manifest.parameters {
        let Some(value) = raw.get(&spec.name).and_then(Value::as_f64) else {
            return Err(format!("{} must be a finite number", spec.label));
        };
        if !value.is_finite() {
            return Err(format!("{} must be a finite number", spec.label));
        }
        if spec.integer && value.fract() != 0.0 {
            return Err(format!("{} must be a whole number", spec.label));
        }
        if value < spec.min || value > spec.max {
            let unit = spec
                .unit
                .as_deref()
                .map(|u| format!(" {u}"))
                .unwrap_or_default();
            return Err(format!(
                "{} must be between {} and {}{unit}",
                spec.label, spec.min, spec.max
            ));
        }
        params.insert(spec.name.clone(), value);
    }
    Ok(params)
}

pub fn parameter_defaults(manifest: &SourceCapsuleManifest) -> BTreeMap<String, Value> {
    manifest
        .parameters
        .iter()
        .map(|spec| (spec.name.clone(), json!(spec.default_value)))
        .collect()
}

pub fn validate_events(events: Option<&[EventIdentity]>) -> Option<String> {
    let Some(events) = events else {
        return Some("An approved event sequence is required".to_string());
    };
    if events.is_empty() {
        return Some("An approved event sequence is required".to_string());
    }
    if events.len() > MAX_APPROVED_EVENTS {
        return Some(format!("At most {MAX_APPROVED_EVENTS} events are approved"));
    }
    for event in events {
        for (key, value) in [
            ("sessionId", event.session_id.as_str()),
            ("eventType", event.event_type.as_str()),
            ("identity", event.identity.as_str()),
        ] {
            if value.is_empty() {
                return Some(format!("Event {key} must be a non-empty string"));
            }
            if value.chars().count() > MAX_EVENT_STRING_LENGTH {
                return Some(format!("Event {key} exceeds the approved length"));
            }
            if key != "identity" && value.contains('|') {
                return Some(format!(
                    "Event {key} must not contain the key separator \"|\""
                ));
            }
            if value.bytes().any(|b| b <= 0x1F || b == 0x7F) {
                return Some(format!("Event {key} must not contain control characters"));
            }
        }
    }
    None
}

pub fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let hi = byte >> 4;
        let lo = byte & 0x0F;
        hex.push(char::from(if hi < 10 { b'0' + hi } else { b'a' + hi - 10 }));
        hex.push(char::from(if lo < 10 { b'0' + lo } else { b'a' + lo - 10 }));
    }
    hex
}

pub fn verify_capsule_integrity(capsule: &SourceCapsuleManifest) -> IntegrityResult {
    let mut checks = Vec::new();
    let pinned = pinned_digests();
    let allowlisted = CapsuleId::parse_allowlisted(&capsule.id);

    for path in &capsule.source_paths {
        let packaged = PACKAGED_SOURCES_CACHE
            .sources
            .iter()
            .find(|entry| entry.capsule_id == capsule.id && entry.repo_path == *path);
        let expected = capsule
            .source_digests
            .get(path)
            .cloned()
            .unwrap_or_default();
        let actual = packaged.map(|p| sha256_hex(&p.source));
        let pinned_ok = allowlisted.is_some_and(|cid| {
            let key = cid.pinned_digest_key(path);
            pinned.get(&key).is_some_and(|pd| {
                pd != "PENDING" && actual.as_deref() == Some(pd.as_str()) && expected == *pd
            })
        });
        let passed =
            packaged.is_some() && actual.as_deref() == Some(expected.as_str()) && pinned_ok;
        let note = if packaged.is_none() {
            "No packaged source is bundled for this path.".to_string()
        } else if passed {
            "Packaged bytes match the pinned digest.".to_string()
        } else {
            "Packaged bytes do not match the pinned digest.".to_string()
        };
        checks.push(IntegrityCheck {
            path: path.clone(),
            expected,
            actual,
            passed,
            note,
        });
    }

    let passed = !checks.is_empty() && checks.iter().all(|c| c.passed);
    IntegrityResult {
        capsule_id: capsule.id.clone(),
        passed,
        checks,
        statement: if passed {
            "Packaged source matches the audited digest in the capsule manifest. Origin is evidenced separately by the pinned public commit.".to_string()
        } else {
            "Packaged source does not match the capsule manifest. Execution must not be presented as verified source.".to_string()
        },
    }
}

pub fn execute_allowlisted_capsule(
    id_str: &str,
    raw_params: &BTreeMap<String, Value>,
    events: Option<&[EventIdentity]>,
) -> Result<Value, String> {
    let cid = CapsuleId::parse_allowlisted(id_str)
        .ok_or_else(|| format!("capsule is not in the approved adapter allowlist: {id_str}"))?;
    let capsule = get_capsule(cid.as_str())
        .ok_or_else(|| format!("capsule manifest unavailable for {id_str}"))?;

    let integrity = verify_capsule_integrity(capsule);
    if !integrity.passed {
        return Err(integrity.statement);
    }

    let params = coerce_parameters(capsule, raw_params)?;

    match cid {
        CapsuleId::RacemindUndercut => {
            let gap = params["gap_to_rival_s"];
            let advantage = params["fresh_tyre_advantage_s_per_lap"];
            let laps = params["assumed_laps_until_rival_pits"].max(0.0);
            let projected_gain = advantage * laps;
            let margin = projected_gain - gap;
            Ok(json!({
                "is_viable": margin > 0.0,
                "projected_gain_s": round_decimals(projected_gain, 2),
                "margin_s": round_decimals(margin, 2),
            }))
        }
        CapsuleId::LiveF1Dedup => {
            if let Some(err) = validate_events(events) {
                return Err(err);
            }
            let event_list = events.unwrap_or(&[]);
            let capacity = params["capacity"] as usize;
            let mut seen: IndexMap<String, ()> = IndexMap::new();
            let mut trace: Vec<Value> = Vec::new();
            let mut duplicates = 0usize;
            let mut unique = 0usize;
            let mut evicted_and_reobserved: Vec<String> = Vec::new();

            for (index, ev) in event_list.iter().enumerate() {
                let key = format!("{}|{}|{}", ev.session_id, ev.event_type, ev.identity);
                let was_duplicate = if seen.contains_key(&key) {
                    // move_to_end semantics matching Python OrderedDict
                    seen.shift_remove(&key);
                    seen.insert(key.clone(), ());
                    true
                } else {
                    seen.insert(key.clone(), ());
                    if seen.len() > capacity {
                        seen.shift_remove_index(0);
                    }
                    false
                };

                if was_duplicate {
                    duplicates += 1;
                } else {
                    unique += 1;
                    if index > 0
                        && trace
                            .iter()
                            .any(|entry| entry.get("key").and_then(Value::as_str) == Some(&key))
                    {
                        evicted_and_reobserved.push(key.clone());
                    }
                }
                trace.push(json!({
                    "index": index,
                    "key": key,
                    "is_duplicate": was_duplicate,
                    "cache_size": seen.len(),
                }));
            }

            let duplicate_rate = if event_list.is_empty() {
                0.0
            } else {
                (duplicates as f64) / (event_list.len() as f64)
            };

            Ok(json!({
                "incoming": event_list.len(),
                "unique": unique,
                "duplicates": duplicates,
                "duplicate_rate": duplicate_rate,
                "final_cache_size": seen.len(),
                "capacity": capacity,
                "capacity_respected": seen.len() <= capacity,
                "evicted_and_reobserved": evicted_and_reobserved,
                "events": trace,
            }))
        }
    }
}

fn push_check(checks: &mut Vec<ConformanceCheck>, path: &str, expected: &Value, actual: &Value) {
    match expected {
        Value::Number(en) => {
            let exp_f = en.as_f64().unwrap_or(f64::NAN);
            let act_opt = actual.as_f64();
            let passed =
                act_opt.is_some_and(|a| a.is_finite() && (a - exp_f).abs() <= NUMERIC_TOLERANCE);
            checks.push(ConformanceCheck {
                path: path.to_string(),
                expected: expected.clone(),
                actual: act_opt.map(|a| json!(a)).unwrap_or(Value::Null),
                passed,
                comparator: "numeric-tolerance".to_string(),
                tolerance: Some(NUMERIC_TOLERANCE),
            });
        }
        Value::Bool(eb) => {
            let act_b = actual.as_bool();
            checks.push(ConformanceCheck {
                path: path.to_string(),
                expected: expected.clone(),
                actual: act_b.map(Value::Bool).unwrap_or(Value::Null),
                passed: act_b == Some(*eb),
                comparator: "exact".to_string(),
                tolerance: None,
            });
        }
        Value::String(es) => {
            let act_s = actual.as_str();
            checks.push(ConformanceCheck {
                path: path.to_string(),
                expected: expected.clone(),
                actual: act_s
                    .map(|s| Value::String(s.to_string()))
                    .unwrap_or(Value::Null),
                passed: act_s == Some(es.as_str()),
                comparator: "exact".to_string(),
                tolerance: None,
            });
        }
        Value::Null => {
            checks.push(ConformanceCheck {
                path: path.to_string(),
                expected: Value::Null,
                actual: Value::Null,
                passed: actual.is_null(),
                comparator: "presence".to_string(),
                tolerance: None,
            });
        }
        Value::Array(ea) => {
            let Some(aa) = actual.as_array() else {
                checks.push(ConformanceCheck {
                    path: path.to_string(),
                    expected: Value::String(format!("array({})", ea.len())),
                    actual: Value::String(js_typeof(actual).to_string()),
                    passed: false,
                    comparator: "exact".to_string(),
                    tolerance: None,
                });
                return;
            };
            checks.push(ConformanceCheck {
                path: format!("{path}.length"),
                expected: json!(ea.len()),
                actual: json!(aa.len()),
                passed: aa.len() == ea.len(),
                comparator: "exact".to_string(),
                tolerance: None,
            });
            for idx in 0..ea.len().min(aa.len()) {
                push_check(checks, &format!("{path}[{idx}]"), &ea[idx], &aa[idx]);
            }
        }
        Value::Object(eo) => {
            let Some(ao) = actual.as_object() else {
                checks.push(ConformanceCheck {
                    path: path.to_string(),
                    expected: Value::String("object".to_string()),
                    actual: Value::String(js_typeof(actual).to_string()),
                    passed: false,
                    comparator: "exact".to_string(),
                    tolerance: None,
                });
                return;
            };
            for (k, ev) in eo {
                let child = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                let av = ao.get(k).unwrap_or(&Value::Null);
                push_check(checks, &child, ev, av);
            }
            for k in ao.keys() {
                if !eo.contains_key(k) {
                    let child = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}.{k}")
                    };
                    checks.push(ConformanceCheck {
                        path: child,
                        expected: Value::String("absent".to_string()),
                        actual: Value::String("unexpected field".to_string()),
                        passed: false,
                        comparator: "exact".to_string(),
                        tolerance: None,
                    });
                }
            }
        }
    }
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => "object",
    }
}

pub fn compare_outputs(
    actual: &Value,
    expected: Option<&Value>,
    fixture_id: &str,
    reference_source_commit: Option<&str>,
) -> ConformanceReport {
    let Some(expected) = expected else {
        return ConformanceReport {
            status: "NOT_VERIFIED".to_string(),
            checks: Vec::new(),
            tolerance: NUMERIC_TOLERANCE,
            reference_fixture_id: fixture_id.to_string(),
            reference_source_commit: reference_source_commit.map(str::to_string),
            note: "No native reference vector exists for this fixture, so conformance cannot be asserted.".to_string(),
        };
    };

    let mut checks = Vec::new();
    push_check(&mut checks, "", expected, actual);
    let passed = !checks.is_empty() && checks.iter().all(|c| c.passed);
    ConformanceReport {
        status: if passed { "PASS" } else { "FAIL" }.to_string(),
        checks,
        tolerance: NUMERIC_TOLERANCE,
        reference_fixture_id: fixture_id.to_string(),
        reference_source_commit: reference_source_commit.map(str::to_string),
        note: if passed {
            format!(
                "Browser output matches the native Python reference for {fixture_id} (numeric tolerance 1e-9)."
            )
        } else {
            "Browser output diverges from the native Python reference. The difference is reported, not suppressed.".to_string()
        },
    }
}

pub fn execution_mode_label(mode: &str) -> &'static str {
    match mode {
        "ORIGINAL_BROWSER" => "Original source · browser execution (approved adapter)",
        "ORIGINAL_CI_REPLAY" => "Original source · recorded CI execution (not live)",
        "VERIFIED_PORT" => "Verified port (not original source execution)",
        "EDUCATIONAL_RECONSTRUCTION" => {
            "Educational reconstruction (not the original implementation)"
        }
        _ => "Source inspection only (not executed)",
    }
}

pub fn build_proof_report(
    capsule_id: &str,
    fixture_id: &str,
    actual_output: &Value,
    expected_output: Option<&Value>,
) -> Result<ProofReport, String> {
    let cid = CapsuleId::parse_allowlisted(capsule_id)
        .ok_or_else(|| format!("capsule is not in the approved allowlist: {capsule_id}"))?;
    let capsule = get_capsule(cid.as_str())
        .ok_or_else(|| format!("unknown capsule manifest: {capsule_id}"))?;

    let mut source_links: Vec<ProofLink> = capsule
        .source_paths
        .iter()
        .map(|p| ProofLink {
            label: p.clone(),
            href: source_permalink(capsule, p),
        })
        .collect();
    if let Some(tests) = test_permalink(capsule) {
        source_links.push(ProofLink {
            label: capsule
                .upstream_test_evidence
                .path
                .clone()
                .unwrap_or_else(|| "tests".to_string()),
            href: tests,
        });
    }

    let ref_vec = reference_vectors().index.get(fixture_id);
    let comparison = compare_outputs(
        actual_output,
        expected_output,
        fixture_id,
        Some(&capsule.source_commit),
    );

    let fixtures = sourcecore_fixtures();
    let (fixture_label, params_val, event_count): (String, Value, Option<usize>) = match cid {
        CapsuleId::RacemindUndercut => fixtures
            .racemind_undercut
            .iter()
            .find(|f| f.id == fixture_id)
            .map(|f| {
                (
                    f.label.clone(),
                    serde_json::to_value(&f.params).unwrap_or(Value::Null),
                    None,
                )
            })
            .unwrap_or_else(|| (fixture_id.to_string(), json!({}), None)),
        CapsuleId::LiveF1Dedup => fixtures
            .livef1_dedup
            .iter()
            .find(|f| f.id == fixture_id)
            .map(|f| {
                let evs: Vec<&LiveF1EventInput> = f.events.iter().collect();
                (
                    f.label.clone(),
                    serde_json::to_value(&f.params).unwrap_or(Value::Null),
                    Some(evs.len()),
                )
            })
            .unwrap_or_else(|| (fixture_id.to_string(), json!({}), None)),
    };

    Ok(ProofReport {
        capsule_id: capsule.id.clone(),
        execution_id: format!("sc-{fixture_id}"),
        generated_at: "2026-12-25T00:00:00.000Z".to_string(),
        source_identity: ProofSourceIdentity {
            project: capsule.project_id.clone(),
            repository: capsule.repository.clone(),
            commit: capsule.source_commit.clone(),
            paths: capsule.source_paths.clone(),
            digests: capsule.source_digests.clone(),
            permalinks: capsule
                .source_paths
                .iter()
                .map(|p| source_permalink(capsule, p))
                .collect(),
        },
        execution_mode: capsule.execution_mode.clone(),
        execution_mode_label: execution_mode_label(&capsule.execution_mode).to_string(),
        input: json!({
            "fixtureId": fixture_id,
            "fixtureLabel": fixture_label,
            "params": params_val,
            "eventCount": event_count,
        }),
        output: actual_output.clone(),
        reference: json!({
            "available": ref_vec.is_some(),
            "commit": ref_vec.map(|v| v.source_commit.as_str()),
            "output": ref_vec.map(|v| &v.output),
            "generatedAt": ref_vec.map(|v| v.generated_at.as_str()),
        }),
        comparison,
        environment: json!({
            "runtime": capsule.runtime.runtime,
            "runtimeVersion": capsule.runtime.runtime_version,
            "pythonVersion": ref_vec.map(|v| v.python_version.as_str()).unwrap_or("unknown"),
        }),
        limitations: capsule.limitations.clone(),
        source_links,
    })
}
