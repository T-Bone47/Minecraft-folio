use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SystemStatusLevel {
    Online,
    Ready,
    Standby,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemAvailability {
    pub system: String,
    pub status: SystemStatusLevel,
    pub bars: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileExperience {
    pub title: String,
    pub company: String,
    pub period: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileLocation {
    pub city: String,
    pub state: String,
    pub country: String,
    pub display: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileEducation {
    pub institution: String,
    pub degree: String,
    pub specialization: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileLinks {
    pub github: String,
    pub linkedin: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileAvatar {
    pub src: String,
    pub alt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileMetadata {
    pub discipline: String,
    pub world: String,
    pub year: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileData {
    pub name: String,
    pub roles: Vec<String>,
    pub statement: String,
    pub location: ProfileLocation,
    pub education: ProfileEducation,
    pub focus_areas: Vec<String>,
    pub experience: Vec<ProfileExperience>,
    pub links: ProfileLinks,
    pub system_status: Vec<SystemAvailability>,
    pub avatar: ProfileAvatar,
    pub metadata: ProfileMetadata,
}

pub static PROFILE_DATA: LazyLock<ProfileData> = LazyLock::new(|| {
    ProfileData {
    name: "ASISH OLIVER M".to_string(),
    roles: vec![
        "AI / ML ENGINEER".to_string(),
        "SOFTWARE ENGINEER".to_string(),
        "FULL STACK DEVELOPER".to_string(),
        "MOTORSPORT SOFTWARE".to_string(),
    ],
    statement:
        "Building software, simulation, telemetry and intelligent systems for engineering problems."
            .to_string(),
    location: ProfileLocation {
        city: "Trichy".to_string(),
        state: "Tamil Nadu".to_string(),
        country: "India".to_string(),
        display: "TRICHY · TAMIL NADU · INDIA".to_string(),
    },
    education: ProfileEducation {
        institution: "VIT-AP UNIVERSITY".to_string(),
        degree: "INTEGRATED M.TECH (EXPECTED 2029)".to_string(),
        specialization: "COMPUTER SCIENCE & ENGINEERING (CORE)".to_string(),
    },
    focus_areas: vec![
        "MOTORSPORT SOFTWARE".to_string(),
        "TELEMETRY".to_string(),
        "SIMULATION".to_string(),
        "AI / ML".to_string(),
        "RACE ENGINEERING".to_string(),
        "INTELLIGENT SYSTEMS".to_string(),
    ],
    experience: vec![ProfileExperience {
        title: "AI/ML & Software Development Intern".to_string(),
        company: "IGNICT".to_string(),
        period: "Aug 2026 — Present".to_string(),
        description: "Embedding-based semantic retrieval with PostgreSQL/pgvector, deterministic ranking evaluation, and Fastify/Prisma REST APIs.".to_string(),
    }],
    links: ProfileLinks {
        github: "https://github.com/T-Bone47".to_string(),
        linkedin: "https://www.linkedin.com/in/asish-oliver-56b454324".to_string(),
        email: "dreamteamoliver@gmail.com".to_string(),
    },
    system_status: vec![
        SystemAvailability {
            system: "SOFTWARE".to_string(),
            status: SystemStatusLevel::Ready,
            bars: 10,
        },
        SystemAvailability {
            system: "SIMULATION".to_string(),
            status: SystemStatusLevel::Ready,
            bars: 10,
        },
        SystemAvailability {
            system: "TELEMETRY".to_string(),
            status: SystemStatusLevel::Ready,
            bars: 10,
        },
        SystemAvailability {
            system: "AI / ML".to_string(),
            status: SystemStatusLevel::Ready,
            bars: 10,
        },
    ],
    avatar: ProfileAvatar {
        src: "/world/avatar/asish-race-engineer-portrait.png".to_string(),
        alt: "ASISH Chrome Era race engineer with silver jacket, red trim and headset".to_string(),
    },
    metadata: ProfileMetadata {
        discipline: "AI / ML · SOFTWARE ENGINEERING".to_string(),
        world: "ENGINEERING WORLD".to_string(),
        year: "2026".to_string(),
    },
}
});
