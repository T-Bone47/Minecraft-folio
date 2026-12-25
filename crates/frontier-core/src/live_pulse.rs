use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

const REGISTRY_JSON: &str = include_str!("../data/live_pulse_registry.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePulseRegistryFile {
    pub repositories: Vec<Value>,
    pub recent_events: Vec<Value>,
    pub incident_log: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePulseSnapshot {
    pub fetched_at: String,
    pub stale: bool,
    pub source: String,
    pub total_repositories: usize,
    pub total_passing_tests: usize,
    pub repositories: Vec<Value>,
    pub recent_events: Vec<Value>,
    pub incident_log: Vec<Value>,
}

static LIVE_PULSE_CACHE: LazyLock<LivePulseRegistryFile> = LazyLock::new(|| {
    serde_json::from_str(REGISTRY_JSON).expect("valid embedded live_pulse_registry.json")
});

pub fn canonical_repositories() -> &'static [Value] {
    &LIVE_PULSE_CACHE.repositories
}

pub fn canonical_timeline_events() -> &'static [Value] {
    &LIVE_PULSE_CACHE.recent_events
}

pub fn canonical_incidents() -> &'static [Value] {
    &LIVE_PULSE_CACHE.incident_log
}

pub fn get_live_pulse_snapshot() -> LivePulseSnapshot {
    LivePulseSnapshot {
        fetched_at: "2026-11-13T09:00:00Z".to_string(),
        stale: false,
        source: "build_snapshot".to_string(),
        total_repositories: LIVE_PULSE_CACHE.repositories.len(),
        total_passing_tests: 116,
        repositories: LIVE_PULSE_CACHE.repositories.clone(),
        recent_events: LIVE_PULSE_CACHE.recent_events.clone(),
        incident_log: LIVE_PULSE_CACHE.incident_log.clone(),
    }
}
