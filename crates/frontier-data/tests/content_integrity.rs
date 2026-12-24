use frontier_data::handoff_data::{
    get_handoff_registry_health, get_published_ownership_records, validate_handoff_content,
};
use frontier_data::silicon_data::{CANONICAL_CIRCUITS, evaluate_circuit};
use frontier_data::sourcecore_data::{pinned_digests, reference_vectors, sourcecore_fixtures};
use frontier_data::{
    CANONICAL_FACILITY_COUNT, CANONICAL_SYSTEM_COUNT, CHROME_ERA, EDUCATION, EXPERIENCE,
    FACILITIES, FULL_RESUME, HIRING_FACTS, PROFILE_DATA, PROJECT_EVIDENCE, PROJECT_EXHIBITS,
    PROJECTS, RECRUITER_SUMMARY, ROLE_RESUMES, SEO, SITE_ASSETS, SITE_COUNTS, SITE_IDENTITY,
    SITE_URLS, START_HERE_PATH, count_word, validate_content,
};

#[test]
fn validate_content_reports_zero_problems() {
    let problems = validate_content();
    assert!(
        problems.is_empty(),
        "Expected 0 content problems, got: {problems:#?}"
    );
}

#[test]
fn canonical_projects_and_facilities_match_spec() {
    assert_eq!(PROJECTS.len(), 9);
    assert_eq!(FACILITIES.len(), 7);
    assert_eq!(PROJECT_EVIDENCE.len(), 9);
    assert_eq!(PROJECT_EXHIBITS.len(), 9);

    let slugs: Vec<&str> = PROJECTS.iter().map(|p| p.slug.as_str()).collect();
    assert_eq!(
        slugs,
        vec![
            "live-f1-intelligence",
            "f1-lap-time-simulator",
            "racemind-ai",
            "f1-race-manager",
            "ea-fc-intelligence",
            "football-intelligence-os",
            "vyaparpulse",
            "saksham",
            "racewise",
        ]
    );

    assert_eq!(SITE_COUNTS.systems, 9);
    assert_eq!(SITE_COUNTS.facilities, 7);
    assert_eq!(CANONICAL_SYSTEM_COUNT, 9);
    assert_eq!(CANONICAL_FACILITY_COUNT, 7);
    assert_eq!(SITE_IDENTITY.systems_count, 9);
    assert_eq!(SITE_IDENTITY.facilities_count, 7);
    assert_eq!(count_word(SITE_COUNTS.systems, false), "nine");
    assert_eq!(count_word(SITE_COUNTS.facilities, true), "Seven");

    for project in PROJECTS.iter() {
        assert!(
            !project.limitations.trim().is_empty(),
            "Missing limitations on {}",
            project.slug
        );
        assert!(
            !project.next_iteration.trim().is_empty(),
            "Missing next_iteration on {}",
            project.slug
        );
        if let Some(ref repo) = project.links.repository {
            assert!(
                repo.starts_with("https://"),
                "Invalid repo URL on {}: {repo}",
                project.slug
            );
        }
        if let Some(ref doc) = project.links.documentation {
            assert!(
                doc.starts_with("https://"),
                "Invalid doc URL on {}: {doc}",
                project.slug
            );
        }
        if let Some(ref demo) = project.links.demo {
            assert!(
                demo.starts_with("https://"),
                "Invalid demo URL on {}: {demo}",
                project.slug
            );
        }
    }
}

#[test]
fn canonical_chrome_era_resumes_and_site_structs_deserialize_roundtrip() {
    assert_eq!(CHROME_ERA.red, "#D71D35");
    assert_eq!(ROLE_RESUMES.len(), 2);
    assert_eq!(EXPERIENCE.len(), 1);
    assert_eq!(EDUCATION.institution, "VIT-AP University");
    assert!(!HIRING_FACTS.is_empty());
    assert_eq!(PROFILE_DATA.name, "ASISH OLIVER M");
    assert_eq!(RECRUITER_SUMMARY.top_projects.len(), 3);
    assert_eq!(START_HERE_PATH.len(), 3);
    assert_eq!(SITE_ASSETS.resume_pdf, "/Asish_Oliver_M_Resume.pdf");
    assert_eq!(
        SITE_URLS.production_origin,
        "https://asish-engineering-world.vercel.app"
    );
    assert_eq!(SEO.keywords.len(), 10);
    assert_eq!(FULL_RESUME.experience.len(), 1);

    // Verify full Serialize + Deserialize roundtrip on canonical structs
    let era_json = serde_json::to_string(&CHROME_ERA).unwrap();
    let era_roundtrip: frontier_data::ChromeEra = serde_json::from_str(&era_json).unwrap();
    assert_eq!(era_roundtrip, CHROME_ERA);

    let proj_json = serde_json::to_string(&*PROJECTS).unwrap();
    let proj_roundtrip: Vec<frontier_data::Project> = serde_json::from_str(&proj_json).unwrap();
    assert_eq!(proj_roundtrip, *PROJECTS);

    let fac_json = serde_json::to_string(&*FACILITIES).unwrap();
    let fac_roundtrip: Vec<frontier_data::FacilityLocation> =
        serde_json::from_str(&fac_json).unwrap();
    assert_eq!(fac_roundtrip, *FACILITIES);

    let res_json = serde_json::to_string(&*ROLE_RESUMES).unwrap();
    let res_roundtrip: Vec<frontier_data::RoleResume> = serde_json::from_str(&res_json).unwrap();
    assert_eq!(res_roundtrip, *ROLE_RESUMES);
}

#[test]
fn handoff_integrity_reports_zero_problems_and_withholds_unapproved_claims() {
    let problems = validate_handoff_content();
    assert!(
        problems.is_empty(),
        "Expected 0 handoff problems, got: {problems:#?}"
    );
    let health = get_handoff_registry_health();
    assert_eq!(health.projects, 3);
    assert_eq!(health.ownership_published, 0);
    assert_eq!(health.ownership_withheld, 5);
    assert!(get_published_ownership_records().is_empty());
}

#[test]
fn silicon_circuits_match_deterministic_truth_tables() {
    assert_eq!(CANONICAL_CIRCUITS.len(), 4);
    for circuit in CANONICAL_CIRCUITS.iter() {
        for row in &circuit.truth_table {
            let eval = evaluate_circuit(&circuit.id, &row.inputs)
                .expect("canonical circuit evaluation must succeed");
            for (k, expected) in &row.outputs {
                assert_eq!(
                    eval.outputs.get(k),
                    Some(expected),
                    "Circuit {} truth table mismatch for output {}",
                    circuit.id,
                    k
                );
            }
        }
    }
}

#[test]
fn sourcecore_embedded_json_deserializes_cleanly() {
    let digests = pinned_digests();
    assert_eq!(digests.len(), 3);
    let fixtures = sourcecore_fixtures();
    assert_eq!(fixtures.racemind_undercut.len(), 8);
    assert_eq!(fixtures.livef1_dedup.len(), 5);
    let vectors = reference_vectors();
    assert_eq!(vectors.vectors.len(), 13);
}
