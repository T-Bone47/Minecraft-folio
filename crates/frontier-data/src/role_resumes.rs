use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::site::SITE_ASSETS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoleResumeId {
    AiMl,
    SoftwareEngineering,
}

impl RoleResumeId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AiMl => "ai-ml",
            Self::SoftwareEngineering => "software-engineering",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResumeSkillGroup {
    pub label: String,
    pub items: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResumeExperience {
    pub organization: String,
    pub role: String,
    pub period: String,
    pub bullets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResumeProject {
    pub name: String,
    pub focus: String,
    pub year: String,
    pub bullets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResumeEducation {
    pub institution: String,
    pub program: String,
    pub period: String,
    pub leadership: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResume {
    pub id: RoleResumeId,
    pub headline: String,
    pub short_label: String,
    pub role_target: String,
    pub proof: String,
    pub file_name: String,
    pub pdf_href: String,
    pub text_href: String,
    pub summary: String,
    pub skills: Vec<RoleResumeSkillGroup>,
    pub experience: Vec<RoleResumeExperience>,
    pub projects: Vec<RoleResumeProject>,
    pub education: RoleResumeEducation,
}

fn s(v: &str) -> String {
    v.to_string()
}

pub fn resume_education() -> RoleResumeEducation {
    RoleResumeEducation {
        institution: s("VIT-AP University"),
        program: s("Integrated M.Tech, Computer Science & Engineering (Core)"),
        period: s("Expected 2029"),
        leadership: s("CSI, VIT-AP: Associate Lead  |  GDG VIT-AP: AI/ML Team Member"),
    }
}

pub static ROLE_RESUMES: LazyLock<Vec<RoleResume>> = LazyLock::new(|| {
    let edu = resume_education();
    vec![
        RoleResume {
            id: RoleResumeId::AiMl,
            headline: s(
                "AI/ML ENGINEERING  |  APPLIED MACHINE LEARNING  |  LLM & RETRIEVAL SYSTEMS",
            ),
            short_label: s("AI/ML RESUME"),
            role_target: s("AI/ML internship and applied machine learning roles"),
            proof: s("32 deterministic cases: NDCG@3 = 1.0, MRR = 1.0"),
            file_name: s("Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf"),
            pdf_href: SITE_ASSETS.role_resumes.ai_ml.pdf.to_string(),
            text_href: SITE_ASSETS.role_resumes.ai_ml.text.to_string(),
            summary: s(
                "Integrated M.Tech CSE student (expected 2029) and AI/ML intern at IGNICT with experience in embedding-based applicant-job matching, Python APIs, and measurable retrieval evaluation. Projects span grounded LLM assistants, ML forecasting, and real-time data platforms, with an emphasis on reproducibility, evidence-backed outputs, and automated testing.",
            ),
            skills: vec![
                RoleResumeSkillGroup {
                    label: s("Programming & Data"),
                    items: s(
                        "Python, SQL, Java, TypeScript, pandas, NumPy, scikit-learn, Matplotlib, exploratory analysis, feature engineering, regression/classification ML",
                    ),
                },
                RoleResumeSkillGroup {
                    label: s("Search & Ranking"),
                    items: s(
                        "XGBoost, PyTorch, TensorFlow, forecasting, embeddings, sentence-transformers, vector search, pgvector, NDCG/MRR, model evaluation",
                    ),
                },
                RoleResumeSkillGroup {
                    label: s("LLM & Agent Systems"),
                    items: s(
                        "prompt engineering, retrieval-augmented generation (RAG), tool calling, context memory, structured outputs, grounding, evaluation harnesses, Groq/Claude APIs",
                    ),
                },
                RoleResumeSkillGroup {
                    label: s("Backend & Engineering"),
                    items: s(
                        "FastAPI, REST APIs, PostgreSQL, SQLAlchemy, Prisma/Fastify, Docker, Pytest, Git/GitHub, WebSockets, Alembic",
                    ),
                },
            ],
            experience: vec![RoleResumeExperience {
                organization: s("IGNICT"),
                role: s("AI/ML & Software Development Intern"),
                period: s("Aug 2026 - Present"),
                bullets: vec![
                    s(
                        "Built embedding-based applicant-opportunity matching with Python, sentence-transformers, PostgreSQL/pgvector retrieval and deterministic, profile-aware relevance ranking.",
                    ),
                    s(
                        "Evaluated 32 deterministic ranking cases: NDCG@3 = 1.0, MRR = 1.0 and Precision@1 = 1.0 on that test set (not a production-wide accuracy claim).",
                    ),
                    s(
                        "Contributed to applicant/opportunity relational models and the Interniate backend migration, integrating Fastify/Prisma REST APIs, Docker configuration and automated validation.",
                    ),
                ],
            }],
            projects: vec![
                RoleResumeProject {
                    name: s("Football Intelligence OS"),
                    focus: s("Grounded LLM Copilot & Evaluation"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Implemented typed tool calling, documentation retrieval, evidence provenance and numeric-claim validation; built a 12-case evaluation harness and documented live Groq tests exposing tool-choice, grounding and schema failures.",
                    )],
                },
                RoleResumeProject {
                    name: s("VyaparPulse"),
                    focus: s("Revenue Forecasting & Voice AI"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Integrated XGBoost-based revenue forecasting and voice-driven transaction extraction into an AI-powered micro-business finance workflow; team advanced to the Smart India Hackathon 2026 final round.",
                    )],
                },
                RoleResumeProject {
                    name: s("RaceMind AI"),
                    focus: s("LLM-Assisted Race Engineering"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Developed FastAPI/PostgreSQL telemetry services and deterministic race-strategy logic; integrated contextual LLM Q&A with bounded session conversation memory and automated backend tests.",
                    )],
                },
                RoleResumeProject {
                    name: s("RaceWise & Sentinel AI"),
                    focus: s("Prompting and Evidence Validation"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Implemented versioned prompt templates, structured-output handling, grounded response generation, evidence-based answer critique and deterministic fallback paths.",
                    )],
                },
                RoleResumeProject {
                    name: s("Live F1 Intelligence"),
                    focus: s("Real-Time Data Pipelines"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Validated ingestion, normalization and replay of 1,067,193 canonical telemetry events at approximately 2,650 events/s in a documented benchmark run.",
                    )],
                },
            ],
            education: edu.clone(),
        },
        RoleResume {
            id: RoleResumeId::SoftwareEngineering,
            headline: s("SOFTWARE ENGINEERING  |  AI AGENTS & AUTOMATION  |  PYTHON & TYPESCRIPT"),
            short_label: s("SWE RESUME"),
            role_target: s("Software engineering internship and full-stack roles"),
            proof: s("32 documented cases: NDCG@3, MRR, Precision@1 = 1.0"),
            file_name: s(
                "Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
            ),
            pdf_href: SITE_ASSETS
                .role_resumes
                .software_engineering
                .pdf
                .to_string(),
            text_href: SITE_ASSETS
                .role_resumes
                .software_engineering
                .text
                .to_string(),
            summary: s(
                "Integrated M.Tech CSE student (expected 2029) and IGNICT AI/ML & software development intern building Python/TypeScript APIs, PostgreSQL systems, and LLM-assisted applications. Experience with agent tool calling, grounded retrieval, MCP protocol evaluation, business-data workflows, and tested full-stack web delivery.",
            ),
            skills: vec![
                RoleResumeSkillGroup {
                    label: s("Programming & fundamentals"),
                    items: s(
                        "Python, TypeScript, JavaScript, SQL, Java; object-oriented programming, data structures and algorithms",
                    ),
                },
                RoleResumeSkillGroup {
                    label: s("AI agents & automation"),
                    items: s(
                        "Claude/Groq APIs, LLM prompting, typed tool calling, structured outputs, grounded retrieval/RAG, context memory, MCP integration testing",
                    ),
                },
                RoleResumeSkillGroup {
                    label: s("Backend & data"),
                    items: s(
                        "FastAPI, Node.js/Fastify, REST APIs, PostgreSQL, Prisma, SQLAlchemy, pgvector, pandas, embeddings, WebSockets",
                    ),
                },
                RoleResumeSkillGroup {
                    label: s("Frontend, testing & tools"),
                    items: s(
                        "React, Angular, HTML/CSS, Docker, Pytest, Playwright, Git/GitHub, Vercel",
                    ),
                },
            ],
            experience: vec![RoleResumeExperience {
                organization: s("IGNICT"),
                role: s("AI/ML & Software Development Intern"),
                period: s("Aug 2026 - Present"),
                bullets: vec![
                    s(
                        "Built applicant-to-opportunity semantic retrieval and profile-aware ranking with Python, sentence-transformers and PostgreSQL/pgvector; measured NDCG@3, MRR and Precision@1 of 1.0 on 32 documented deterministic test cases.",
                    ),
                    s(
                        "Contributed to Interniate backend migration: Fastify REST APIs, Prisma/PostgreSQL data models, Docker configuration and ATS/resume-intelligence integration, with automated validation.",
                    ),
                ],
            }],
            projects: vec![
                RoleResumeProject {
                    name: s("Football Intelligence OS"),
                    focus: s("LLM Agent & Tool Integration"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Built a grounded AI copilot with typed, permission-checked tool calling, document retrieval, evidence provenance and numeric-claim validation; developed a 12-case live Groq evaluation harness identifying schema, tool-selection and grounding failures.",
                    )],
                },
                RoleResumeProject {
                    name: s("Sentinel AI"),
                    focus: s("Compliance Automation Copilot"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Implemented database-grounded compliance Q&A using structured context, NVIDIA NIM prompt integration, source/ID validation and deterministic fallback logic; tested provider failure cases with mocks.",
                    )],
                },
                RoleResumeProject {
                    name: s("VyaparPulse"),
                    focus: s("Financial Intelligence & Workflow Automation"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Integrated ML revenue forecasting and voice-driven transaction entry across frontend/backend workflows for micro-business finance; team reached the Smart India Hackathon 2026 final round.",
                    )],
                },
                RoleResumeProject {
                    name: s("RaceMind AI"),
                    focus: s("Context-Aware AI Assistant"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Built FastAPI/PostgreSQL telemetry services and Gemini-backed contextual Q&A with bounded session memory; separated LLM guidance from deterministic strategy logic.",
                    )],
                },
                RoleResumeProject {
                    name: s("RailConnect"),
                    focus: s("Deployed Angular Web Application"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Developed and publicly deployed a multilingual railway-reservation demo on Vercel; validated user workflows with automated browser tests.",
                    )],
                },
                RoleResumeProject {
                    name: s("FortyGuard"),
                    focus: s("MCP & API Technical Evaluation"),
                    year: s("2026"),
                    bullets: vec![s(
                        "Tested a third-party MCP server with live authenticated Claude Code tool calls; verified tool schemas, REST consistency and validation behavior, documenting reproducible contract issues.",
                    )],
                },
            ],
            education: edu,
        },
    ]
});

pub const ROLE_RESUME_IDS: [RoleResumeId; 2] =
    [RoleResumeId::AiMl, RoleResumeId::SoftwareEngineering];

pub fn resolve_role_resume_id(raw: Option<&str>) -> Option<RoleResumeId> {
    let trimmed = raw?.trim().to_lowercase();
    match trimmed.as_str() {
        "ai-ml" | "aiml" | "ml" => Some(RoleResumeId::AiMl),
        "software-engineering" | "software" | "swe" => Some(RoleResumeId::SoftwareEngineering),
        _ => None,
    }
}

pub fn order_role_resumes(focused_id: Option<RoleResumeId>) -> Vec<RoleResume> {
    match focused_id {
        Some(id) => {
            let mut ordered = Vec::with_capacity(ROLE_RESUMES.len());
            if let Some(focused) = ROLE_RESUMES.iter().find(|r| r.id == id) {
                ordered.push(focused.clone());
            }
            for r in ROLE_RESUMES.iter() {
                if r.id != id {
                    ordered.push(r.clone());
                }
            }
            ordered
        }
        None => ROLE_RESUMES.clone(),
    }
}

pub fn get_role_resume(id: &str) -> Option<&'static RoleResume> {
    ROLE_RESUMES.iter().find(|r| r.id.as_str() == id)
}
