use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::facilities::{FACILITIES, FacilityLocation};
use crate::projects::{PROJECTS, Project};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentProblem {
    pub project: String,
    pub field: String,
    pub message: String,
}

/// Validates a slice of projects and facilities against the portfolio's
/// canonical content integrity rules (ported from `lib/validateContent.ts`).
pub fn validate_content_against(
    projects: &[Project],
    facilities: &[FacilityLocation],
) -> Vec<ContentProblem> {
    let mut problems = Vec::new();
    let mut seen_slugs = HashSet::new();
    let mut seen_ids = HashSet::new();

    for project in projects {
        let mut fail = |field: &str, message: String| {
            problems.push(ContentProblem {
                project: project.slug.clone(),
                field: field.to_string(),
                message,
            });
        };

        if !seen_slugs.insert(project.slug.as_str()) {
            fail(
                "slug",
                format!("Duplicate project slug \"{}\"", project.slug),
            );
        }
        if !seen_ids.insert(project.id.as_str()) {
            fail("id", format!("Duplicate project id \"{}\"", project.id));
        }
        if project.title.trim().is_empty() {
            fail("title", "Missing title".to_string());
        }
        if project.domains.is_empty() {
            fail(
                "domains",
                "Project belongs to no engineering domain".to_string(),
            );
        }
        if project.description.trim().is_empty() {
            fail("description", "Missing description".to_string());
        }
        if project.limitations.trim().is_empty() {
            fail("limitations", "Missing limitations section".to_string());
        }
        if project.next_iteration.trim().is_empty() {
            fail("nextIteration", "Missing next iteration".to_string());
        }
        if project.technologies.is_empty() {
            fail("technologies", "No technologies listed".to_string());
        }

        if let Some(metrics) = &project.metrics {
            for metric in metrics {
                if metric.is_verified == Some(true) && metric.evidence.is_none() {
                    fail(
                        "metrics",
                        format!(
                            "Metric \"{}\" is marked verified but declares no evidence level",
                            metric.label
                        ),
                    );
                }
            }
        }

        for (key, url_opt) in [
            ("repository", project.links.repository.as_deref()),
            ("demo", project.links.demo.as_deref()),
            ("documentation", project.links.documentation.as_deref()),
        ] {
            if let Some(url) = url_opt
                && !url.starts_with("https://")
            {
                fail(
                    &format!("links.{key}"),
                    format!("Link is not an absolute https URL: {url}"),
                );
            }
        }
    }

    let slugs: HashSet<&str> = projects.iter().map(|p| p.slug.as_str()).collect();
    for facility in facilities {
        if let Some(ref slug) = facility.project_slug
            && !slugs.contains(slug.as_str())
        {
            problems.push(ContentProblem {
                project: facility.id.clone(),
                field: "projectSlug".to_string(),
                message: format!(
                    "Facility \"{}\" points at unknown project \"{}\"",
                    facility.id, slug
                ),
            });
        }
    }

    problems
}

pub fn validate_content() -> Vec<ContentProblem> {
    validate_content_against(&PROJECTS, &FACILITIES)
}
