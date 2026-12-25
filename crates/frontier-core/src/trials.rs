use crate::js_math::js_math_round;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

const TRIALS_JSON: &str = include_str!("../data/trials_registry.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialHypothesis {
    pub id: String,
    pub label: String,
    pub description: String,
    pub technical_reasoning: String,
    pub is_correct: bool,
    pub feedback: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialAction {
    pub id: String,
    pub label: String,
    pub description: String,
    pub is_optimal: bool,
    pub trade_offs: Vec<String>,
    pub consequences: String,
    #[serde(default)]
    pub simulated_delta_s: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialScenario {
    pub id: String,
    pub division: String,
    pub title: String,
    pub subtitle: String,
    #[serde(default)]
    pub facility_id: String,
    pub briefing: String,
    #[serde(default)]
    pub symptom_summary: String,
    pub estimated_minutes: u32,
    pub provenance_label: String,
    pub skills_demonstrated: Vec<String>,
    pub hypotheses: Vec<TrialHypothesis>,
    pub actions: Vec<TrialAction>,
    #[serde(default)]
    pub code_references: Vec<serde_json::Value>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialNpc {
    pub id: String,
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub facility_id: String,
    pub coordinates: [f64; 3],
    pub dialogue: serde_json::Value,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrialsRegistryFile {
    pub trials: Vec<TrialScenario>,
    pub npcs: Vec<TrialNpc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialEvaluationResult {
    pub trial_id: String,
    pub division: String,
    pub title: String,
    pub status: String,
    pub score_pct: i64,
    pub selected_hypothesis: TrialHypothesis,
    pub selected_action: TrialAction,
    pub evidence_examined: Vec<String>,
    pub observed_consequences: String,
    pub reasoning: String,
    pub trade_offs: Vec<String>,
    pub skills_demonstrated: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simulated_delta_s: Option<f64>,
    pub timestamp: String,
    pub provenance_label: String,
}

static TRIALS_CACHE: LazyLock<TrialsRegistryFile> = LazyLock::new(|| {
    serde_json::from_str(TRIALS_JSON).expect("valid embedded trials_registry.json")
});

pub fn all_trials() -> &'static [TrialScenario] {
    &TRIALS_CACHE.trials
}

pub fn all_trial_npcs() -> &'static [TrialNpc] {
    &TRIALS_CACHE.npcs
}

pub fn get_trial_by_id(id: &str) -> Option<&'static TrialScenario> {
    all_trials().iter().find(|t| t.id == id)
}

pub fn get_trial_by_division(division: &str) -> Option<&'static TrialScenario> {
    all_trials().iter().find(|t| t.division == division)
}

pub fn evaluate_trial(
    scenario: &TrialScenario,
    selected_hypothesis: &TrialHypothesis,
    selected_action: &TrialAction,
    evidence_examined: &[String],
) -> TrialEvaluationResult {
    let hypothesis_score = if selected_hypothesis.is_correct {
        50.0
    } else {
        0.0
    };
    let action_score = if selected_action.is_optimal {
        40.0
    } else if selected_action
        .simulated_delta_s
        .is_some_and(|delta| delta < 0.2)
    {
        15.0
    } else {
        5.0
    };
    let evidence_score = ((evidence_examined.len() as f64) * 3.5).min(10.0);
    let total_score_pct = js_math_round(hypothesis_score + action_score + evidence_score) as i64;

    let status = if total_score_pct >= 85 {
        "RESOLVED"
    } else if total_score_pct >= 50 {
        "PARTIALLY_RESOLVED"
    } else {
        "UNRESOLVED"
    };

    let observed_consequences = format!(
        "{} Resulting Action Impact: {}",
        selected_hypothesis.feedback, selected_action.consequences
    );
    let reasoning = [
        format!(
            "Diagnostic Assessment: {}",
            selected_hypothesis.technical_reasoning
        ),
        format!(
            "Engineering Intervention: Selected \"{}\".",
            selected_action.label
        ),
        if selected_action.is_optimal {
            "Action directly targets the root physical/architectural bottleneck without introducing secondary parasitic losses.".to_string()
        } else {
            "Action is suboptimal: it incurs parasitic trade-offs or fails to eliminate the primary bottleneck.".to_string()
        },
    ]
    .join(" ");

    TrialEvaluationResult {
        trial_id: scenario.id.clone(),
        division: scenario.division.clone(),
        title: scenario.title.clone(),
        status: status.to_string(),
        score_pct: total_score_pct,
        selected_hypothesis: selected_hypothesis.clone(),
        selected_action: selected_action.clone(),
        evidence_examined: evidence_examined.to_vec(),
        observed_consequences,
        reasoning,
        trade_offs: selected_action.trade_offs.clone(),
        skills_demonstrated: scenario.skills_demonstrated.clone(),
        simulated_delta_s: selected_action.simulated_delta_s,
        timestamp: "2026-12-25T00:00:00.000Z".to_string(),
        provenance_label: scenario.provenance_label.clone(),
    }
}
