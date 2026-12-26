use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperienceEntry {
    pub id: String,
    pub organization: String,
    pub role: String,
    pub period: String,
    pub focus: Vec<String>,
    pub is_personal_project: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EducationEntry {
    pub institution: String,
    pub program: String,
    pub period: Option<String>,
    pub leadership: Option<String>,
}

pub static EXPERIENCE: LazyLock<Vec<ExperienceEntry>> = LazyLock::new(|| {
    vec![ExperienceEntry {
        id: "ignict".to_string(),
        organization: "IGNICT".to_string(),
        role: "AI/ML & Software Development Intern".to_string(),
        period: "Aug 2026 — Present".to_string(),
        focus: vec![
            "Embedding retrieval (sentence-transformers, pgvector)".to_string(),
            "Deterministic ranking evaluation (NDCG@3, MRR, Precision@1)".to_string(),
            "Interniate backend (Fastify, Prisma, PostgreSQL)".to_string(),
            "Docker configuration & automated validation".to_string(),
        ],
        is_personal_project: false,
    }]
});

pub static EDUCATION: LazyLock<EducationEntry> = LazyLock::new(|| EducationEntry {
    institution: "VIT-AP University".to_string(),
    program: "Integrated M.Tech, Computer Science & Engineering (Core)".to_string(),
    period: Some("Expected 2029".to_string()),
    leadership: Some("CSI, VIT-AP: Associate Lead · GDG VIT-AP: AI/ML Team Member".to_string()),
});
