use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::sync::LazyLock;

use crate::{CANONICAL_FACILITY_COUNT, CANONICAL_SYSTEM_COUNT};

pub const PRODUCTION_ORIGIN: &str = "https://asish-engineering-world.vercel.app";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteCounts {
    pub facilities: usize,
    pub systems: usize,
}

pub const SITE_COUNTS: SiteCounts = SiteCounts {
    facilities: CANONICAL_FACILITY_COUNT,
    systems: CANONICAL_SYSTEM_COUNT,
};

const NUMBER_WORDS: [&str; 11] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

/// Renders a count as a word ("seven") for copy that reads as prose.
pub fn count_word(value: usize, capitalize: bool) -> String {
    let word = NUMBER_WORDS
        .get(value)
        .map(|s| (*s).to_string())
        .unwrap_or_else(|| value.to_string());
    if capitalize {
        let mut chars = word.chars();
        match chars.next() {
            Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
            None => word,
        }
    } else {
        word
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResumeAsset {
    pub pdf: Cow<'static, str>,
    pub text: Cow<'static, str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleResumeAssets {
    pub ai_ml: RoleResumeAsset,
    pub software_engineering: RoleResumeAsset,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteAssets {
    pub resume_pdf: Cow<'static, str>,
    pub summary_pdf: Cow<'static, str>,
    pub role_resumes: RoleResumeAssets,
}

pub const SITE_ASSETS: SiteAssets = SiteAssets {
    resume_pdf: Cow::Borrowed("/Asish_Oliver_M_Resume.pdf"),
    summary_pdf: Cow::Borrowed("/Asish_Oliver_M_Recruiter_Summary.pdf"),
    role_resumes: RoleResumeAssets {
        ai_ml: RoleResumeAsset {
            pdf: Cow::Borrowed("/Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf"),
            text: Cow::Borrowed("/resume/ai-ml.txt"),
        },
        software_engineering: RoleResumeAsset {
            pdf: Cow::Borrowed(
                "/Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
            ),
            text: Cow::Borrowed("/resume/software-engineering.txt"),
        },
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteUrls {
    pub production_origin: Cow<'static, str>,
    pub resume: Cow<'static, str>,
}

pub const SITE_URLS: SiteUrls = SiteUrls {
    production_origin: Cow::Borrowed(PRODUCTION_ORIGIN),
    resume: Cow::Borrowed("https://asish-engineering-world.vercel.app/Asish_Oliver_M_Resume.pdf"),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoleTier {
    #[serde(rename = "PRIMARY")]
    Primary,
    #[serde(rename = "SECOND")]
    Second,
    #[serde(rename = "THIRD")]
    Third,
    #[serde(rename = "DOMAIN EDGE")]
    DomainEdge,
    #[serde(rename = "EXPLORATORY")]
    Exploratory,
}

impl RoleTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Primary => "PRIMARY",
            Self::Second => "SECOND",
            Self::Third => "THIRD",
            Self::DomainEdge => "DOMAIN EDGE",
            Self::Exploratory => "EXPLORATORY",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorityRole {
    pub id: String,
    pub label: String,
    pub tier: RoleTier,
    pub note: String,
    pub resume_id: Option<String>,
    pub href: Option<String>,
}

pub static ROLE_PRIORITY: LazyLock<Vec<PriorityRole>> = LazyLock::new(|| {
    vec![
        PriorityRole {
            id: "ai-ml".to_string(),
            label: "AI / ML ENGINEER".to_string(),
            tier: RoleTier::Primary,
            note: "Embedding retrieval and profile-aware ranking with sentence-transformers and pgvector. NDCG@3, MRR and Precision@1 of 1.0 on 32 documented test cases.".to_string(),
            resume_id: Some("ai-ml".to_string()),
            href: None,
        },
        PriorityRole {
            id: "software-engineering".to_string(),
            label: "SOFTWARE ENGINEER".to_string(),
            tier: RoleTier::Second,
            note: "Fastify and Prisma APIs, PostgreSQL models, Docker configuration and automated validation in the Interniate backend migration.".to_string(),
            resume_id: Some("software-engineering".to_string()),
            href: None,
        },
        PriorityRole {
            id: "full-stack".to_string(),
            label: "FULL STACK DEVELOPER".to_string(),
            tier: RoleTier::Third,
            note: "React and Angular front ends over FastAPI and Fastify back ends. RailConnect is deployed on Vercel and tested with a browser suite.".to_string(),
            resume_id: None,
            href: None,
        },
        PriorityRole {
            id: "motorsport".to_string(),
            label: "MOTORSPORT SOFTWARE".to_string(),
            tier: RoleTier::DomainEdge,
            note: "Telemetry ingestion, numerical lap simulation and strategy logic. This domain separates the other roles from a general software profile.".to_string(),
            resume_id: None,
            href: Some("/work".to_string()),
        },
        PriorityRole {
            id: "game-development".to_string(),
            label: "GAME DEVELOPMENT".to_string(),
            tier: RoleTier::Exploratory,
            note: "Unity and C# work in progress. The F1 Race Manager simulation core is not finished, so this stays last.".to_string(),
            resume_id: None,
            href: Some("/work/f1-race-manager".to_string()),
        },
    ]
});

pub static PRIMARY_ROLE: LazyLock<Vec<String>> = LazyLock::new(|| {
    ROLE_PRIORITY
        .iter()
        .filter(|r| matches!(r.tier, RoleTier::Primary | RoleTier::Second))
        .map(|r| r.label.clone())
        .collect()
});

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteSocial {
    pub email: String,
    pub github: String,
    pub linkedin: String,
    pub resume_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteIdentityData {
    pub name: String,
    pub product_name: String,
    pub primary_role: Vec<String>,
    pub supporting_statement: String,
    pub social: SiteSocial,
}

pub static SITE_IDENTITY_DATA: LazyLock<SiteIdentityData> = LazyLock::new(|| SiteIdentityData {
    name: "ASISH OLIVER M".to_string(),
    product_name: "ASISH: THE ENGINEERING FRONTIER".to_string(),
    primary_role: PRIMARY_ROLE.clone(),
    supporting_statement:
        "Building software, simulation, telemetry and intelligent systems for engineering problems."
            .to_string(),
    social: SiteSocial {
        email: "dreamteamoliver@gmail.com".to_string(),
        github: "https://github.com/T-Bone47".to_string(),
        linkedin: "https://www.linkedin.com/in/asish-oliver-56b454324".to_string(),
        resume_url: SITE_URLS.resume.to_string(),
    },
});

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeoData {
    pub title: String,
    pub description: String,
    pub keywords: Vec<String>,
}

pub static SEO: LazyLock<SeoData> = LazyLock::new(|| {
    SeoData {
    title: "ASISH OLIVER M — AI/ML Engineer & Software Engineer".to_string(),
    description: "Portfolio of Asish Oliver M — AI/ML and software engineering, with motorsport as the domain edge. Embedding retrieval, applied machine learning, Python and TypeScript APIs, and real-time telemetry.".to_string(),
    keywords: vec![
        "Asish Oliver M".to_string(),
        "AI/ML Engineer".to_string(),
        "Software Engineer".to_string(),
        "Full Stack Developer".to_string(),
        "F1 Telemetry".to_string(),
        "Lap Time Simulation".to_string(),
        "RaceMind-AI".to_string(),
        "Vehicle Dynamics".to_string(),
        "Voxel Engineering World".to_string(),
        "Three.js Portfolio".to_string(),
    ],
}
});
