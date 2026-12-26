use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::full_resume::FULL_RESUME;
use crate::hiring::HIRING_FACTS;
use crate::projects::PROJECTS;
use crate::role_resumes::{ROLE_RESUMES, RoleResumeEducation, RoleResumeSkillGroup};
use crate::site::{PriorityRole, ROLE_PRIORITY, SITE_ASSETS, SITE_IDENTITY_DATA, SITE_URLS};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryProject {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub year: String,
    pub tagline: String,
    pub summary: String,
    pub stack: Vec<String>,
    pub repository: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryContact {
    pub location: String,
    pub timezone: String,
    pub phone: String,
    pub email: String,
    pub github: String,
    pub linkedin: String,
    pub portfolio: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiringSnapshotItem {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryExperience {
    pub organization: String,
    pub role: String,
    pub period: String,
    pub bullets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecruiterSummaryData {
    pub name: String,
    pub headline: String,
    pub domain_edge: String,
    pub summary_pdf_href: String,
    pub summary_pdf_file_name: String,
    pub contact: SummaryContact,
    pub hiring_snapshot: Vec<HiringSnapshotItem>,
    pub roles: Vec<PriorityRole>,
    pub experience: SummaryExperience,
    pub skills: Vec<RoleResumeSkillGroup>,
    pub top_projects: Vec<SummaryProject>,
    pub education: RoleResumeEducation,
}

fn fact_value(label: &str) -> String {
    HIRING_FACTS
        .iter()
        .find(|f| f.label == label)
        .map(|f| f.value.clone())
        .unwrap_or_default()
}

pub static RECRUITER_SUMMARY: LazyLock<RecruiterSummaryData> = LazyLock::new(|| {
    let ai_ml_resume = &ROLE_RESUMES[0];
    let software_resume = &ROLE_RESUMES[1];
    let based_in = fact_value("Based in");
    let tz = fact_value("Time zone");
    let open_to = fact_value("Open to");

    let snapshot_candidates = [
        ("Availability", fact_value("Availability")),
        ("Notice period", fact_value("Notice period")),
        ("Work authorization", fact_value("Work authorization")),
        (
            "Location / Relocation",
            format!("{based_in} · {tz} · {open_to}"),
        ),
    ];

    RecruiterSummaryData {
        name: SITE_IDENTITY_DATA.name.clone(),
        headline: "AI / ML ENGINEER · SOFTWARE ENGINEER · FULL STACK DEVELOPER".to_string(),
        domain_edge: "Domain edge: Motorsport telemetry & numerical vehicle simulation".to_string(),
        summary_pdf_href: SITE_ASSETS.summary_pdf.to_string(),
        summary_pdf_file_name: SITE_ASSETS.summary_pdf.trim_start_matches('/').to_string(),
        contact: SummaryContact {
            location: if based_in.is_empty() {
                "Trichy, Tamil Nadu, India".to_string()
            } else {
                based_in
            },
            timezone: if tz.is_empty() {
                "IST (UTC+05:30)".to_string()
            } else {
                tz
            },
            phone: "+91 9500980297".to_string(),
            email: SITE_IDENTITY_DATA.social.email.clone(),
            github: SITE_IDENTITY_DATA.social.github.clone(),
            linkedin: SITE_IDENTITY_DATA.social.linkedin.clone(),
            portfolio: SITE_URLS.production_origin.to_string(),
        },
        hiring_snapshot: snapshot_candidates
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(label, value)| HiringSnapshotItem {
                label: label.to_string(),
                value,
            })
            .collect(),
        roles: ROLE_PRIORITY.clone(),
        experience: SummaryExperience {
            organization: ai_ml_resume.experience[0].organization.clone(),
            role: ai_ml_resume.experience[0].role.clone(),
            period: ai_ml_resume.experience[0].period.clone(),
            bullets: vec![
                ai_ml_resume.experience[0].bullets[0].clone(),
                ai_ml_resume.experience[0].bullets[1].clone(),
                software_resume.experience[0].bullets[1].clone(),
            ],
        },
        skills: FULL_RESUME.skills.clone(),
        top_projects: PROJECTS
            .iter()
            .take(3)
            .map(|project| SummaryProject {
                id: project.id.clone(),
                slug: project.slug.clone(),
                title: project.title.clone(),
                year: project.year.clone(),
                tagline: project.tagline.clone(),
                summary: project
                    .evidence_review
                    .as_ref()
                    .map(|r| r.summary.clone())
                    .unwrap_or_else(|| project.description.clone()),
                stack: project.technologies.iter().take(6).cloned().collect(),
                repository: project.links.repository.clone(),
            })
            .collect(),
        education: FULL_RESUME.education.clone(),
    }
});
