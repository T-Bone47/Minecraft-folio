use frontier_data::SITE_IDENTITY_DATA;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

const PROFILES_JSON: &str = include_str!("../data/dossier_profiles.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DossierMetric {
    pub label: String,
    pub value: String,
    pub subtext: String,
    pub verification_level: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DossierProject {
    pub name: String,
    pub repo_url: String,
    pub commit_sha: String,
    pub evidence_layer_count: usize,
    pub key_invariants: Vec<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DossierProfile {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub target_roles: Vec<String>,
    pub executive_summary: String,
    pub key_metrics: Vec<DossierMetric>,
    pub featured_projects: Vec<DossierProject>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateDossier {
    pub candidate_name: String,
    pub active_track: String,
    pub github_profile: String,
    pub canonical_origin: String,
    pub resume_url: String,
    pub profile: DossierProfile,
}

static PROFILES_CACHE: LazyLock<IndexMap<String, DossierProfile>> = LazyLock::new(|| {
    serde_json::from_str(PROFILES_JSON).expect("valid embedded dossier_profiles.json")
});

pub fn dossier_profiles() -> &'static IndexMap<String, DossierProfile> {
    &PROFILES_CACHE
}

pub fn get_candidate_dossier(track_id: Option<&str>) -> CandidateDossier {
    let key = track_id
        .filter(|t| PROFILES_CACHE.contains_key(*t))
        .unwrap_or("motorsport");
    let profile = PROFILES_CACHE[key].clone();
    CandidateDossier {
        candidate_name: SITE_IDENTITY_DATA.name.to_string(),
        active_track: key.to_string(),
        github_profile: SITE_IDENTITY_DATA.social.github.to_string(),
        canonical_origin: "https://asish-engineering-world.vercel.app".to_string(),
        resume_url: SITE_IDENTITY_DATA.social.resume_url.to_string(),
        profile,
    }
}
