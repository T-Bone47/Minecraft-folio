use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::projects::{EvidenceLevel, PROJECTS, ProjectMediaKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub value: String,
    pub label: String,
    pub grade: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectEvidence {
    pub id: String,
    pub name: String,
    pub description: String,
    pub problem: String,
    pub architecture: String,
    pub technologies: Vec<String>,
    pub implementation: String,
    pub outcomes: Vec<Outcome>,
    pub data_sources: Vec<String>,
    pub repository: Option<String>,
    pub documentation: Option<String>,
    pub screenshots: Vec<String>,
    pub facility: String,
    pub missions: Vec<String>,
    pub review: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportingSource {
    pub repository: String,
    pub review: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportingSources {
    pub ignict: SupportingSource,
    pub football: SupportingSource,
}

fn evidence_grade_str(level: EvidenceLevel) -> &'static str {
    match level {
        EvidenceLevel::RepositoryReported => "repository-reported",
        EvidenceLevel::Unverified => "unverified",
        EvidenceLevel::Verified => "verified",
        EvidenceLevel::Measured => "measured",
        EvidenceLevel::Tested => "tested",
        EvidenceLevel::Illustrative => "illustrative",
        EvidenceLevel::Synthetic => "synthetic",
        EvidenceLevel::Planned => "planned",
        EvidenceLevel::InDevelopment => "in-development",
    }
}

pub static PROJECT_EVIDENCE: LazyLock<Vec<ProjectEvidence>> = LazyLock::new(|| {
    PROJECTS
        .iter()
        .map(|p| ProjectEvidence {
            id: p.slug.clone(),
            name: p.title.clone(),
            description: p.description.clone(),
            problem: p.problem_statement.clone(),
            architecture: p.architecture.summary.clone(),
            technologies: p.technologies.clone(),
            implementation: p.implementation_details.clone(),
            outcomes: p
                .metrics
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(|m| Outcome {
                    value: m.value.clone(),
                    label: m.label.clone(),
                    grade: m
                        .evidence
                        .map(evidence_grade_str)
                        .unwrap_or("unverified")
                        .to_string(),
                })
                .collect(),
            data_sources: p.links.repository.iter().cloned().collect(),
            repository: p.links.repository.clone(),
            documentation: p.links.documentation.clone(),
            screenshots: p
                .media
                .as_ref()
                .map(|media| {
                    media
                        .items
                        .iter()
                        .filter(|item| item.kind == ProjectMediaKind::Screenshot)
                        .map(|item| item.src.clone())
                        .collect()
                })
                .unwrap_or_default(),
            facility: p.facility.clone(),
            missions: if p.slug == "racemind-ai" || p.slug == "live-f1-intelligence" {
                vec!["drive".to_string(), "system".to_string()]
            } else {
                vec!["experiment".to_string()]
            },
            review: p
                .evidence_review
                .as_ref()
                .map(|r| r.summary.clone())
                .unwrap_or_else(|| "Evidence pending".to_string()),
        })
        .collect()
});

pub static SUPPORTING_SOURCES: LazyLock<SupportingSources> = LazyLock::new(|| {
    SupportingSources {
    ignict: SupportingSource {
        repository: "https://github.com/T-Bone47/IGNICT".to_string(),
        review: "Public repository was empty when inspected on 2026-11-07. No implementation or model results verified.".to_string(),
    },
    football: SupportingSource {
        repository: "https://github.com/T-Bone47/Football_OS".to_string(),
        review: "Public source contains API, data, migrations and tests. No benchmark was reproduced here.".to_string(),
    },
}
});
