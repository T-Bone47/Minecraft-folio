use crate::contact_form::encode_url_component;
use crate::sourcecore::{CandidateReactor, candidate_reactors, source_capsules};
use frontier_data::SITE_IDENTITY_DATA;
pub use frontier_data::handoff_data::{
    AUDITED_PORTFOLIO_COMMIT, AttributionKind, DECISION_RECORDS, ENGINEERING_TASKS, EvidenceKind,
    FEEDBACK_RECORDS, HANDOFF_EVIDENCE, HandoffContentProblem, HandoffEvidenceRef,
    HandoffProjectId, HandoffRegistryHealth, LOCAL_PORTFOLIO_COMMIT, OWNERSHIP_RECORDS,
    PROJECT_HANDOFFS, PublicationDecision, PublicationState, REVIEW_CASES, ReviewCaseType,
    WALKTHROUGHS, evaluate_feedback_publication, evaluate_ownership_publication,
    evaluate_review_case_publication, evaluate_walkthrough_publication,
    get_handoff_registry_health, is_renderable_ownership, summarise_ownership,
    validate_handoff_content,
};
use serde::{Deserialize, Serialize};

pub const COLLABORATION_CENTRE_ID: &str = "collaboration";
pub const MAX_QUESTION_LENGTH: usize = 1200;
pub const MIN_QUESTION_LENGTH: usize = 12;
pub const QUESTION_DELIVERY_NOTICE: &str = "Nothing has been sent. This page only prepares a draft on your device; your mail client decides whether to send it.";

pub struct HandoffRepositories {
    pub racemind_commit: &'static str,
    pub sentinel_commit: &'static str,
    pub ea_fc_commit: &'static str,
    pub portfolio_commit: &'static str,
}

pub const HANDOFF_REPOSITORIES: HandoffRepositories = HandoffRepositories {
    racemind_commit: "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d",
    sentinel_commit: "da9583bf6c731903a77b44c84c7868c701bdccea",
    ea_fc_commit: "0ab8cfebf00570f78b5829c6a64c873075bb8849",
    portfolio_commit: AUDITED_PORTFOLIO_COMMIT,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollaborationStation {
    pub id: &'static str,
    pub label: &'static str,
    pub sublabel: &'static str,
    pub route: &'static str,
    pub dialog_title: &'static str,
    pub local_position: [f64; 3],
    pub accent: &'static str,
}

pub const COLLABORATION_STATIONS: [CollaborationStation; 7] = [
    CollaborationStation {
        id: "handoff_hub",
        label: "PROJECT HANDOVER TERMINAL",
        sublabel: "Select a project and join it as an engineer",
        route: "/handoff",
        dialog_title: "Project handover terminal",
        local_position: [0.0, 1.05, 3.1],
        accent: "#f9cf59",
    },
    CollaborationStation {
        id: "handoff_ownership",
        label: "OWNERSHIP ARCHIVE",
        sublabel: "Withheld contribution records and their reasons",
        route: "/handoff/ownership",
        dialog_title: "Engineering ownership archive",
        local_position: [-4.4, 1.35, -2.7],
        accent: "#ef4444",
    },
    CollaborationStation {
        id: "handoff_decisions",
        label: "DECISION COURT",
        sublabel: "Alternatives, trade-offs and reopening conditions",
        route: "/handoff/decisions",
        dialog_title: "Engineering Decision Court",
        local_position: [-3.1, 1.35, 0.4],
        accent: "#22d3ee",
    },
    CollaborationStation {
        id: "handoff_reviews",
        label: "CODE REVIEW WORKBENCH",
        sublabel: "Before, after, reasoning and the pinning test",
        route: "/handoff/reviews",
        dialog_title: "Code review workbench",
        local_position: [-0.6, 1.05, 0.4],
        accent: "#34d399",
    },
    CollaborationStation {
        id: "handoff_walkthroughs",
        label: "WALKTHROUGH LIBRARY",
        sublabel: "Planned personal recordings — none exist yet",
        route: "/handoff/walkthroughs",
        dialog_title: "Technical walkthrough library",
        local_position: [2.0, 1.35, 0.4],
        accent: "#a78bfa",
    },
    CollaborationStation {
        id: "handoff_tasks",
        label: "WORK ORDER BOARD",
        sublabel: "Bounded tasks with acceptance criteria",
        route: "/handoff/tasks",
        dialog_title: "Engineering work order board",
        local_position: [4.4, 1.35, -2.7],
        accent: "#fb923c",
    },
    CollaborationStation {
        id: "handoff_ask",
        label: "TECHNICAL DISCUSSION DESK",
        sublabel: "Prepare a question — nothing is sent automatically",
        route: "/handoff",
        dialog_title: "Technical discussion desk",
        local_position: [1.9, 1.05, -3.0],
        accent: "#60a5fa",
    },
];

pub fn get_collaboration_station(id: &str) -> Option<&'static CollaborationStation> {
    COLLABORATION_STATIONS.iter().find(|s| s.id == id)
}

pub fn is_handoff_station(id: &str) -> bool {
    id.starts_with("handoff_")
}

pub fn evidence_permalink(evidence: &HandoffEvidenceRef) -> String {
    match evidence.path.as_deref() {
        Some(path) if !path.is_empty() => {
            format!("{}/blob/{}/{path}", evidence.repository, evidence.commit)
        }
        _ => format!("{}/commit/{}", evidence.repository, evidence.commit),
    }
}

pub fn evidence_href(evidence: &HandoffEvidenceRef) -> Option<String> {
    (!evidence.local_only).then(|| evidence_permalink(evidence))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutableCapsuleLink {
    pub capsule_id: String,
    pub title: String,
    pub commit: String,
    pub paths: Vec<String>,
    pub href: String,
}

pub fn executable_capsules_for(project_id: &str) -> Vec<ExecutableCapsuleLink> {
    source_capsules()
        .iter()
        .filter(|c| c.project_id == project_id)
        .map(|c| ExecutableCapsuleLink {
            capsule_id: c.id.clone(),
            title: c.title.clone(),
            commit: c.source_commit.clone(),
            paths: c.source_paths.clone(),
            href: format!("/sourcecore/{}", c.id),
        })
        .collect()
}

pub fn source_only_reactors_for(project_id: &str) -> Vec<&'static CandidateReactor> {
    candidate_reactors()
        .iter()
        .filter(|r| r.project_id == project_id)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionValidation {
    pub ok: bool,
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltQuestion {
    pub subject: String,
    pub body: String,
    pub mailto_href: String,
    pub delivery_notice: String,
}

fn strip_control_characters(value: &str) -> String {
    let replaced: String = value
        .chars()
        .map(|c| {
            let code = c as u32;
            if code <= 0x1F || code == 0x7F { ' ' } else { c }
        })
        .collect();
    replaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clamp_chars(value: &str, max: usize) -> String {
    let cleaned = strip_control_characters(value);
    if cleaned.chars().count() > max {
        let mut out: String = cleaned.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        cleaned
    }
}

fn is_hex_40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn validate_question_input(
    project_id: &str,
    module_path: &str,
    audited_commit: &str,
    visitor_question: &str,
) -> QuestionValidation {
    let mut problems = Vec::new();
    let question = strip_control_characters(visitor_question);
    if project_id.is_empty() {
        problems.push("No project selected.".to_string());
    }
    if module_path.trim().is_empty() {
        problems.push("No source module selected.".to_string());
    }
    if !is_hex_40(audited_commit) {
        problems.push("The audited revision is not a full 40-character commit SHA.".to_string());
    }
    let qlen = question.chars().count();
    if qlen < MIN_QUESTION_LENGTH {
        problems.push(format!(
            "Ask at least {MIN_QUESTION_LENGTH} characters so the question is answerable."
        ));
    }
    if qlen > MAX_QUESTION_LENGTH {
        problems.push(format!(
            "Keep the question under {MAX_QUESTION_LENGTH} characters."
        ));
    }
    QuestionValidation {
        ok: problems.is_empty(),
        problems,
    }
}

pub fn build_technical_question(
    project_name: &str,
    module_path: &str,
    audited_commit: &str,
    decision_id: Option<&str>,
    experiment_id: Option<&str>,
    visitor_name: Option<&str>,
    visitor_question: &str,
) -> BuiltQuestion {
    let project = clamp_chars(project_name, 80);
    let module = clamp_chars(module_path, 160);
    let commit = strip_control_characters(audited_commit);
    let name = visitor_name.map(|n| clamp_chars(n, 80)).unwrap_or_default();
    let question = clamp_chars(visitor_question, MAX_QUESTION_LENGTH);
    let tail = module.rsplit('/').next().unwrap_or(&module);
    let subject = format!("Technical question — {project} · {tail}");

    let mut lines = vec![
        "Hello Asish,".to_string(),
        String::new(),
        format!(
            "I reviewed the {project} handover in FRONTIER HANDOFF and I have a technical question."
        ),
        String::new(),
        format!("Project: {project}"),
        format!("Module: {module}"),
        format!("Audited revision: {commit}"),
    ];
    if let Some(d) = decision_id.filter(|s| !s.is_empty()) {
        lines.push(format!("Decision record: {d}"));
    }
    if let Some(e) = experiment_id.filter(|s| !s.is_empty()) {
        lines.push(format!("Executable experiment: {e}"));
    }
    lines.push(String::new());
    lines.push("Question:".to_string());
    lines.push(question);
    lines.push(String::new());
    if !name.is_empty() {
        lines.push(format!("— {name}"));
    }
    lines.push(String::new());
    lines.push(
        "(Prepared locally in the Engineering Frontier handover. No visitor data was stored or transmitted to build this draft.)"
            .to_string(),
    );
    let body = lines.join("\n");
    let mailto_href = format!(
        "mailto:{}?subject={}&body={}",
        SITE_IDENTITY_DATA.social.email,
        encode_url_component(&subject),
        encode_url_component(&body)
    );

    BuiltQuestion {
        subject,
        body,
        mailto_href,
        delivery_notice: QUESTION_DELIVERY_NOTICE.to_string(),
    }
}
