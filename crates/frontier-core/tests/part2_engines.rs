use frontier_core::chaos::{
    CHAOS_SCENARIOS, RING_BUFFER_CAPACITY, evaluate_chaos_state, generate_chaos_logs,
};
use frontier_core::cli::{execute_cli_command, parse_cli_input};
use frontier_core::contact_form::{
    CONTACT_LIMITS, ContactRateLimiter, build_contact_draft, build_contact_email,
    build_mailto_href, validate_contact_submission,
};
use frontier_core::defense::{
    build_defense_trace_spans, execute_defense_track, get_all_defense_tracks,
    get_default_parameters, run_counterfactual_comparison, run_model_leakage_simulation,
    run_motorsport_lap_delta_simulation, run_systems_reliability_simulation,
};
use frontier_core::dossier::{dossier_profiles, get_candidate_dossier};
use frontier_core::forge::{
    ForgeBlueprint, ForgeEdge, ForgeNode, MAX_BLUEPRINT_EDGES, MAX_BLUEPRINT_NODES,
    execute_forge_pipeline, forge_blocks, generate_telemetry_fixtures, parse_blueprint,
    preset_blueprints, serialize_blueprint, validate_forge_blueprint,
};
use frontier_core::frontier_director::{
    NavigationAction, NavigationController, NavigationTransitionRequest, evidence_records,
    get_all_experiences, get_experience_by_id,
};
use frontier_core::handoff::{
    COLLABORATION_CENTRE_ID, COLLABORATION_STATIONS, HANDOFF_REPOSITORIES,
    QUESTION_DELIVERY_NOTICE, build_technical_question, evaluate_feedback_publication,
    evaluate_ownership_publication, evaluate_review_case_publication,
    evaluate_walkthrough_publication, evidence_href, evidence_permalink, executable_capsules_for,
    get_collaboration_station, is_handoff_station, source_only_reactors_for,
    validate_handoff_content, validate_question_input,
};
use frontier_core::live_pulse::{
    canonical_incidents, canonical_repositories, get_live_pulse_snapshot,
};
use frontier_core::ml::{
    DatasetId, ModelId, classification_metrics, make_dataset, run_experiment, split_dataset,
};
use frontier_core::multiverse::{
    INITIAL_LIVE_F1_DEMO_STATE, INITIAL_RACEMIND_DEMO_STATE, INITIAL_SENTINEL_DEMO_STATE,
    INITIAL_VYAPARPULSE_DEMO_STATE, MAX_RACEMIND_LAPS, commit_vyapar_transaction,
    evaluate_racemind_strategy, execute_sentinel_remediation, get_all_multiverse_projects,
    get_multiverse_project_by_id, get_multiverse_project_by_slug, multiverse_evidence_records,
    parse_natural_language_transaction, reconcile_offline_queue, step_live_f1_replay,
    try_evaluate_racemind_strategy,
};
use frontier_core::npc::{
    NPCActivityState, campus_nav_waypoints, campus_workforce_definitions, campus_workstations,
    create_initial_pose, get_workstation_by_id, get_workstations_by_facility, initialize_workforce,
    plan_path, step_npc_workforce, update_npc_pose,
};
use frontier_core::pipeline::{FaultId, RepairId, run_pipeline};
use frontier_core::proofcast::{
    PresentationMode, ProofCastPlaybackController, ProofCastRole, compile_proofcast_story,
    get_available_proofcast_roles, proofcast_stories,
};
use frontier_core::resume_text::{
    affiliation_line, build_resume_text, build_role_resume_text, contact_lines, domain_line,
    resume_brief_lines, technology_frequency, whoami_lines,
};
use frontier_core::roleforge::{
    EvidenceStrength, RequirementPriority, RoleRequirement, StepCandidateV2, VisitorTimeBudget,
    add_custom_requirement, analyse_job_description, assert_evidence_graph_integrity,
    budget_limit_seconds, build_github_blob_url, canonical_skill_taxonomy, compile_mission,
    compile_mission_v2, create_requirements_from_preset, curated_role_presets, disambiguate_skill,
    engineering_evidence_graph, generate_evidence_brief, generate_evidence_manifest,
    generate_evidence_passport, get_role_preset_by_slug, is_valid_git_commit_sha,
    is_valid_github_repo_url, mapped_slugs, match_requirements_to_evidence,
    match_single_requirement, parse_job_description, project_link_for, remove_requirement,
    sanitize_job_description_text, solve_exact_branch_and_bound, solve_greedy_marginal_gain,
    summarize_evidence_matches, update_requirement_importance, update_requirement_priority,
    validate_compiled_mission, validate_evidence_node,
};
use frontier_core::sourcecore::{
    EventIdentity, MAX_APPROVED_EVENTS, NUMERIC_TOLERANCE, build_proof_report, candidate_reactors,
    coerce_parameters, compare_outputs, execute_allowlisted_capsule, get_capsule,
    parameter_defaults, sha256_hex, source_capsules, source_permalink, validate_events,
    validate_registry, verify_capsule_integrity,
};
use frontier_core::trials::{
    all_trial_npcs, all_trials, evaluate_trial, get_trial_by_division, get_trial_by_id,
};
use frontier_core::visitor::{
    JourneyId, MissionEvent, TourLength, guide_text, initial_progress, journeys, reached_facility,
    tour_route, transition_mission,
};
use frontier_core::xray::{
    DetailLevel, MAX_OPEN_SPANS, TraceRecorder, build_execution_graph,
    create_bundled_motorsport_trace, get_incident_by_id, historical_incidents, run_aiml_experiment,
    run_motorsport_experiment, run_systems_experiment, sanitize_payload,
};
use frontier_data::handoff_data::{AttributionKind, PublicationState, ReviewCaseType};
use frontier_data::{FACILITIES, ROLE_RESUMES};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

const ORACLE_JSONL: &str = include_str!("fixtures/part2_cases.jsonl");

/// Compares JSON values with JavaScript IEEE-754 numeric equality (`60` == `60.0`).
fn assert_json_eq_js(actual: &Value, expected: &Value, label: &str) {
    fn eq_js(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(na), Value::Number(nb)) => {
                let fa = na.as_f64().unwrap_or(f64::NAN);
                let fb = nb.as_f64().unwrap_or(f64::NAN);
                (fa - fb).abs() <= 1e-12
            }
            (Value::Array(aa), Value::Array(ab)) => {
                aa.len() == ab.len() && aa.iter().zip(ab.iter()).all(|(x, y)| eq_js(x, y))
            }
            (Value::Object(oa), Value::Object(ob)) => {
                oa.len() == ob.len()
                    && oa
                        .iter()
                        .all(|(k, v)| ob.get(k).is_some_and(|ov| eq_js(v, ov)))
            }
            _ => a == b,
        }
    }
    assert!(
        eq_js(actual, expected),
        "JSON mismatch for {label}:\n  left:  {actual}\n  right: {expected}"
    );
}

#[test]
fn roleforge_taxonomy_and_disambiguation_match_spec() {
    let skills = canonical_skill_taxonomy();
    assert!(skills.len() >= 20);
    assert!(!disambiguate_skill(
        "lang-javascript",
        "Looking for backend Java developer"
    ));
    assert!(disambiguate_skill(
        "lang-javascript",
        "Experienced JavaScript / ES6 frontend engineer"
    ));
    assert!(!disambiguate_skill(
        "fe-react-nextjs",
        "Requires reactive architecture and RxJava"
    ));
    assert!(disambiguate_skill(
        "fe-react-nextjs",
        "Modern React 19 and Next.js applications"
    ));
    assert_eq!(curated_role_presets().len(), 7);
    for slug in [
        "motorsport",
        "backend",
        "aiml",
        "data-engineer",
        "full-stack",
        "simulation-engineer",
        "race-strategist",
    ] {
        let preset = get_role_preset_by_slug(slug).expect("preset must exist");
        assert!(preset.core_requirements.len() >= 4);
    }
}

#[test]
fn roleforge_sanitization_strips_xss_and_handles_negation() {
    let dirty =
        "<script>alert('xss')</script><div>Senior Python Engineer with <b>TimescaleDB</b></div>";
    let clean = sanitize_job_description_text(dirty);
    assert!(!clean.contains("<script"));
    assert!(!clean.contains("alert"));
    assert!(clean.contains("Senior Python Engineer with TimescaleDB"));

    let jd = r#"
    Job Title: Senior Telemetry Engineer
    Requirements:
    - Required: Deep expertise in Python and TimescaleDB.
    - Preferred: Real-time WebSockets and UDP telemetry experience.
    - Optional: Experience with Docker.
    - No Java required for this position.
    - Not looking for React either.
    "#;
    let parsed = parse_job_description(jd);
    let python = parsed.iter().find(|p| p.skill.id == "lang-python").unwrap();
    assert_eq!(python.priority, RequirementPriority::Required);
    let tsdb = parsed
        .iter()
        .find(|p| p.skill.id == "be-timescaledb")
        .unwrap();
    assert_eq!(tsdb.priority, RequirementPriority::Required);
    let ws = parsed
        .iter()
        .find(|p| p.skill.id == "be-websockets")
        .unwrap();
    assert_eq!(ws.priority, RequirementPriority::Preferred);
    assert!(
        parsed
            .iter()
            .all(|p| p.skill.id != "lang-javascript" && p.skill.id != "fe-react-nextjs")
    );
}

#[test]
fn roleforge_evidence_matching_and_requirement_edits() {
    let preset = get_role_preset_by_slug("motorsport").unwrap();
    let reqs = create_requirements_from_preset(preset);
    let matches = match_requirements_to_evidence(&reqs, engineering_evidence_graph());
    let stats = summarize_evidence_matches(&matches);
    assert!(stats.direct_count > 0);
    assert!(stats.required_direct_count > 0);

    let fake = RoleRequirement {
        id: "req-unmapped".into(),
        canonical_skill_id: "unmapped-quantum-computing".into(),
        skill_name: "Quantum Annealing Algorithm".into(),
        original_text_span: None,
        category: frontier_core::roleforge::SkillCategory::Languages,
        priority: RequirementPriority::Required,
        importance: 5,
        user_confirmed: true,
        user_modified: false,
    };
    let none = match_single_requirement(&fake, engineering_evidence_graph());
    assert_eq!(none.strength, EvidenceStrength::None);
    assert!(none.reason.contains("disclosed gap"));

    let updated = update_requirement_priority(&reqs, &reqs[0].id, RequirementPriority::Preferred);
    assert_eq!(updated[0].priority, RequirementPriority::Preferred);
    assert!(updated[0].user_modified);
    let clamped = update_requirement_importance(&updated, &reqs[0].id, 99);
    assert_eq!(clamped[0].importance, 5);
    let added = add_custom_requirement(
        &clamped,
        "fe-accessibility",
        RequirementPriority::Optional,
        2,
    );
    assert_eq!(added.len(), clamped.len() + 1);
    let removed = remove_requirement(&added, &reqs[0].id);
    assert_eq!(removed.len(), clamped.len());
}

#[test]
fn roleforge_mission_compilers_v1_v2_and_authority() {
    let backend = get_role_preset_by_slug("backend-systems").unwrap();
    let reqs = create_requirements_from_preset(backend);
    for budget in [
        VisitorTimeBudget::Quick90s,
        VisitorTimeBudget::Professional5m,
        VisitorTimeBudget::DeepDive,
    ] {
        let m = compile_mission(&backend.title, &backend.slug, &reqs, budget, None);
        let limit = budget_limit_seconds(budget);
        assert!(m.total_duration_seconds <= limit);
        assert!(
            m.steps
                .iter()
                .all(|s| s.estimated_duration_seconds <= limit)
        );
        let v = validate_compiled_mission(&m);
        assert!(v.valid);
        let brief = generate_evidence_brief(&m, None);
        assert!(brief.brief_id.starts_with("brief-"));
        assert!(!brief.verified_repositories.is_empty());

        let m2 = compile_mission_v2(&backend.title, &backend.slug, &reqs, budget, None, None);
        assert!(m2.total_duration_seconds <= limit);
        assert_eq!(
            m2.optimization_audit.solver_used,
            frontier_core::roleforge::SolverKind::ExactBranchAndBound
        );
    }

    let aiml = get_role_preset_by_slug("aiml").unwrap();
    let aiml_reqs = create_requirements_from_preset(aiml);
    let too_tight = solve_exact_branch_and_bound(
        frontier_core::roleforge::canonical_step_candidates(),
        &aiml_reqs,
        10,
    );
    assert!(too_tight.best_subset.is_empty());
    let oversized = vec![StepCandidateV2 {
        estimated_duration_seconds: 100,
        ..frontier_core::roleforge::canonical_step_candidates()[0].clone()
    }];
    let fallback = compile_mission_v2(
        "Restricted",
        "restricted-role",
        &aiml_reqs,
        VisitorTimeBudget::Quick90s,
        None,
        Some(&oversized),
    );
    assert!(fallback.steps.is_empty());
    assert_eq!(
        fallback.optimization_audit.fallback_mode,
        frontier_core::roleforge::FallbackMode::EvidenceOnlyDossier
    );

    let pool20: Vec<StepCandidateV2> = (0..20)
        .map(|i| {
            let mut c = frontier_core::roleforge::canonical_step_candidates()[i % 8].clone();
            c.id = format!("synth-step-{i}");
            c.estimated_duration_seconds = 20 + (i as u32 % 15);
            c
        })
        .collect();
    let greedy = solve_greedy_marginal_gain(&pool20, &aiml_reqs, 90);
    assert!(
        greedy
            .best_subset
            .iter()
            .map(|s| s.estimated_duration_seconds)
            .sum::<u32>()
            <= 90
    );

    assert!(is_valid_git_commit_sha(
        "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d"
    ));
    assert!(!is_valid_git_commit_sha("12345"));
    assert!(is_valid_github_repo_url(
        "https://github.com/T-Bone47/RaceMind-AI"
    ));
    assert!(!is_valid_github_repo_url("https://gitlab.com/x/y"));
    assert_eq!(
        build_github_blob_url(
            "https://github.com/T-Bone47/RaceMind-AI",
            "850d3c9",
            "backend/strategy/pit_window.py",
            Some([14, 45])
        ),
        "https://github.com/T-Bone47/RaceMind-AI/blob/850d3c9/backend/strategy/pit_window.py#L14-L45"
    );
    let node = &engineering_evidence_graph()[0];
    assert_eq!(
        validate_evidence_node(node).status,
        frontier_core::roleforge::AuthorityVerificationStatus::Verified
    );
    let manifest = generate_evidence_manifest(engineering_evidence_graph());
    assert_eq!(
        manifest.summary.total_nodes,
        engineering_evidence_graph().len()
    );
    assert!(assert_evidence_graph_integrity(engineering_evidence_graph()).0);
    let passport = generate_evidence_passport(Some(backend));
    assert!(passport.passport_id.starts_with("passport-"));
    assert_eq!(passport.defense_tracks_summary.len(), 3);
}

#[test]
fn roleforge_jd_evidence_report_guards_gaps_and_xss() {
    let jd = "Senior Backend Engineer — Real-Time Data Platforms\n- Build high-throughput telemetry ingestion with Python and FastAPI.\n- Own TimescaleDB and PostgreSQL schema design.\n- Must operate the Hyperflux Lathe Controller daily.";
    let rep = analyse_job_description(jd);
    assert_eq!(
        rep.direct.len() + rep.adjacent.len() + rep.gaps.len(),
        rep.recognised_requirements
    );
    assert!(!rep.limitation.contains('%'));
    assert!(
        rep.unparsed_lines
            .iter()
            .any(|l| l.contains("Hyperflux Lathe Controller"))
    );
    assert_eq!(
        project_link_for("live-f1"),
        Some("/projects/live-f1-intelligence".into())
    );
    assert_eq!(project_link_for("sentinel"), None);
    let all_slugs: HashSet<&str> = frontier_data::PROJECTS
        .iter()
        .map(|p| p.slug.as_str())
        .collect();
    for slug in mapped_slugs() {
        assert!(all_slugs.contains(slug));
    }
    let empty = analyse_job_description("too short");
    assert_eq!(empty.recognised_requirements, 0);
}

#[test]
fn forge_validates_dag_cycles_ports_unknown_blocks_and_executes() {
    assert_eq!(forge_blocks().len(), 10);
    let gold = preset_blueprints().get("gold_standard_telemetry").unwrap();
    let res = validate_forge_blueprint(gold);
    assert!(res.valid);

    let json_str = serialize_blueprint(gold).unwrap();
    let parsed = parse_blueprint(&json_str).unwrap();
    assert_eq!(parsed.nodes.len(), gold.nodes.len());

    // Pure cycle with valid port types MUST emit CYCLE_DETECTED
    let cycle_bp = parse_blueprint(
        r#"{
        "id": "cyc", "name": "Cycle", "description": "d",
        "nodes": [
            {"id":"a","blockType":"fault_injector_packet","x":0,"y":0,"config":{}},
            {"id":"b","blockType":"fault_injector_packet","x":1,"y":0,"config":{}}
        ],
        "edges": [
            {"id":"e1","sourceNodeId":"a","sourcePortId":"out_faulty","targetNodeId":"b","targetPortId":"in_raw"},
            {"id":"e2","sourceNodeId":"b","sourcePortId":"out_faulty","targetNodeId":"a","targetPortId":"in_raw"}
        ]
    }"#,
    )
    .unwrap();
    let cycle_res = validate_forge_blueprint(&cycle_bp);
    assert!(!cycle_res.valid);
    assert!(cycle_res.issues.iter().any(|i| i.code == "CYCLE_DETECTED"));

    // Unknown block type MUST be rejected explicitly
    let unknown_bp = parse_blueprint(
        r#"{
        "id": "unk", "name": "Unknown", "description": "d",
        "nodes": [{"id":"a","blockType":"bogus_block","x":0,"y":0,"config":{}}],
        "edges": []
    }"#,
    )
    .unwrap();
    let unk_res = validate_forge_blueprint(&unknown_bp);
    assert!(!unk_res.valid);
    assert!(
        unk_res
            .issues
            .iter()
            .any(|i| i.code == "UNKNOWN_BLOCK_TYPE")
    );

    // Port mismatch in vulnerable preset MUST be rejected
    let vuln = preset_blueprints()
        .get("vulnerable_unchecked_pipeline")
        .unwrap();
    let vuln_res = validate_forge_blueprint(vuln);
    assert!(!vuln_res.valid);

    // Oversized blueprint JSON rejected cleanly
    assert!(parse_blueprint(&"x".repeat(300_000)).is_err());

    let fixtures = generate_telemetry_fixtures(100);
    let trace = execute_forge_pipeline(gold, Some(&fixtures));
    assert!(trace.success);
    assert!(trace.corrupted_events_handled > 0);
    assert!(trace.duplicate_events_detected > 0);
}

#[test]
fn defense_trials_ml_pipeline_and_xray_engines_hold_invariants() {
    assert_eq!(get_all_defense_tracks().len(), 3);
    let sys_ok =
        run_systems_reliability_simulation(&get_default_parameters("systems-reliability"), None);
    assert!(sys_ok.passed);
    let sys_bad = run_systems_reliability_simulation(
        &json!({"faultRatePercent": 25, "recoveryPolicy": "strict-barrier", "barrierTimeoutMs": 30}),
        None,
    );
    assert!(
        !sys_bad
            .invariants
            .iter()
            .find(|i| i.id == "INV_BOUNDED_LATENCY")
            .unwrap()
            .passed
    );

    let lap_ok = run_motorsport_lap_delta_simulation(
        &json!({"samplingResolutionMeters": 10, "splineMethod": "monotone-pchip"}),
        None,
    );
    assert!(lap_ok.passed);
    let lap_bad = run_motorsport_lap_delta_simulation(
        &json!({"samplingResolutionMeters": 50, "splineMethod": "linear"}),
        None,
    );
    assert!(
        !lap_bad
            .invariants
            .iter()
            .find(|i| i.id == "INV_APEX_SPEED_ACCURACY")
            .unwrap()
            .passed
    );

    let ml_ok = run_model_leakage_simulation(
        &json!({"splitStrategy": "temporal-session-split", "includeLookaheadPitFlag": "no-clean"}),
        None,
    );
    assert!(ml_ok.passed);
    let ml_bad = run_model_leakage_simulation(
        &json!({"splitStrategy": "temporal-session-split", "includeLookaheadPitFlag": "yes-leaked"}),
        None,
    );
    assert!(!ml_bad.passed);

    let cmp = run_counterfactual_comparison(
        "systems-reliability",
        &json!({"faultRatePercent": 5, "recoveryPolicy": "sliding-window-dedup"}),
        &json!({"faultRatePercent": 25, "recoveryPolicy": "strict-barrier", "barrierTimeoutMs": 30}),
        None,
    );
    assert!(!cmp.invariants_broken.is_empty());
    let spans = build_defense_trace_spans(&execute_defense_track(
        "motorsport-lap-delta",
        &get_default_parameters("motorsport-lap-delta"),
        None,
    ));
    assert!(spans.len() >= 4);

    // Trials
    assert_eq!(all_trials().len(), 3);
    assert_eq!(all_trial_npcs().len(), 3);
    assert!(get_trial_by_division("ml_reliability").is_some());
    let race = get_trial_by_id("race_performance_01").unwrap();
    let ch = race.hypotheses.iter().find(|h| h.is_correct).unwrap();
    let wh = race.hypotheses.iter().find(|h| !h.is_correct).unwrap();
    let oa = race.actions.iter().find(|a| a.is_optimal).unwrap();
    let sa = race.actions.iter().find(|a| !a.is_optimal).unwrap();
    assert_eq!(
        evaluate_trial(race, ch, oa, &["a".into(), "b".into(), "c".into()]).status,
        "RESOLVED"
    );
    assert_eq!(
        evaluate_trial(race, ch, sa, &["a".into()]).status,
        "PARTIALLY_RESOLVED"
    );
    assert_eq!(evaluate_trial(race, wh, sa, &[]).status, "UNRESOLVED");

    // ML
    for id in [
        DatasetId::Classification,
        DatasetId::Regression,
        DatasetId::Forecast,
    ] {
        let split = split_dataset(&make_dataset(id));
        assert_eq!(split.train.len(), 144);
        assert_eq!(split.test.len(), 36);
        let r = run_experiment(id, ModelId::Linear, 400, 0.01).unwrap();
        if id == DatasetId::Classification {
            assert!(r.metrics["accuracy"] > r.baseline_metrics["accuracy"]);
        } else {
            assert!(r.metrics["rmse"] < r.baseline_metrics["rmse"]);
        }
    }
    assert!(run_experiment(DatasetId::Regression, ModelId::Stump, 400, 0.01).is_err());
    let empty_m = classification_metrics(&[1.0, 0.0], &[0.0, 0.0]);
    assert_eq!(empty_m.precision, 0.0);

    // Pipeline
    let pairs = [
        (FaultId::Malformed, RepairId::Quarantine),
        (FaultId::Missing, RepairId::Quarantine),
        (FaultId::Duplicates, RepairId::Deduplicate),
        (FaultId::OutOfOrder, RepairId::Reorder),
        (FaultId::Delayed, RepairId::Wait),
        (FaultId::Backlog, RepairId::Scale),
        (FaultId::Schema, RepairId::Adapter),
    ];
    for (fault, repair) in pairs {
        assert!(!run_pipeline(fault, RepairId::None).recovered);
        let ok = run_pipeline(fault, repair);
        assert!(ok.recovered);
        assert_eq!(ok.processed, 60);
    }

    // X-Ray
    let dirty =
        json!({"primitive": 42, "apiKey": "secret", "nested": {"active": true, "token": "x"}});
    let clean = sanitize_payload(dirty.as_object().unwrap());
    assert_eq!(clean["primitive"], json!(42.0));
    assert!(!clean.contains_key("apiKey"));
    assert!(!clean["nested"].as_object().unwrap().contains_key("token"));

    let mut rec = TraceRecorder::new();
    rec.set_detail_level(DetailLevel::Detailed);
    for i in 0..510 {
        let id = format!("s{i}");
        rec.start_span(&id, None, "op", "telemetry", None);
        rec.end_span(&id, "success", None, None);
    }
    assert_eq!(rec.get_trace_record("cap").spans.len(), 500);

    let bundled = create_bundled_motorsport_trace();
    let graph = build_execution_graph(&bundled);
    assert_eq!(graph.nodes.len(), 9);
    assert_eq!(graph.edges.len(), 8);
    assert_eq!(historical_incidents().len(), 3);
    assert!(get_incident_by_id("INCIDENT-2026-11-08-01").is_some());

    assert_eq!(run_motorsport_experiment(0.95).verdict, "SLOWER");
    assert_eq!(
        run_aiml_experiment(true, 0.8).verdict,
        "UNTRUSTWORTHY_LEAKAGE"
    );
    assert_eq!(
        run_aiml_experiment(false, 0.8).verdict,
        "RELIABLE_GENERALIZATION"
    );
    assert_eq!(
        run_systems_experiment("OUT_OF_ORDER_TIMESTAMP", true).verdict,
        "VERIFIED_RECOVERY"
    );
    assert_eq!(
        run_systems_experiment("OUT_OF_ORDER_TIMESTAMP", false).verdict,
        "INVARIANT_BREACH"
    );
}

#[test]
fn sourcecore_integrity_allowlist_and_conformance_rules() {
    assert_eq!(source_capsules().len(), 2);
    assert_eq!(candidate_reactors().len(), 2);
    for c in source_capsules() {
        let res = verify_capsule_integrity(c);
        assert!(res.passed);
        assert!(source_permalink(c, &c.source_paths[0]).contains(&c.source_commit));
    }

    // Tampered digest MUST fail SHA-256 integrity
    let mut tampered = source_capsules()[0].clone();
    tampered
        .source_digests
        .insert(tampered.source_paths[0].clone(), "0".repeat(64));
    assert!(!verify_capsule_integrity(&tampered).passed);
    assert_ne!(sha256_hex("abc"), "0".repeat(64));

    let rm = get_capsule("racemind-undercut").unwrap();
    let defaults = parameter_defaults(rm);

    // Allowlist check (pass valid defaults so fallback to racemind-undercut cannot hide behind coerce_parameters errors)
    let sentinel_err = execute_allowlisted_capsule("sentinel-rules", &defaults, None).unwrap_err();
    assert!(
        sentinel_err.contains("allowlist"),
        "expected allowlist rejection for sentinel-rules, got: {sentinel_err}"
    );
    let unknown_err = execute_allowlisted_capsule("unknown", &defaults, None).unwrap_err();
    assert!(
        unknown_err.contains("allowlist"),
        "expected allowlist rejection for unknown, got: {unknown_err}"
    );

    assert!(coerce_parameters(rm, &defaults).is_ok());
    let mut bad = defaults.clone();
    bad.insert("gap_to_rival_s".into(), json!(-1.0));
    assert!(coerce_parameters(rm, &bad).is_err());

    let rm_json: Value = serde_json::to_value(rm).unwrap();
    assert!(validate_registry(&[rm_json.clone(), rm_json]).is_err());

    assert!(
        validate_events(Some(&[EventIdentity {
            session_id: "s".into(),
            event_type: "T".into(),
            identity: "1|S2|L5".into(),
        }]))
        .is_none()
    );
    assert!(
        validate_events(Some(&vec![
            EventIdentity {
                session_id: "s".into(),
                event_type: "T".into(),
                identity: "1".into(),
            };
            MAX_APPROVED_EVENTS + 1
        ]))
        .is_some()
    );

    let expected = json!({"is_viable": true, "projected_gain_s": 3.0, "margin_s": 0.6});
    let within = json!({"is_viable": true, "projected_gain_s": 3.0, "margin_s": 0.6 + NUMERIC_TOLERANCE / 2.0});
    let beyond = json!({"is_viable": true, "projected_gain_s": 3.0, "margin_s": 0.61});
    assert_eq!(
        compare_outputs(
            &within,
            Some(&expected),
            "rm-baseline",
            Some(&rm.source_commit)
        )
        .status,
        "PASS"
    );
    assert_eq!(
        compare_outputs(
            &beyond,
            Some(&expected),
            "rm-baseline",
            Some(&rm.source_commit)
        )
        .status,
        "FAIL"
    );
    assert_eq!(
        compare_outputs(&expected, None, "rm-baseline", None).status,
        "NOT_VERIFIED"
    );

    let out = execute_allowlisted_capsule("racemind-undercut", &defaults, None).unwrap();
    let report =
        build_proof_report("racemind-undercut", "rm-baseline", &out, Some(&expected)).unwrap();
    assert_eq!(report.comparison.status, "PASS");
    assert!(
        report.comparison.note.contains("numeric tolerance 1e-9"),
        "expected JS-compatible 1e-9 tolerance label, got: {}",
        report.comparison.note
    );
    assert!(build_proof_report("sentinel-rules", "x", &out, None).is_err());
}

#[test]
fn handoff_proofcast_livepulse_dossier_chaos_cli_npc_visitor_contact_resume_multiverse_director() {
    // Handoff
    assert!(validate_handoff_content().is_empty());
    assert_eq!(COLLABORATION_CENTRE_ID, "collaboration");
    assert_eq!(COLLABORATION_STATIONS.len(), 7);
    assert!(is_handoff_station("handoff_hub"));
    assert!(get_collaboration_station("handoff_missing").is_none());
    assert_eq!(executable_capsules_for("racemind").len(), 1);
    assert_eq!(source_only_reactors_for("sentinel").len(), 1);
    let q_ok = validate_question_input(
        "racemind",
        "backend/strategy/undercut.py",
        HANDOFF_REPOSITORIES.racemind_commit,
        "Why does the module ignore per-circuit pit loss?",
    );
    assert!(q_ok.ok);
    let built = build_technical_question(
        "Sentinel AI\r\nBcc: evil@x",
        "a/b.py",
        HANDOFF_REPOSITORIES.sentinel_commit,
        None,
        None,
        None,
        "How are rules registered?\r\nX-Injected: 1",
    );
    assert!(!built.subject.contains('\n'));
    assert_eq!(built.delivery_notice, QUESTION_DELIVERY_NOTICE);
    let _ = (
        evidence_href,
        evidence_permalink,
        evaluate_ownership_publication,
        evaluate_review_case_publication,
        evaluate_walkthrough_publication,
        evaluate_feedback_publication,
        AttributionKind::Unknown,
        ReviewCaseType::EducationalExercise,
        PublicationState::Published,
    );

    // ProofCast & LivePulse & Dossier
    assert_eq!(proofcast_stories().len(), 5);
    assert_eq!(get_available_proofcast_roles().len(), 5);
    let s3m = compile_proofcast_story(ProofCastRole::Motorsport, PresentationMode::Showcase3m);
    assert_eq!(s3m.total_duration_seconds, 180.0);
    let mut pc = ProofCastPlaybackController::new(compile_proofcast_story(
        ProofCastRole::Motorsport,
        PresentationMode::Recruiter60s,
    ));
    pc.seek(25.0);
    assert_eq!(pc.state().active_beat_index, 2);
    pc.inspect_beat(None);
    assert!(pc.state().is_inspecting);
    assert_eq!(canonical_repositories().len(), 5);
    assert_eq!(canonical_incidents().len(), 3);
    assert_eq!(get_live_pulse_snapshot().total_passing_tests, 116);
    assert_eq!(dossier_profiles().len(), 4);
    assert_eq!(get_candidate_dossier(None).candidate_name, "ASISH OLIVER M");

    // Chaos & CLI
    assert_eq!(RING_BUFFER_CAPACITY, 2048);
    assert_eq!(CHAOS_SCENARIOS.len(), 4);
    let burst = evaluate_chaos_state(10000.0, 15.0, 0.0, 2.0);
    assert_eq!(burst.recovery_status, "CRITICAL_BURST");
    assert!(burst.heap_allocated_mb <= 48.0);
    assert!(generate_chaos_logs(&burst, Some("Test")).len() >= 3);
    let parsed_cli = parse_cli_input("telemetry --circuit monza --compare");
    assert_eq!(parsed_cli.command_name, "telemetry");
    let unicode_cli = parse_cli_input("\u{feff}ΣΊΣΥΦΟΣ hello\u{feff}world a\u{0085}b");
    assert_eq!(unicode_cli.command_name, "σίσυφος");
    assert_eq!(unicode_cli.args, vec!["hello", "world", "a\u{0085}b"]);
    assert_eq!(execute_cli_command("unknown_cmd_xyz").status, "error");
    assert_eq!(
        execute_cli_command("silicon --circuit abs").status,
        "success"
    );
    assert_eq!(
        execute_cli_command("goto //evil.example").status,
        "error",
        "protocol-relative goto must be rejected"
    );
    assert!(
        execute_cli_command("goto //evil.example")
            .system_action
            .is_none()
    );
    assert_eq!(
        execute_cli_command("goto /\\evil.example").status,
        "error",
        "backslash goto must be rejected"
    );
    assert!(
        execute_cli_command("goto /\\evil.example")
            .system_action
            .is_none()
    );
    assert_eq!(
        execute_cli_command("goto /work\nHeader:x").status,
        "error",
        "control-character goto must be rejected"
    );
    assert_eq!(
        execute_cli_command("goto /garage")
            .system_action
            .and_then(|a| a.payload)
            .as_deref(),
        Some("/garage")
    );
    assert_eq!(
        execute_cli_command("goto telemetry")
            .system_action
            .and_then(|a| a.payload)
            .as_deref(),
        Some("/telemetry")
    );

    // NPC & Visitor
    assert!(campus_workstations().len() >= 10);
    assert!(campus_workforce_definitions().len() >= 6);
    assert!(get_workstation_by_id("ws_garage_car_front_left").is_some());
    assert!(plan_path("garage", [-12.0, 0.5, -13.8], [-13.4, 0.5, -6.6]).len() >= 2);
    let pose = update_npc_pose(
        create_initial_pose(),
        0.1,
        1.0,
        NPCActivityState::Idle,
        0.0,
        Some([10.0, 0.0, 0.0]),
        [0.0, 0.0, 0.0],
        0.0,
    );
    assert!(pose.head_yaw <= 0.75);
    let mut wf = initialize_workforce();
    step_npc_workforce(
        &mut wf,
        0.05,
        true,
        true,
        [-12.0, 0.55, -8.0],
        Some("npc_marcus_vance"),
        false,
        false,
    );
    assert_eq!(
        wf["npc_marcus_vance"].activity,
        NPCActivityState::PlayerInteraction
    );
    assert!(wf["npc_elena_cruz"].safety_override_active);

    assert_eq!(journeys().len(), 5);
    assert!(guide_text().contains_key("hq"));
    assert!(reached_facility("garage", FACILITIES[0].approach_position));
    assert!(tour_route(JourneyId::Recruiter, TourLength::Short).len() >= 3);
    let mut mp = initial_progress();
    mp = transition_mission("drive", mp, MissionEvent::Start);
    mp = transition_mission("drive", mp, MissionEvent::Objective("inspect".into()));
    mp = transition_mission("drive", mp, MissionEvent::Objective("lap".into()));
    mp = transition_mission("drive", mp, MissionEvent::Objective("review".into()));
    assert_eq!(mp.status, frontier_core::visitor::MissionStatus::Completed);

    // Contact form + RateLimiter
    assert_eq!(CONTACT_LIMITS.message_max, 4000);
    assert!(validate_contact_submission(&json!({"name":"Priya","email":"a@b.co","message":"Long enough message here.","website":"bot"})).is_err());
    let email = build_contact_email(
        "Test <script>",
        "a@b.co",
        "",
        "<img src=x> long message here",
        None,
    );
    assert!(email.html.contains("&lt;img"));
    let email_empty_ts =
        build_contact_email("Priya", "a@b.co", "", "Long enough message here.", Some(""));
    assert!(!email_empty_ts.text.contains("Received:"));
    let bom_draft = build_contact_draft(Some("\u{feff}Priya"), Some("\u{feff}Org"), None);
    assert_eq!(bom_draft.subject, "Portfolio enquiry — Priya");
    assert_eq!(bom_draft.body, "Organisation: Org");
    let href = build_mailto_href(Some("Priya Raman"), Some("Example"), Some("Hello world"));
    assert!(!href.contains('+'));
    assert!(
        !build_contact_draft(Some("Priya"), None, Some("Hi"))
            .subject
            .is_empty()
    );
    let mut rl = ContactRateLimiter::new();
    for _ in 0..3 {
        assert!(rl.check("1.2.3.4", 1000).allowed);
    }
    assert!(!rl.check("1.2.3.4", 2000).allowed);

    // Resume text
    assert!(affiliation_line().contains("Integrated M.Tech"));
    assert!(!technology_frequency().is_empty());
    assert!(!domain_line().is_empty());
    assert!(!resume_brief_lines().is_empty());
    assert!(!contact_lines().is_empty());
    assert!(!whoami_lines().is_empty());
    assert!(build_resume_text().contains("ASISH OLIVER M"));
    assert!(build_role_resume_text(&ROLE_RESUMES[0]).contains("SELECTED AI/ML PROJECTS"));

    // Multiverse
    assert_eq!(get_all_multiverse_projects().len(), 4);
    assert!(get_multiverse_project_by_id("racemind").is_some());
    assert!(get_multiverse_project_by_slug("live-f1").is_some());
    assert_eq!(multiverse_evidence_records().len(), 4);
    assert_eq!(
        evaluate_racemind_strategy(&INITIAL_RACEMIND_DEMO_STATE).pit_loss_delta_sec,
        12.5
    );
    let stepped = step_live_f1_replay(&INITIAL_LIVE_F1_DEMO_STATE, 0.1, 42);
    assert!(stepped.current_event_index > INITIAL_LIVE_F1_DEMO_STATE.current_event_index);
    let rem = execute_sentinel_remediation(&INITIAL_SENTINEL_DEMO_STATE, "INC-02", "03:25:00");
    assert!(rem.governance_score > INITIAL_SENTINEL_DEMO_STATE.governance_score);
    let parsed_tx =
        parse_natural_language_transaction("Sold 10 kg Basmati Rice at 85 rupees cash to Ramesh");
    assert_eq!(parsed_tx.total_amount, Some(850.0));
    let mut vp = INITIAL_VYAPARPULSE_DEMO_STATE.clone();
    vp.is_network_online = false;
    let queued = commit_vyapar_transaction(&vp, &parsed_tx, "12:00 PM", "h1");
    assert_eq!(queued.offline_queue_count, 1);
    assert_eq!(reconcile_offline_queue(&queued).offline_queue_count, 0);

    // Frontier Director
    assert_eq!(get_all_experiences().len(), 3);
    assert!(get_experience_by_id("motorsport").is_some());
    assert_eq!(evidence_records().len(), 3);
    let mut nav = NavigationController::new();
    nav.execute_transition(NavigationTransitionRequest {
        action: NavigationAction::StartShowcase,
        experience_id: Some("motorsport".into()),
        step_index: Some(1),
        ..Default::default()
    });
    assert_eq!(nav.state().current_mode, "showcase");
    assert!(nav.sanitize_player_coordinates(22.0, 16.5)[1] >= 1.65);
}

#[test]
fn part2_oracle_cases_replay_with_full_parity() {
    let mut count = 0usize;
    for raw_line in ORACLE_JSONL.lines() {
        if raw_line.trim().is_empty() {
            continue;
        }
        let case: Value = serde_json::from_str(raw_line).unwrap();
        let domain = case["domain"].as_str().unwrap();
        let func = case["fn"].as_str().unwrap();
        let name = case["name"].as_str().unwrap();
        let input = &case["input"];
        let expected = &case["expected"];

        match (domain, func) {
            ("roleforge", "sanitizeJobDescriptionText") => {
                assert_eq!(
                    sanitize_job_description_text(input.as_str().unwrap()),
                    expected.as_str().unwrap(),
                    "{domain}.{func}:{name}"
                );
            }
            ("roleforge", "parseJobDescription") => {
                let got: Vec<Value> = parse_job_description(input.as_str().unwrap())
                    .into_iter()
                    .map(|c| {
                        json!({
                            "skillId": c.skill.id,
                            "priority": c.priority,
                            "importance": c.importance,
                            "confidence": c.confidence,
                        })
                    })
                    .collect();
                assert_eq!(json!(got), *expected, "{domain}.{func}:{name}");
            }
            ("roleforge", "analyseJobDescription") => {
                let rep = analyse_job_description(input.as_str().unwrap());
                let got = json!({
                    "recognisedRequirements": rep.recognised_requirements,
                    "directIds": rep.direct.iter().map(|m| &m.requirement.canonical_skill_id).collect::<Vec<_>>(),
                    "adjacentIds": rep.adjacent.iter().map(|m| &m.requirement.canonical_skill_id).collect::<Vec<_>>(),
                    "requiredAdjacentIds": rep.required_adjacent.iter().map(|m| &m.requirement.canonical_skill_id).collect::<Vec<_>>(),
                    "gapNames": rep.gaps.iter().map(|g| &g.skill_name).collect::<Vec<_>>(),
                    "unparsedLines": rep.unparsed_lines,
                    "vocabularySize": rep.vocabulary_size,
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("roleforge", "disambiguateSkill") => {
                assert_eq!(
                    disambiguate_skill(
                        input["skillId"].as_str().unwrap(),
                        input["ctx"].as_str().unwrap()
                    ),
                    expected.as_bool().unwrap(),
                    "{domain}.{func}:{name}"
                );
            }
            ("roleforge", "compileMission") => {
                let preset = get_role_preset_by_slug(input["slug"].as_str().unwrap()).unwrap();
                let budget: VisitorTimeBudget =
                    serde_json::from_value(input["budget"].clone()).unwrap();
                let reqs = create_requirements_from_preset(preset);
                let m = compile_mission(&preset.title, &preset.slug, &reqs, budget, None);
                let v = validate_compiled_mission(&m);
                let got = json!({
                    "stepIds": m.steps.iter().map(|s| &s.id).collect::<Vec<_>>(),
                    "totalDurationSeconds": m.total_duration_seconds,
                    "guideId": m.assigned_guide_npc.id,
                    "uncoveredIds": m.uncovered_requirements.iter().map(|r| &r.canonical_skill_id).collect::<Vec<_>>(),
                    "valid": v.valid,
                    "withinBudget": v.budget_adherence.within_budget,
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("roleforge", "compileMissionV2") => {
                let preset = get_role_preset_by_slug(input["slug"].as_str().unwrap()).unwrap();
                let budget: VisitorTimeBudget =
                    serde_json::from_value(input["budget"].clone()).unwrap();
                let reqs = create_requirements_from_preset(preset);
                let m = compile_mission_v2(&preset.title, &preset.slug, &reqs, budget, None, None);
                let got = json!({
                    "stepIds": m.steps.iter().map(|s| &s.id).collect::<Vec<_>>(),
                    "totalDurationSeconds": m.total_duration_seconds,
                    "solverUsed": m.optimization_audit.solver_used,
                    "objectiveScore": m.optimization_audit.objective_score,
                    "routingDistanceMeters": m.optimization_audit.routing_distance_meters,
                    "fallbackMode": m.optimization_audit.fallback_mode,
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("roleforge", "solveGreedyMarginalGain") => {
                let preset = get_role_preset_by_slug("motorsport").unwrap();
                let reqs = create_requirements_from_preset(preset);
                let large_pool: Vec<StepCandidateV2> = (0..20)
                    .map(|i| {
                        let mut c =
                            frontier_core::roleforge::canonical_step_candidates()[i % 8].clone();
                        c.id = format!("synth-step-{i}");
                        c.title = format!("Synthetic Step {i}");
                        c.estimated_duration_seconds = 20 + (i as u32 % 15);
                        c
                    })
                    .collect();
                let g = solve_greedy_marginal_gain(
                    &large_pool,
                    &reqs,
                    input["budget"].as_u64().unwrap() as u32,
                );
                let got = json!({
                    "stepIds": g.best_subset.iter().map(|s| &s.id).collect::<Vec<_>>(),
                    "bestScore": g.best_score,
                    "totalDistance": g.total_distance,
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("roleforge", "matchRequirementsToEvidence") => {
                let preset = get_role_preset_by_slug(input["slug"].as_str().unwrap()).unwrap();
                let reqs = create_requirements_from_preset(preset);
                let matches = match_requirements_to_evidence(&reqs, engineering_evidence_graph());
                let got = json!({
                    "strengths": matches.iter().map(|m| json!({"skillId": m.requirement.canonical_skill_id, "strength": m.strength})).collect::<Vec<_>>(),
                    "summary": summarize_evidence_matches(&matches),
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("roleforge", "validateEvidenceNode") => {
                let node = engineering_evidence_graph()
                    .iter()
                    .find(|n| n.id == input["id"].as_str().unwrap())
                    .unwrap();
                let v = validate_evidence_node(node);
                let got = json!({
                    "status": v.status,
                    "integrityScore": v.integrity_score,
                    "passedChecksCount": v.passed_checks_count,
                    "totalChecksCount": v.total_checks_count,
                    "githubPermalink": v.github_permalink,
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("roleforge", "generateEvidenceManifest") => {
                let m = generate_evidence_manifest(engineering_evidence_graph());
                let got = json!({
                    "totalNodes": m.summary.total_nodes,
                    "verifiedCount": m.summary.verified_count,
                    "partiallyVerifiedCount": m.summary.partially_verified_count,
                    "averageIntegrityScore": m.summary.average_integrity_score,
                    "repoCount": m.summary.repositories.len(),
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("forge", "validateForgeBlueprint") => {
                let bp = if let Some(preset) = input.get("preset").and_then(Value::as_str) {
                    preset_blueprints()[preset].clone()
                } else {
                    serde_json::from_value(input.clone()).unwrap()
                };
                assert_json_eq_js(
                    &serde_json::to_value(validate_forge_blueprint(&bp)).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("forge", "executeForgePipeline") => {
                let bp = &preset_blueprints()[input["preset"].as_str().unwrap()];
                let trace = execute_forge_pipeline(bp, Some(&generate_telemetry_fixtures(100)));
                let got = json!({
                    "success": trace.success,
                    "totalEventsProcessed": trace.total_events_processed,
                    "droppedEvents": trace.dropped_events,
                    "corruptedEventsHandled": trace.corrupted_events_handled,
                    "duplicateEventsDetected": trace.duplicate_events_detected,
                    "invariantsPassed": trace.invariants_passed,
                    "invariants": trace.invariants.iter().map(|i| json!({"name": i.name, "passed": i.passed})).collect::<Vec<_>>(),
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("defense", "executeDefenseTrack") => {
                let r = execute_defense_track(
                    input["trackId"].as_str().unwrap(),
                    &input["params"],
                    None,
                );
                let got = json!({
                    "passed": r.passed,
                    "metrics": r.metrics.iter().map(|m| json!({"key": m.key, "value": m.value})).collect::<Vec<_>>(),
                    "invariants": r.invariants.iter().map(|i| json!({"id": i.id, "passed": i.passed})).collect::<Vec<_>>(),
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("defense", "runCounterfactualComparison") => {
                let cmp = run_counterfactual_comparison(
                    "systems-reliability",
                    &json!({"faultRatePercent": 5, "recoveryPolicy": "sliding-window-dedup"}),
                    &json!({"faultRatePercent": 25, "recoveryPolicy": "strict-barrier", "barrierTimeoutMs": 30}),
                    None,
                );
                let got = json!({
                    "invariantsResolved": cmp.invariants_resolved,
                    "invariantsBroken": cmp.invariants_broken,
                    "p99Delta": cmp.metric_deltas["p99Latency"],
                    "conclusion": cmp.conclusion,
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("trials", "evaluateTrial") => {
                let race = get_trial_by_id("race_performance_01").unwrap();
                let h = race
                    .hypotheses
                    .iter()
                    .find(|h| h.id == input["hypothesisId"].as_str().unwrap())
                    .unwrap();
                let a = race
                    .actions
                    .iter()
                    .find(|a| a.id == input["actionId"].as_str().unwrap())
                    .unwrap();
                let ev: Vec<String> = serde_json::from_value(input["evidence"].clone()).unwrap();
                let r = evaluate_trial(race, h, a, &ev);
                assert_eq!(
                    json!({"status": r.status, "scorePct": r.score_pct}),
                    *expected,
                    "{domain}.{func}:{name}"
                );
            }
            ("ml", "runExperiment") => {
                let id: DatasetId = serde_json::from_value(input["id"].clone()).unwrap();
                let model: ModelId = serde_json::from_value(input["model"].clone()).unwrap();
                let r = run_experiment(id, model, 400, 0.01).unwrap();
                assert_eq!(
                    json!(r.train_ids[..5]),
                    expected["trainIdsFirst5"],
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    json!(r.test_ids[..5]),
                    expected["testIdsFirst5"],
                    "{domain}.{func}:{name}"
                );
                for (k, exp_v) in expected["metrics"].as_object().unwrap() {
                    let got_v = r.metrics[k];
                    assert!(
                        (got_v - exp_v.as_f64().unwrap()).abs() < 1e-9,
                        "{domain}.{func}:{name} metric {k}: {got_v} vs {exp_v}"
                    );
                }
                for (i, exp_w) in expected["weights"].as_array().unwrap().iter().enumerate() {
                    assert!(
                        (r.weights[i] - exp_w.as_f64().unwrap()).abs() < 1e-9,
                        "{domain}.{func}:{name} w[{i}]"
                    );
                }
            }
            ("ml", "classificationMetrics") => {
                let a: Vec<f64> = serde_json::from_value(input["actual"].clone()).unwrap();
                let p: Vec<f64> = serde_json::from_value(input["pred"].clone()).unwrap();
                assert_json_eq_js(
                    &serde_json::to_value(classification_metrics(&a, &p)).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("pipeline", "runPipeline") => {
                let fault: FaultId = serde_json::from_value(input["fault"].clone()).unwrap();
                let repair: RepairId = serde_json::from_value(input["repair"].clone()).unwrap();
                let r = run_pipeline(fault, repair);
                assert_eq!(
                    r.processed,
                    expected["processed"].as_u64().unwrap() as usize,
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    r.rejected,
                    expected["rejected"].as_u64().unwrap() as usize,
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    r.validation_failures,
                    expected["validationFailures"].as_u64().unwrap() as usize,
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    r.backlog,
                    expected["backlog"].as_u64().unwrap() as usize,
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    r.undelivered,
                    expected["undelivered"].as_u64().unwrap() as usize,
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    r.recovered,
                    expected["recovered"].as_bool().unwrap(),
                    "{domain}.{func}:{name}"
                );
                assert!(
                    (r.latency - expected["latency"].as_f64().unwrap()).abs() < 1e-9,
                    "{domain}.{func}:{name} latency"
                );
                assert!(
                    (r.throughput - expected["throughput"].as_f64().unwrap()).abs() < 1e-9,
                    "{domain}.{func}:{name} throughput"
                );
            }
            ("xray", "buildExecutionGraph") => {
                let g = build_execution_graph(&create_bundled_motorsport_trace());
                let got = json!({
                    "nodeCount": g.nodes.len(),
                    "edgeCount": g.edges.len(),
                    "rootNodeIds": g.root_node_ids,
                    "depths": g.nodes.iter().map(|n| json!({"id": n.id, "depth": n.depth})).collect::<Vec<_>>(),
                });
                assert_json_eq_js(&got, expected, &format!("{domain}.{func}:{name}"));
            }
            ("xray", "runExperiment") => match input["id"].as_str().unwrap() {
                "exp_motorsport_telemetry" => {
                    let out = run_motorsport_experiment(
                        input["visitorSpeedMultiplier"].as_f64().unwrap(),
                    );
                    assert_eq!(
                        out.verdict,
                        expected["verdict"].as_str().unwrap(),
                        "{domain}.{func}:{name}"
                    );
                    assert_eq!(
                        out.aligned_sample_count,
                        expected["alignedSampleCount"].as_u64().unwrap() as usize,
                        "{domain}.{func}:{name}"
                    );
                    assert!(
                        (out.total_delta_seconds - expected["totalDeltaSeconds"].as_f64().unwrap())
                            .abs()
                            < 0.05,
                        "{domain}.{func}:{name} totalDeltaSeconds"
                    );
                    let got_sectors = serde_json::to_value(&out.sector_deltas).unwrap();
                    assert_json_eq_js(
                        &got_sectors,
                        &expected["sectorDeltas"],
                        &format!("{domain}.{func}:{name}.sectorDeltas"),
                    );
                    assert!(
                        (out.apex_speed_loss_kmh - expected["apexSpeedLossKmh"].as_f64().unwrap())
                            .abs()
                            < 1e-9,
                        "{domain}.{func}:{name} apexSpeedLossKmh: {} vs {}",
                        out.apex_speed_loss_kmh,
                        expected["apexSpeedLossKmh"]
                    );
                    let got_corners = serde_json::to_value(&out.corner_insights).unwrap();
                    assert_json_eq_js(
                        &got_corners,
                        &expected["cornerInsights"],
                        &format!("{domain}.{func}:{name}.cornerInsights"),
                    );
                }
                "exp_aiml_evaluation" => {
                    let out =
                        run_aiml_experiment(input["includeLeakageFeature"].as_bool().unwrap(), 0.8);
                    assert_json_eq_js(
                        &serde_json::to_value(out).unwrap(),
                        expected,
                        &format!("{domain}.{func}:{name}"),
                    );
                }
                "exp_systems_reliability" => {
                    let out = run_systems_experiment(
                        input["faultToInject"].as_str().unwrap(),
                        input["autoRepairEnabled"].as_bool().unwrap(),
                    );
                    assert_json_eq_js(
                        &serde_json::to_value(out).unwrap(),
                        expected,
                        &format!("{domain}.{func}:{name}"),
                    );
                }
                other => panic!("unexpected xray experiment {other}"),
            },
            ("sourcecore", "verifyCapsuleIntegrity") => {
                let c = get_capsule(input["capsuleId"].as_str().unwrap()).unwrap();
                assert_json_eq_js(
                    &serde_json::to_value(verify_capsule_integrity(c)).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("sourcecore", "coerceParameters") => {
                let c = get_capsule(input["capsuleId"].as_str().unwrap()).unwrap();
                let raw: BTreeMap<String, Value> =
                    serde_json::from_value(input["raw"].clone()).unwrap();
                let res = coerce_parameters(c, &raw);
                assert_eq!(
                    res.is_ok(),
                    expected["ok"].as_bool().unwrap(),
                    "{domain}.{func}:{name}"
                );
                match res {
                    Ok(params) => assert_json_eq_js(
                        &serde_json::to_value(params).unwrap(),
                        &expected["params"],
                        &format!("{domain}.{func}:{name}.params"),
                    ),
                    Err(err) => assert_eq!(
                        err,
                        expected["error"].as_str().unwrap(),
                        "{domain}.{func}:{name}.error"
                    ),
                }
            }
            ("sourcecore", "validateEvents") => {
                let events: Vec<EventIdentity> = serde_json::from_value(input.clone()).unwrap();
                let res = validate_events(Some(&events));
                assert_eq!(res.is_none(), expected.is_null(), "{domain}.{func}:{name}");
            }
            ("sourcecore", "compareOutputs") => {
                let rm = get_capsule("racemind-undercut").unwrap();
                let r = compare_outputs(
                    &input["actual"],
                    Some(&input["expected"]),
                    "rm-baseline",
                    Some(&rm.source_commit),
                );
                assert_eq!(
                    r.status,
                    expected.as_str().unwrap(),
                    "{domain}.{func}:{name}"
                );
            }
            ("chaos", "evaluateChaosState") => {
                let got = evaluate_chaos_state(
                    input["eventRate"].as_f64().unwrap(),
                    input["latencyMs"].as_f64().unwrap(),
                    input["packetDropPct"].as_f64().unwrap(),
                    input["cpuDelayMs"].as_f64().unwrap(),
                );
                assert_json_eq_js(
                    &serde_json::to_value(got).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("cli", "parseCLIInput") => {
                assert_json_eq_js(
                    &serde_json::to_value(parse_cli_input(input.as_str().unwrap())).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("cli", "executeCLICommand") => {
                let r = execute_cli_command(input.as_str().unwrap());
                assert_eq!(
                    r.status,
                    expected["status"].as_str().unwrap(),
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    r.output,
                    expected["output"].as_str().unwrap(),
                    "{domain}.{func}:{name}"
                );
                assert_eq!(
                    serde_json::to_value(&r.system_action).unwrap(),
                    expected["systemAction"],
                    "{domain}.{func}:{name}.systemAction"
                );
            }
            ("contact_form", "validateContactSubmission") => {
                let res = validate_contact_submission(input);
                assert_eq!(
                    res.is_ok(),
                    expected["ok"].as_bool().unwrap(),
                    "{domain}.{func}:{name}"
                );
                match res {
                    Ok(val) => assert_json_eq_js(
                        &serde_json::to_value(val).unwrap(),
                        &expected["value"],
                        &format!("{domain}.{func}:{name}.value"),
                    ),
                    Err(errors) => {
                        if let Some(exp_errs) = expected.get("errors") {
                            assert_json_eq_js(
                                &serde_json::to_value(errors).unwrap(),
                                exp_errs,
                                &format!("{domain}.{func}:{name}.errors"),
                            );
                        } else {
                            assert!(!errors.is_empty(), "{domain}.{func}:{name}.errors empty");
                        }
                    }
                }
            }
            ("contact_form", "buildContactEmail") => {
                let got = build_contact_email(
                    input["name"].as_str().unwrap(),
                    input["email"].as_str().unwrap(),
                    input["organisation"].as_str().unwrap(),
                    input["message"].as_str().unwrap(),
                    Some("2026-12-05T00:00:00.000Z"),
                );
                assert_json_eq_js(
                    &serde_json::to_value(got).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("contact_form", "buildMailtoHref") => {
                let got = build_mailto_href(
                    input.get("name").and_then(Value::as_str),
                    input.get("organisation").and_then(Value::as_str),
                    input.get("message").and_then(Value::as_str),
                );
                assert_eq!(got, expected.as_str().unwrap(), "{domain}.{func}:{name}");
            }
            ("contact_form", "buildContactDraft") => {
                let got = build_contact_draft(
                    input.get("name").and_then(Value::as_str),
                    input.get("organisation").and_then(Value::as_str),
                    input.get("message").and_then(Value::as_str),
                );
                assert_json_eq_js(
                    &serde_json::to_value(got).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("handoff", "validateQuestionInput") => {
                let got = validate_question_input(
                    input["projectId"].as_str().unwrap(),
                    input["modulePath"].as_str().unwrap(),
                    input["auditedCommit"].as_str().unwrap(),
                    input["visitorQuestion"].as_str().unwrap(),
                );
                assert_json_eq_js(
                    &serde_json::to_value(got).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("handoff", "buildTechnicalQuestion") => {
                let got = build_technical_question(
                    input["projectName"].as_str().unwrap(),
                    input["modulePath"].as_str().unwrap(),
                    input["auditedCommit"].as_str().unwrap(),
                    input.get("decisionId").and_then(Value::as_str),
                    input.get("experimentId").and_then(Value::as_str),
                    input.get("visitorName").and_then(Value::as_str),
                    input["visitorQuestion"].as_str().unwrap(),
                );
                assert_json_eq_js(
                    &serde_json::to_value(got).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("npc", "planPath") => {
                let start: [f64; 3] = serde_json::from_value(input["start"].clone()).unwrap();
                let dest: [f64; 3] = serde_json::from_value(input["dest"].clone()).unwrap();
                assert_json_eq_js(
                    &serde_json::to_value(plan_path(
                        input["facility"].as_str().unwrap(),
                        start,
                        dest,
                    ))
                    .unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("npc", "updateNPCPose") => {
                let got = update_npc_pose(
                    create_initial_pose(),
                    input["dt"].as_f64().unwrap(),
                    input["time"].as_f64().unwrap(),
                    NPCActivityState::Walking,
                    input["speed"].as_f64().unwrap(),
                    None,
                    [0.0, 0.0, 0.0],
                    0.0,
                );
                let got_val = serde_json::to_value(got).unwrap();
                for (k, exp_v) in expected.as_object().unwrap() {
                    let gv = got_val[k].as_f64().unwrap();
                    assert!(
                        (gv - exp_v.as_f64().unwrap()).abs() < 1e-12,
                        "{domain}.{func}:{name} {k}"
                    );
                }
            }
            ("multiverse", "evaluateRaceMindStrategy") => {
                let st = serde_json::from_value(input.clone()).unwrap();
                assert_json_eq_js(
                    &serde_json::to_value(evaluate_racemind_strategy(&st)).unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("multiverse", "parseNaturalLanguageTransaction") => {
                assert_json_eq_js(
                    &serde_json::to_value(parse_natural_language_transaction(
                        input.as_str().unwrap(),
                    ))
                    .unwrap(),
                    expected,
                    &format!("{domain}.{func}:{name}"),
                );
            }
            ("resume_text", "resumeBriefLines") => assert_eq!(
                json!(resume_brief_lines()),
                *expected,
                "{domain}.{func}:{name}"
            ),
            ("resume_text", "contactLines") => {
                assert_eq!(json!(contact_lines()), *expected, "{domain}.{func}:{name}")
            }
            ("resume_text", "whoamiLines") => {
                assert_eq!(json!(whoami_lines()), *expected, "{domain}.{func}:{name}")
            }
            ("resume_text", "technologyFrequency") => assert_eq!(
                serde_json::to_value(technology_frequency()).unwrap(),
                *expected,
                "{domain}.{func}:{name}"
            ),
            ("resume_text", "domainLine") => {
                assert_eq!(json!(domain_line()), *expected, "{domain}.{func}:{name}")
            }
            ("resume_text", "buildResumeText") => assert_eq!(
                json!(build_resume_text()),
                *expected,
                "{domain}.{func}:{name}"
            ),
            ("resume_text", "buildRoleResumeText") => {
                let id = input["id"].as_str().unwrap();
                let r = ROLE_RESUMES.iter().find(|r| r.id.as_str() == id).unwrap();
                assert_eq!(
                    json!(build_role_resume_text(r)),
                    *expected,
                    "{domain}.{func}:{name}"
                );
            }
            _ => panic!("unhandled oracle case {domain}.{func}:{name}"),
        }
        count += 1;
    }
    assert_eq!(count, 156);
}

#[test]
fn fix_round_1_security_and_bounds_regressions() {
    // 1. RaceMind lap bounds & clamped direct evaluation
    let mut bad_zero = INITIAL_RACEMIND_DEMO_STATE.clone();
    bad_zero.total_laps = 0;
    assert!(try_evaluate_racemind_strategy(&bad_zero).is_err());

    let mut bad_huge = INITIAL_RACEMIND_DEMO_STATE.clone();
    bad_huge.current_lap = 0;
    bad_huge.total_laps = u32::MAX;
    assert!(try_evaluate_racemind_strategy(&bad_huge).is_err());

    let mut bad_over = INITIAL_RACEMIND_DEMO_STATE.clone();
    bad_over.current_lap = 53;
    bad_over.total_laps = 52;
    assert!(try_evaluate_racemind_strategy(&bad_over).is_err());

    let mut capped = INITIAL_RACEMIND_DEMO_STATE.clone();
    capped.current_lap = 0;
    capped.total_laps = MAX_RACEMIND_LAPS;
    assert_eq!(
        evaluate_racemind_strategy(&bad_huge).net_race_time_delta_sec,
        evaluate_racemind_strategy(&capped).net_race_time_delta_sec
    );

    let mut max_age = INITIAL_RACEMIND_DEMO_STATE.clone();
    max_age.current_tyre_age = u32::MAX;
    assert!(
        evaluate_racemind_strategy(&max_age)
            .net_race_time_delta_sec
            .is_finite()
    );

    // 2. step_live_f1_replay safe modular arithmetic and non-finite/huge guards
    let base = INITIAL_LIVE_F1_DEMO_STATE.clone();
    assert_eq!(step_live_f1_replay(&base, f64::INFINITY, 7), base);
    assert_eq!(step_live_f1_replay(&base, f64::NAN, 7), base);
    assert_eq!(step_live_f1_replay(&base, -1.0, 7), base);
    assert_eq!(step_live_f1_replay(&base, 1e300, 7), base);

    let mut huge_speed = base.clone();
    huge_speed.playback_speed = 1e300;
    assert_eq!(step_live_f1_replay(&huge_speed, 1.0, 7), huge_speed);

    let mut max_idx = base.clone();
    max_idx.current_event_index = usize::MAX;
    let wrapped = step_live_f1_replay(&max_idx, 0.1, 7);
    assert!(wrapped.current_event_index < max_idx.total_canonical_events);

    // 3. Forge direct oversized early-return & explicit duplicate node ID rejection
    let oversized_nodes: Vec<ForgeNode> = (0..=MAX_BLUEPRINT_NODES)
        .map(|i| ForgeNode {
            id: format!("n{i}"),
            block_type: "source_udp_f1".into(),
            x: 0.0,
            y: 0.0,
            config: BTreeMap::new(),
        })
        .collect();
    let oversized_bp = ForgeBlueprint {
        id: "huge-nodes".into(),
        name: "Huge".into(),
        description: "d".into(),
        recommended_role: None,
        nodes: oversized_nodes,
        edges: Vec::new(),
    };
    let ov_res = validate_forge_blueprint(&oversized_bp);
    assert!(!ov_res.valid);
    assert_eq!(ov_res.issues.len(), 1);
    assert_eq!(ov_res.issues[0].code, "MAX_NODES_EXCEEDED");
    assert!(ov_res.topological_order.is_empty());

    let oversized_edges: Vec<ForgeEdge> = (0..=MAX_BLUEPRINT_EDGES)
        .map(|i| ForgeEdge {
            id: format!("e{i}"),
            source_node_id: "a".into(),
            source_port_id: "out_faulty".into(),
            target_node_id: "b".into(),
            target_port_id: "in_raw".into(),
        })
        .collect();
    let oversized_edge_bp = ForgeBlueprint {
        id: "huge-edges".into(),
        name: "HugeEdges".into(),
        description: "d".into(),
        recommended_role: None,
        nodes: vec![ForgeNode {
            id: "a".into(),
            block_type: "fault_injector_packet".into(),
            x: 0.0,
            y: 0.0,
            config: BTreeMap::new(),
        }],
        edges: oversized_edges,
    };
    let ove_res = validate_forge_blueprint(&oversized_edge_bp);
    assert!(!ove_res.valid);
    assert_eq!(ove_res.issues.len(), 1);
    assert_eq!(ove_res.issues[0].code, "MAX_EDGES_EXCEEDED");

    let dup_bp = ForgeBlueprint {
        id: "dup".into(),
        name: "Dup".into(),
        description: "d".into(),
        recommended_role: None,
        nodes: vec![
            ForgeNode {
                id: "dup_a".into(),
                block_type: "source_udp_f1".into(),
                x: 0.0,
                y: 0.0,
                config: BTreeMap::new(),
            },
            ForgeNode {
                id: "dup_a".into(),
                block_type: "storage_timescaledb".into(),
                x: 1.0,
                y: 0.0,
                config: BTreeMap::new(),
            },
        ],
        edges: Vec::new(),
    };
    let dup_res = validate_forge_blueprint(&dup_bp);
    assert!(!dup_res.valid);
    assert!(
        dup_res.issues.iter().any(|i| i.code == "DUPLICATE_NODE_ID"),
        "expected DUPLICATE_NODE_ID, got: {:?}",
        dup_res.issues
    );
    assert!(
        dup_res.issues.iter().all(|i| i.code != "CYCLE_DETECTED"),
        "duplicate node ID without cycle must not emit CYCLE_DETECTED: {:?}",
        dup_res.issues
    );

    // 4. TraceRecorder::open_spans bounded at MAX_OPEN_SPANS
    let mut rec = TraceRecorder::new();
    rec.set_detail_level(DetailLevel::Basic);
    for i in 0..600 {
        rec.start_span(&format!("open_{i}"), None, "op", "telemetry", None);
    }
    assert_eq!(rec.open_span_count(), MAX_OPEN_SPANS);
    assert!(rec.end_span("open_0", "success", None, None).is_none());
    assert!(rec.end_span("open_599", "success", None, None).is_some());

    // 5. NPC non-finite input guards
    let assert_pose_finite = |p: frontier_core::npc::NPCKinematicPose| {
        for v in [
            p.phase,
            p.head_yaw,
            p.head_pitch,
            p.torso_lean,
            p.torso_bob,
            p.left_arm_pitch,
            p.left_arm_roll,
            p.right_arm_pitch,
            p.right_arm_roll,
            p.left_leg_pitch,
            p.right_leg_pitch,
            p.tool_pitch,
        ] {
            assert!(v.is_finite(), "non-finite pose component: {v}");
        }
    };
    let nan_pose = update_npc_pose(
        create_initial_pose(),
        f64::NAN,
        f64::INFINITY,
        NPCActivityState::Typing,
        f64::NAN,
        Some([f64::NAN, 0.0, f64::NEG_INFINITY]),
        [f64::INFINITY, 0.0, 0.0],
        f64::NAN,
    );
    assert_pose_finite(nan_pose);

    let mut wf = initialize_workforce();
    let marcus_before_yaw = wf["npc_marcus_vance"].yaw;
    let marcus_before_pos = wf["npc_marcus_vance"].position;
    step_npc_workforce(
        &mut wf,
        f64::NAN,
        false,
        false,
        [f64::NAN, 0.0, f64::INFINITY],
        Some("npc_marcus_vance"),
        false,
        false,
    );
    assert!(wf["npc_marcus_vance"].yaw.is_finite());
    assert_eq!(wf["npc_marcus_vance"].yaw, marcus_before_yaw);
    assert_eq!(wf["npc_marcus_vance"].position, marcus_before_pos);
}

#[test]
fn trials_all_scenarios_and_edge_cases_exhaustive() {
    assert_eq!(all_trials().len(), 3);
    assert!(get_trial_by_id("missing_trial").is_none());
    assert!(get_trial_by_division("missing_division").is_none());

    let expected_ids = [
        ("race_performance_01", "race_performance"),
        ("ml_reliability_02", "ml_reliability"),
        ("systems_reliability_03", "systems_reliability"),
    ];
    for (id, div) in expected_ids {
        let scenario = get_trial_by_id(id).unwrap();
        assert_eq!(get_trial_by_division(div).unwrap().id, id);
        let correct_h = scenario.hypotheses.iter().find(|h| h.is_correct).unwrap();
        let wrong_h = scenario.hypotheses.iter().find(|h| !h.is_correct).unwrap();
        let optimal_a = scenario.actions.iter().find(|a| a.is_optimal).unwrap();

        // Optimal + correct + 0 evidence => 90 >= 85 => RESOLVED
        let r0 = evaluate_trial(scenario, correct_h, optimal_a, &[]);
        assert_eq!(r0.score_pct, 90);
        assert_eq!(r0.status, "RESOLVED");

        // Optimal + correct + 10 evidence => capped at 100
        let ev10: Vec<String> = (0..10).map(|i| format!("ev_{i}")).collect();
        let r10 = evaluate_trial(scenario, correct_h, optimal_a, &ev10);
        assert_eq!(r10.score_pct, 100);
        assert_eq!(r10.status, "RESOLVED");

        // Wrong hypothesis + optimal action + 0..3 evidence
        let rw0 = evaluate_trial(scenario, wrong_h, optimal_a, &[]);
        assert_eq!(rw0.score_pct, 40);
        assert_eq!(rw0.status, "UNRESOLVED");
        let rw3 = evaluate_trial(
            scenario,
            wrong_h,
            optimal_a,
            &["e1".into(), "e2".into(), "e3".into()],
        );
        assert_eq!(rw3.score_pct, 50);
        assert_eq!(rw3.status, "PARTIALLY_RESOLVED");

        // Suboptimal actions: simulated_delta_s < 0.2 scores 15, >= 0.2 scores 5
        for sub_a in scenario.actions.iter().filter(|a| !a.is_optimal) {
            let expected_action_pts = if sub_a.simulated_delta_s.is_some_and(|d| d < 0.2) {
                15
            } else {
                5
            };
            let rs = evaluate_trial(scenario, correct_h, sub_a, &["e1".into(), "e2".into()]);
            assert_eq!(rs.score_pct, 50 + expected_action_pts + 7);
            assert_eq!(rs.status, "PARTIALLY_RESOLVED");
        }
    }

    // Suboptimal action with simulated_delta_s == None scores 5
    let race = get_trial_by_id("race_performance_01").unwrap();
    let ch = race.hypotheses.iter().find(|h| h.is_correct).unwrap();
    let mut no_delta_action = race.actions.iter().find(|a| !a.is_optimal).unwrap().clone();
    no_delta_action.simulated_delta_s = None;
    let r_none = evaluate_trial(race, ch, &no_delta_action, &[]);
    assert_eq!(r_none.score_pct, 55);
    assert_eq!(r_none.status, "PARTIALLY_RESOLVED");
}

#[test]
fn npc_all_workstations_schedules_paths_and_activities_covered() {
    let workstations = campus_workstations();
    assert_eq!(workstations.len(), 15);
    for ws in workstations {
        assert_eq!(get_workstation_by_id(&ws.id).unwrap().id, ws.id);
    }
    assert_eq!(get_workstations_by_facility("garage").len(), 9);
    assert_eq!(get_workstations_by_facility("telemetry").len(), 2);
    assert_eq!(get_workstations_by_facility("aiml").len(), 2);
    assert_eq!(get_workstations_by_facility("hq").len(), 2);
    assert!(get_workstations_by_facility("unknown").is_empty());
    assert_eq!(campus_nav_waypoints().len(), 13);

    // All plan_path branches
    assert_eq!(
        plan_path("garage", [0.0, 0.5, 0.0], [1.0, 0.5, 0.0]),
        vec![[1.0, 0.5, 0.0]]
    );
    assert_eq!(
        plan_path("nonexistent", [0.0, 0.5, 0.0], [10.0, 0.5, 0.0]),
        vec![[10.0, 0.5, 0.0]]
    );
    assert_eq!(
        plan_path("telemetry", [14.0, 0.5, -18.0], [14.0, 0.5, -20.0]),
        vec![[14.0, 0.5, -18.0], [14.0, 0.5, -20.0]]
    );
    assert_eq!(
        plan_path("telemetry", [14.0, 0.5, -18.0], [14.5, 0.5, -16.0]).len(),
        3
    );
    assert_eq!(
        plan_path("garage", [-12.0, 0.5, -13.8], [-12.0, 0.5, -3.4]).len(),
        3
    );
    assert_eq!(
        plan_path("aiml", [0.0, 0.5, 24.0], [3.5, 0.5, 23.0]).len(),
        3
    );
    assert_eq!(
        plan_path("hq", [-27.5, 0.5, -17.5], [-24.0, 0.5, -20.0]).len(),
        3
    );

    // All 10 NPCActivityState poses remain finite
    for activity in [
        NPCActivityState::Idle,
        NPCActivityState::Walking,
        NPCActivityState::Typing,
        NPCActivityState::ReadingTablet,
        NPCActivityState::Inspecting,
        NPCActivityState::CarryingEquipment,
        NPCActivityState::Discussing,
        NPCActivityState::PlayerInteraction,
        NPCActivityState::IncidentResponse,
        NPCActivityState::SafetyClear,
    ] {
        let p = update_npc_pose(
            create_initial_pose(),
            0.05,
            2.3,
            activity,
            1.4,
            Some([2.0, 1.5, 3.0]),
            [0.0, 0.5, 0.0],
            0.2,
        );
        assert!(p.head_yaw.is_finite() && p.torso_lean.is_finite() && p.left_arm_pitch.is_finite());
    }

    // All 6 workforce NPCs cycle through every scheduled task and reach all target stations
    let defs = campus_workforce_definitions();
    assert_eq!(defs.len(), 6);
    let mut wf = initialize_workforce();
    for def in defs {
        let npc = &wf[&def.id];
        assert_eq!(npc.position, def.home_position);
        assert_eq!(npc.current_task_index, 0);
    }

    let mut visited_tasks: BTreeMap<String, HashSet<usize>> = defs
        .iter()
        .map(|d| (d.id.clone(), HashSet::from([0usize])))
        .collect();
    for _ in 0..800 {
        step_npc_workforce(
            &mut wf,
            0.25,
            false,
            false,
            [0.0, 0.5, 0.0],
            None,
            false,
            false,
        );
        for (id, npc) in &wf {
            visited_tasks
                .get_mut(id)
                .unwrap()
                .insert(npc.current_task_index);
        }
    }
    for def in defs {
        assert_eq!(
            visited_tasks[&def.id].len(),
            def.schedule.len(),
            "NPC {} did not visit all {} schedule tasks (visited {:?})",
            def.id,
            def.schedule.len(),
            visited_tasks[&def.id]
        );
    }

    // Verify player interaction release, Elena safety clear & resume, lap completion, and Viktor incident response
    let mut wf2 = initialize_workforce();
    step_npc_workforce(
        &mut wf2,
        0.1,
        false,
        false,
        [-10.0, 0.5, -10.0],
        Some("npc_marcus_vance"),
        false,
        false,
    );
    assert_eq!(
        wf2["npc_marcus_vance"].activity,
        NPCActivityState::PlayerInteraction
    );
    step_npc_workforce(
        &mut wf2,
        0.1,
        false,
        false,
        [-10.0, 0.5, -10.0],
        None,
        true,
        true,
    );
    assert!(!wf2["npc_marcus_vance"].interrupted_by_player);
    assert_eq!(wf2["npc_marcus_vance"].activity, NPCActivityState::Typing);
    assert_eq!(
        wf2["npc_marcus_vance"].active_dialogue,
        wf2["npc_marcus_vance"]
            .definition
            .dialogue
            .on_lap_completed
            .clone()
            .unwrap()
    );
    assert_eq!(
        wf2["npc_viktor_cole"].activity,
        NPCActivityState::IncidentResponse
    );
    assert_eq!(
        wf2["npc_viktor_cole"].active_dialogue,
        wf2["npc_viktor_cole"]
            .definition
            .dialogue
            .on_incident
            .clone()
            .unwrap()
    );

    for _ in 0..40 {
        step_npc_workforce(
            &mut wf2,
            0.2,
            true,
            false,
            [0.0, 0.5, 0.0],
            None,
            false,
            false,
        );
    }
    assert_eq!(
        wf2["npc_elena_cruz"].activity,
        NPCActivityState::SafetyClear
    );
    assert_eq!(wf2["npc_elena_cruz"].held_prop, "none");
    step_npc_workforce(
        &mut wf2,
        0.1,
        false,
        false,
        [0.0, 0.5, 0.0],
        None,
        false,
        false,
    );
    assert!(!wf2["npc_elena_cruz"].safety_override_active);
}
