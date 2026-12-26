use frontier_data::{
    EDUCATION, FULL_RESUME, HIRING_FACTS, PROJECTS, ProjectDomain, ROLE_RESUMES, RoleResume,
    SITE_IDENTITY_DATA, SITE_URLS,
};
use indexmap::IndexSet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechFrequency {
    pub name: String,
    pub systems: usize,
}

fn domain_label(domain: ProjectDomain) -> &'static str {
    match domain {
        ProjectDomain::Motorsport => "Motorsport software",
        ProjectDomain::Simulation => "Numerical simulation",
        ProjectDomain::AiMl => "Applied AI/ML",
        ProjectDomain::Game => "Simulation games",
        ProjectDomain::Data => "Real-time data pipelines",
    }
}

fn hiring_fact(label: &str) -> Option<&'static str> {
    HIRING_FACTS
        .iter()
        .find(|fact| fact.label == label)
        .map(|fact| fact.value.as_str())
}

fn pad(label: &str) -> String {
    format!("{:<17}", format!("{label}:"))
}

pub fn affiliation_line() -> String {
    format!("{} ({})", EDUCATION.institution, EDUCATION.program)
}

pub fn technology_frequency() -> Vec<TechFrequency> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for project in PROJECTS.iter() {
        for tech in &project.technologies {
            *counts.entry(tech.clone()).or_insert(0) += 1;
        }
    }
    let mut ranked: Vec<TechFrequency> = counts
        .into_iter()
        .map(|(name, systems)| TechFrequency { name, systems })
        .collect();
    ranked.sort_by(|a, b| {
        b.systems.cmp(&a.systems).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
                .then_with(|| b.name.cmp(&a.name))
        })
    });
    ranked
}

pub fn domain_line() -> String {
    let mut seen: IndexSet<&'static str> = IndexSet::new();
    for project in PROJECTS.iter() {
        for domain in &project.domains {
            seen.insert(domain_label(*domain));
        }
    }
    seen.into_iter().collect::<Vec<_>>().join(" · ")
}

pub fn resume_brief_lines() -> Vec<String> {
    let stack = technology_frequency()
        .into_iter()
        .take(8)
        .map(|entry| entry.name)
        .collect::<Vec<_>>()
        .join(", ");

    vec![
        format!(
            "==================== {} — RESUME BRIEF ====================",
            SITE_IDENTITY_DATA.name
        ),
        format!("{}{}", pad("EDUCATION"), affiliation_line()),
        format!(
            "{}{}",
            pad("EXPERIENCE"),
            SITE_IDENTITY_DATA.primary_role.join(" · ")
        ),
        format!("{}{}", pad("DOMAINS"), domain_line()),
        format!("{}{}", pad("STACK"), stack),
        format!(
            "{}{} case studies documented on this site",
            pad("SYSTEMS"),
            PROJECTS.len()
        ),
        String::new(),
        "DOWNLOAD THE FULL RESUME:".to_string(),
        format!("  {}", SITE_URLS.resume),
        "  Plain text (ATS friendly): /resume.txt".to_string(),
        "=======================================================================".to_string(),
    ]
}

pub fn contact_lines() -> Vec<String> {
    vec![
        "---------------- DIRECT COMMUNICATION CHANNELS ----------------".to_string(),
        format!("{}{}", pad("EMAIL"), SITE_IDENTITY_DATA.social.email),
        format!("{}{}", pad("GITHUB"), SITE_IDENTITY_DATA.social.github),
        format!("{}{}", pad("LINKEDIN"), SITE_IDENTITY_DATA.social.linkedin),
        format!(
            "{}{}",
            pad("LOCATION"),
            hiring_fact("Based in").unwrap_or("—")
        ),
        format!(
            "{}Available for interviews and technical discussions within 24 hours.",
            pad("RESPONSE")
        ),
        "----------------------------------------------------------------".to_string(),
    ]
}

pub fn whoami_lines() -> Vec<String> {
    vec![
        format!("{}{}", pad("CANDIDATE"), SITE_IDENTITY_DATA.name),
        format!(
            "{}{}",
            pad("SPECIALIZATION"),
            SITE_IDENTITY_DATA.primary_role.join(" · ")
        ),
        format!(
            "{}{}",
            pad("LOCATION"),
            hiring_fact("Based in").unwrap_or("—")
        ),
        format!("{}{}", pad("AFFILIATION"), affiliation_line()),
        format!("{}{}", pad("PORTFOLIO"), SITE_URLS.production_origin),
        format!("{}{}", pad("GITHUB"), SITE_IDENTITY_DATA.social.github),
        format!(
            "{}{}",
            pad("AVAILABILITY"),
            hiring_fact("Notice period")
                .or_else(|| hiring_fact("Availability"))
                .unwrap_or("—")
        ),
    ]
}

fn contact_header_line() -> String {
    [
        "Trichy, Tamil Nadu, India".to_string(),
        "+91 9500980297".to_string(),
        SITE_IDENTITY_DATA.social.email.to_string(),
        SITE_IDENTITY_DATA.social.github.replace("https://", ""),
        SITE_URLS.production_origin.replace("https://", ""),
        SITE_IDENTITY_DATA
            .social
            .linkedin
            .replace("https://www.", ""),
    ]
    .join(" | ")
}

fn normalize_headline_pipes(headline: &str) -> String {
    headline
        .split('|')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("  |  ")
}

pub fn build_resume_text() -> String {
    let resume = &FULL_RESUME;
    let mut lines = vec![
        SITE_IDENTITY_DATA.name.to_string(),
        normalize_headline_pipes(&resume.headline),
        contact_header_line(),
        String::new(),
        "PROFESSIONAL SUMMARY".to_string(),
        resume.summary.to_string(),
        String::new(),
        "TECHNICAL SKILLS".to_string(),
    ];
    for group in &resume.skills {
        lines.push(format!("{}: {}", group.label, group.items));
    }
    lines.push(String::new());
    lines.push("EXPERIENCE".to_string());
    for role in &resume.experience {
        lines.push(format!(
            "{} - {} ({})",
            role.organization, role.role, role.period
        ));
        for bullet in &role.bullets {
            lines.push(format!("- {bullet}"));
        }
        lines.push(String::new());
    }
    lines.push("SELECTED ENGINEERING PROJECTS".to_string());
    for project in &resume.projects {
        lines.push(format!(
            "{} | {} ({})",
            project.name, project.focus, project.year
        ));
        for bullet in &project.bullets {
            lines.push(format!("- {bullet}"));
        }
        lines.push(String::new());
    }
    lines.push("EDUCATION & LEADERSHIP".to_string());
    lines.push(format!(
        "{} | {} | {}",
        resume.education.institution, resume.education.program, resume.education.period
    ));
    lines.push(resume.education.leadership.to_string());
    lines.push(String::new());
    lines.push(format!("Portfolio: {}", SITE_URLS.production_origin));
    lines.push(format!("PDF resume: {}", SITE_URLS.resume));
    lines.push(format!(
        "Role-targeted PDFs: {}/recruiter",
        SITE_URLS.production_origin
    ));
    lines.push(String::new());
    lines.join("\n")
}

pub fn build_role_resume_text(resume: &RoleResume) -> String {
    let mut lines = vec![
        SITE_IDENTITY_DATA.name.to_string(),
        normalize_headline_pipes(&resume.headline),
        contact_header_line(),
        String::new(),
        "PROFESSIONAL SUMMARY".to_string(),
        resume.summary.to_string(),
        String::new(),
        "TECHNICAL SKILLS".to_string(),
    ];
    for group in &resume.skills {
        lines.push(format!("{}: {}", group.label, group.items));
    }
    lines.push(String::new());
    lines.push("EXPERIENCE".to_string());
    for role in &resume.experience {
        lines.push(format!(
            "{} - {} ({})",
            role.organization, role.role, role.period
        ));
        for bullet in &role.bullets {
            lines.push(format!("- {bullet}"));
        }
        lines.push(String::new());
    }
    let heading = if resume.id.as_str() == "ai-ml" {
        "SELECTED AI/ML PROJECTS"
    } else {
        "SELECTED ENGINEERING PROJECTS"
    };
    lines.push(heading.to_string());
    for project in &resume.projects {
        lines.push(format!(
            "{} | {} ({})",
            project.name, project.focus, project.year
        ));
        for bullet in &project.bullets {
            lines.push(format!("- {bullet}"));
        }
        lines.push(String::new());
    }
    lines.push("EDUCATION & LEADERSHIP".to_string());
    lines.push(format!(
        "{} | {} | {}",
        resume.education.institution, resume.education.program, resume.education.period
    ));
    lines.push(resume.education.leadership.to_string());
    lines.push(String::new());
    lines.join("\n")
}

pub fn role_resume_texts() -> BTreeMap<&'static str, String> {
    ROLE_RESUMES
        .iter()
        .map(|resume| (resume.id.as_str(), build_role_resume_text(resume)))
        .collect()
}
