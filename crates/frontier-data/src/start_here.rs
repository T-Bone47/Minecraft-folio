use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::site::{SITE_COUNTS, count_word};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartHereLink {
    pub href: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartHereStep {
    pub budget: String,
    pub title: String,
    pub body: String,
    pub links: Vec<StartHereLink>,
}

fn s(v: &str) -> String {
    v.to_string()
}

pub static START_HERE_PATH: LazyLock<Vec<StartHereStep>> = LazyLock::new(|| {
    vec![
        StartHereStep {
            budget: s("30 SECONDS"),
            title: s("The role order and the proof"),
            body: s(
                "Read the role priority below, then the top three systems. Take the resume for the role you are hiring for, or the 2-page packet.",
            ),
            links: vec![
                StartHereLink {
                    href: s("/recruiter#role-resumes"),
                    label: s("RESUMES"),
                },
                StartHereLink {
                    href: s("/dossier"),
                    label: s("2-PAGE PDF DOSSIER"),
                },
            ],
        },
        StartHereStep {
            budget: s("2 MINUTES"),
            title: s("One case study that matches the role"),
            body: s(
                "AI/ML roles: open RaceMind-AI. Software engineering roles: open Live F1 Intelligence. Each page states the problem, the design and the measured result.",
            ),
            links: vec![
                StartHereLink {
                    href: s("/work/racemind-ai"),
                    label: s("RACEMIND-AI"),
                },
                StartHereLink {
                    href: s("/work/live-f1-intelligence"),
                    label: s("LIVE F1 INTELLIGENCE"),
                },
            ],
        },
        StartHereStep {
            budget: s("10 MINUTES"),
            title: s("Range and claim checks"),
            body: format!(
                "All {} systems, the arena that challenges my claims, the 60-second proofcast and the work timeline.",
                count_word(SITE_COUNTS.systems, false)
            ),
            links: vec![
                StartHereLink {
                    href: s("/work"),
                    label: s("ALL SYSTEMS"),
                },
                StartHereLink {
                    href: s("/roleforge?tab=defense"),
                    label: s("CLAIM CHECKS"),
                },
                StartHereLink {
                    href: s("/proofcast"),
                    label: s("60-SECOND PROOFCAST"),
                },
                StartHereLink {
                    href: s("/experience"),
                    label: s("TIMELINE"),
                },
            ],
        },
    ]
});
