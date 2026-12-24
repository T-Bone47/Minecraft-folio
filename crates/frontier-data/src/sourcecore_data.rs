use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub const PINNED_DIGESTS_JSON: &str = include_str!("../../../lib/sourcecore/pinnedDigests.json");
pub const FIXTURES_JSON: &str = include_str!("../../../lib/sourcecore/fixtures.json");
pub const REFERENCE_VECTORS_JSON: &str =
    include_str!("../../../lib/sourcecore/generated/referenceVectors.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RaceMindParams {
    pub gap_to_rival_s: f64,
    pub fresh_tyre_advantage_s_per_lap: f64,
    pub assumed_laps_until_rival_pits: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RaceMindFixture {
    pub id: String,
    pub label: String,
    pub description: String,
    pub params: RaceMindParams,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveF1Params {
    pub capacity: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveF1EventInput {
    pub session_id: String,
    pub event_type: String,
    pub identity: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveF1Fixture {
    pub id: String,
    pub label: String,
    pub description: String,
    pub params: LiveF1Params,
    pub events: Vec<LiveF1EventInput>,
    #[serde(default)]
    pub derived_from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceCoreFixtures {
    #[serde(rename = "racemind-undercut")]
    pub racemind_undercut: Vec<RaceMindFixture>,
    #[serde(rename = "livef1-dedup")]
    pub livef1_dedup: Vec<LiveF1Fixture>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceVector {
    pub fixture_id: String,
    pub capsule_id: String,
    pub source_commit: String,
    pub source_digest: String,
    pub python_version: String,
    pub generated_at: String,
    pub output: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceVectorsFile {
    pub python_version: String,
    pub generated_at: String,
    pub vectors: Vec<ReferenceVector>,
    pub index: BTreeMap<String, ReferenceVector>,
}

static PINNED_DIGESTS_CACHE: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(PINNED_DIGESTS_JSON).expect("valid embedded pinnedDigests.json")
});

static FIXTURES_CACHE: LazyLock<SourceCoreFixtures> =
    LazyLock::new(|| serde_json::from_str(FIXTURES_JSON).expect("valid embedded fixtures.json"));

static REFERENCE_VECTORS_CACHE: LazyLock<ReferenceVectorsFile> = LazyLock::new(|| {
    serde_json::from_str(REFERENCE_VECTORS_JSON).expect("valid embedded referenceVectors.json")
});

pub fn pinned_digests() -> &'static BTreeMap<String, String> {
    &PINNED_DIGESTS_CACHE
}

pub fn sourcecore_fixtures() -> &'static SourceCoreFixtures {
    &FIXTURES_CACHE
}

pub fn reference_vectors() -> &'static ReferenceVectorsFile {
    &REFERENCE_VECTORS_CACHE
}
