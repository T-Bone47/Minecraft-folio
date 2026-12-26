use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::project_evidence::{PROJECT_EVIDENCE, ProjectEvidence};
use crate::projects::{PROJECTS, Project};

pub const EXHIBIT_LEVELS: [&str; 3] = ["Understand", "Experience", "Deep dive"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectExhibit {
    pub id: String,
    pub evidence: ProjectEvidence,
    pub project: Project,
    pub levels: Vec<String>,
}

pub static PROJECT_EXHIBITS: LazyLock<Vec<ProjectExhibit>> = LazyLock::new(|| {
    PROJECT_EVIDENCE
        .iter()
        .filter_map(|e| {
            let project = PROJECTS.iter().find(|p| p.slug == e.id)?.clone();
            Some(ProjectExhibit {
                id: e.id.clone(),
                evidence: e.clone(),
                project,
                levels: EXHIBIT_LEVELS.iter().map(|s| (*s).to_string()).collect(),
            })
        })
        .collect()
});
