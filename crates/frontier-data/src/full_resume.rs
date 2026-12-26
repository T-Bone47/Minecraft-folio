use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;

use crate::role_resumes::{
    ROLE_RESUMES, RoleResumeEducation, RoleResumeExperience, RoleResumeProject,
    RoleResumeSkillGroup,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeContent {
    pub headline: String,
    pub summary: String,
    pub skills: Vec<RoleResumeSkillGroup>,
    pub experience: Vec<RoleResumeExperience>,
    pub projects: Vec<RoleResumeProject>,
    pub education: RoleResumeEducation,
}

fn s(v: &str) -> String {
    v.to_string()
}

fn merge_projects() -> Vec<RoleResumeProject> {
    let ai_ml = &ROLE_RESUMES[0];
    let software = &ROLE_RESUMES[1];
    let mut seen = HashSet::new();
    let mut merged = Vec::new();
    for project in ai_ml.projects.iter().chain(software.projects.iter()) {
        if seen.insert(project.name.clone()) {
            merged.push(project.clone());
        }
    }
    merged
}

pub static FULL_RESUME: LazyLock<ResumeContent> = LazyLock::new(|| {
    let ai_ml = &ROLE_RESUMES[0];
    let software = &ROLE_RESUMES[1];
    ResumeContent {
        headline: s("AI / ML ENGINEER  |  SOFTWARE ENGINEER"),
        summary: s(
            "Integrated M.Tech CSE student (expected 2029) and AI/ML & software development intern at IGNICT. Work covers embedding-based applicant-job matching, Python/TypeScript APIs, PostgreSQL systems, LLM-assisted applications and measurable retrieval evaluation, with an emphasis on reproducibility, evidence-backed outputs and automated testing. Projects span grounded LLM assistants, ML forecasting, real-time data platforms and motorsport simulation.",
        ),
        skills: vec![
            RoleResumeSkillGroup {
                label: s("Programming & Fundamentals"),
                items: s(
                    "Python, TypeScript, JavaScript, SQL, Java; object-oriented programming, data structures and algorithms, pandas, NumPy, Matplotlib",
                ),
            },
            RoleResumeSkillGroup {
                label: s("AI / Machine Learning"),
                items: s(
                    "scikit-learn, XGBoost, PyTorch, TensorFlow, forecasting, embeddings, sentence-transformers, vector search, pgvector, NDCG/MRR model evaluation",
                ),
            },
            RoleResumeSkillGroup {
                label: s("LLM & Agent Systems"),
                items: s(
                    "prompt engineering, retrieval-augmented generation (RAG), typed tool calling, structured outputs, context memory, grounding, evaluation harnesses, Groq/Claude APIs, MCP integration testing",
                ),
            },
            RoleResumeSkillGroup {
                label: s("Backend, Data & APIs"),
                items: s(
                    "FastAPI, Node.js/Fastify, REST APIs, PostgreSQL, Prisma, SQLAlchemy, Alembic, WebSockets, Docker, Pytest, Git/GitHub",
                ),
            },
            RoleResumeSkillGroup {
                label: s("Frontend & Tools"),
                items: s("React, Angular, HTML/CSS, Playwright, Vercel"),
            },
        ],
        experience: vec![RoleResumeExperience {
            organization: ai_ml.experience[0].organization.clone(),
            role: ai_ml.experience[0].role.clone(),
            period: ai_ml.experience[0].period.clone(),
            bullets: {
                let mut bullets = ai_ml.experience[0].bullets.clone();
                bullets.push(software.experience[0].bullets[1].clone());
                bullets
            },
        }],
        projects: merge_projects(),
        education: ai_ml.education.clone(),
    }
});
