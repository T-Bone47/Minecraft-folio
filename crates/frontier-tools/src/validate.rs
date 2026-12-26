use frontier_data::handoff_data::{
    HandoffContentProblem, HandoffRegistryHealth, get_handoff_registry_health,
    validate_handoff_content,
};
use frontier_data::{ContentProblem, validate_content};

#[derive(Debug, Clone)]
pub struct ValidationSummary {
    pub content_problems: Vec<ContentProblem>,
    pub handoff_problems: Vec<HandoffContentProblem>,
    pub handoff_health: HandoffRegistryHealth,
}

impl ValidationSummary {
    pub fn is_ok(&self) -> bool {
        self.content_problems.is_empty() && self.handoff_problems.is_empty()
    }
}

pub fn run_all_validations() -> ValidationSummary {
    ValidationSummary {
        content_problems: validate_content(),
        handoff_problems: validate_handoff_content(),
        handoff_health: get_handoff_registry_health(),
    }
}
