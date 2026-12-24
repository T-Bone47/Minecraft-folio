use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::experience::EDUCATION;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiringFact {
    pub label: String,
    pub value: String,
}

pub static HIRING_FACTS: LazyLock<Vec<HiringFact>> = LazyLock::new(|| {
    let raw: Vec<(&str, Option<&str>)> = vec![
        ("Availability", Some("Open to AI/ML & SWE internships")),
        ("Based in", Some("Trichy, Tamil Nadu, India")),
        ("Time zone", Some("IST (UTC+05:30)")),
        ("Programme", Some(EDUCATION.program.as_str())),
        ("Institution", Some(EDUCATION.institution.as_str())),
        (
            "Expected graduation",
            Some(EDUCATION.period.as_deref().unwrap_or("Expected 2029")),
        ),
        (
            "Work authorization",
            Some(
                "Indian citizen — authorised to work in India; visa sponsorship required elsewhere",
            ),
        ),
        ("Notice period", Some("None — available immediately")),
        ("Open to", Some("Relocation within India")),
        ("Earliest start", Some("Immediately")),
    ];

    raw.into_iter()
        .filter_map(|(label, value)| {
            value.map(|v| HiringFact {
                label: label.to_string(),
                value: v.to_string(),
            })
        })
        .collect()
});
