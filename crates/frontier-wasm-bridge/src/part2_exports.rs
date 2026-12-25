use frontier_core::chaos::{CHAOS_SCENARIOS, evaluate_chaos_state, generate_chaos_logs};
use frontier_core::cli::{execute_cli_command, parse_cli_input};
use frontier_core::contact_form::{
    build_contact_draft, build_contact_email, build_mailto_href, validate_contact_submission,
};
use frontier_core::defense::{
    build_defense_trace_spans, get_all_defense_tracks, run_counterfactual_comparison,
    try_execute_defense_track,
};
use frontier_core::dossier::get_candidate_dossier;
use frontier_core::forge::{
    MAX_BLUEPRINT_JSON_BYTES, execute_forge_pipeline, forge_blocks, parse_blueprint,
    preset_blueprints, serialize_blueprint, validate_forge_blueprint,
};
use frontier_core::frontier_director::{
    NavigationController, NavigationTransitionRequest, get_all_experiences,
};
use frontier_core::handoff::{
    build_technical_question, validate_handoff_content, validate_question_input,
};
use frontier_core::live_pulse::get_live_pulse_snapshot;
use frontier_core::ml::{DatasetId, ModelId, run_experiment};
use frontier_core::multiverse::{
    RaceMindDemoState, parse_natural_language_transaction, try_evaluate_racemind_strategy,
};
use frontier_core::npc::{NPCActivityState, create_initial_pose, plan_path, update_npc_pose};
use frontier_core::pipeline::{FaultId, RepairId, run_pipeline};
use frontier_core::proofcast::{PresentationMode, ProofCastRole, compile_proofcast_story};
use frontier_core::resume_text::{build_resume_text, resume_brief_lines};
use frontier_core::roleforge::{
    RoleRequirement, VisitorTimeBudget, analyse_job_description, canonical_skill_taxonomy,
    compile_mission, compile_mission_v2, curated_role_presets, engineering_evidence_graph,
    generate_evidence_brief, generate_evidence_manifest, generate_evidence_passport,
    get_role_preset_by_slug, match_requirements_to_evidence, parse_job_description,
    sanitize_job_description_text, validate_compiled_mission,
};
use frontier_core::sourcecore::{
    EventIdentity, build_proof_report, compare_outputs, execute_allowlisted_capsule, get_capsule,
    validate_events, validate_registry, verify_capsule_integrity,
};
use frontier_core::trials::{all_trials, evaluate_trial, get_trial_by_id};
use frontier_core::visitor::{JourneyId, TourLength, tour_route};
use frontier_core::xray::{
    build_execution_graph, create_bundled_motorsport_trace, run_aiml_experiment,
    run_motorsport_experiment, run_systems_experiment,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

const MAX_JSON_INPUT_BYTES: usize = 262_144;
const MAX_REQUIREMENTS_COUNT: usize = 128;
const MAX_EVENTS_PAYLOAD: usize = 64;

fn to_js_err(err: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&err.to_string())
}

fn check_size(label: &str, s: &str, max_bytes: usize) -> Result<(), String> {
    if s.len() > max_bytes {
        return Err(format!("{label} exceeds {max_bytes} byte limit."));
    }
    Ok(())
}

fn serialize_json_str<T: Serialize + ?Sized>(val: &T) -> Result<String, String> {
    serde_json::to_string(val).map_err(|e| e.to_string())
}

fn serialize_json(res: Result<String, String>) -> Result<String, JsValue> {
    res.map_err(to_js_err)
}

fn parse_budget_str(budget: &str) -> Result<VisitorTimeBudget, String> {
    match budget {
        "QUICK_90S" => Ok(VisitorTimeBudget::Quick90s),
        "PROFESSIONAL_5M" => Ok(VisitorTimeBudget::Professional5m),
        "DEEP_DIVE" => Ok(VisitorTimeBudget::DeepDive),
        other => Err(format!("Unknown visitor time budget: {other}")),
    }
}

fn parse_dataset_id(id: &str) -> Result<DatasetId, String> {
    match id {
        "classification" => Ok(DatasetId::Classification),
        "regression" => Ok(DatasetId::Regression),
        "forecast" => Ok(DatasetId::Forecast),
        other => Err(format!("Unknown dataset id: {other}")),
    }
}

fn parse_model_id(id: &str) -> Result<ModelId, String> {
    match id {
        "linear" => Ok(ModelId::Linear),
        "stump" => Ok(ModelId::Stump),
        other => Err(format!("Unknown model id: {other}")),
    }
}

fn parse_fault_id(id: &str) -> Result<FaultId, String> {
    match id {
        "malformed" => Ok(FaultId::Malformed),
        "duplicates" => Ok(FaultId::Duplicates),
        "out-of-order" => Ok(FaultId::OutOfOrder),
        "delayed" => Ok(FaultId::Delayed),
        "backlog" => Ok(FaultId::Backlog),
        "schema" => Ok(FaultId::Schema),
        "missing" => Ok(FaultId::Missing),
        other => Err(format!("Unknown pipeline fault id: {other}")),
    }
}

fn parse_repair_id(id: &str) -> Result<RepairId, String> {
    match id {
        "none" => Ok(RepairId::None),
        "quarantine" => Ok(RepairId::Quarantine),
        "deduplicate" => Ok(RepairId::Deduplicate),
        "reorder" => Ok(RepairId::Reorder),
        "wait" => Ok(RepairId::Wait),
        "scale" => Ok(RepairId::Scale),
        "adapter" => Ok(RepairId::Adapter),
        other => Err(format!("Unknown pipeline repair id: {other}")),
    }
}

fn parse_proofcast_role(role: &str) -> Result<ProofCastRole, String> {
    match role {
        "motorsport" => Ok(ProofCastRole::Motorsport),
        "backend" => Ok(ProofCastRole::Backend),
        "aiml" => Ok(ProofCastRole::Aiml),
        "data" => Ok(ProofCastRole::Data),
        "software" => Ok(ProofCastRole::Software),
        other => Err(format!("Unknown ProofCast role: {other}")),
    }
}

fn parse_presentation_mode(mode: &str) -> Result<PresentationMode, String> {
    match mode {
        "RECRUITER_60S" => Ok(PresentationMode::Recruiter60s),
        "SHOWCASE_3M" => Ok(PresentationMode::Showcase3m),
        "DIRECTORS_CUT" => Ok(PresentationMode::DirectorsCut),
        other => Err(format!("Unknown presentation mode: {other}")),
    }
}

// =========================================================================
// Native-testable pure-Rust *_str boundary helpers (never panic on bad input)
// =========================================================================

pub fn roleforge_sanitize_str(raw: &str) -> Result<String, String> {
    check_size("raw_text", raw, MAX_JSON_INPUT_BYTES)?;
    Ok(sanitize_job_description_text(raw))
}

pub fn roleforge_parse_jd_json_str(raw: &str) -> Result<String, String> {
    check_size("raw_text", raw, MAX_JSON_INPUT_BYTES)?;
    serialize_json_str(&parse_job_description(raw))
}

pub fn roleforge_analyse_jd_json_str(raw: &str) -> Result<String, String> {
    check_size("raw_text", raw, MAX_JSON_INPUT_BYTES)?;
    serialize_json_str(&analyse_job_description(raw))
}

pub fn roleforge_match_requirements_json_str(requirements_json: &str) -> Result<String, String> {
    check_size("requirements_json", requirements_json, MAX_JSON_INPUT_BYTES)?;
    let reqs: Vec<RoleRequirement> =
        serde_json::from_str(requirements_json).map_err(|e| e.to_string())?;
    if reqs.len() > MAX_REQUIREMENTS_COUNT {
        return Err(format!(
            "Requirements count exceeds {MAX_REQUIREMENTS_COUNT}."
        ));
    }
    serialize_json_str(&match_requirements_to_evidence(
        &reqs,
        engineering_evidence_graph(),
    ))
}

pub fn roleforge_compile_mission_json_str(
    role_title: &str,
    role_slug: &str,
    requirements_json: &str,
    budget: &str,
    preferred_guide: Option<&str>,
) -> Result<String, String> {
    check_size("requirements_json", requirements_json, MAX_JSON_INPUT_BYTES)?;
    let reqs: Vec<RoleRequirement> =
        serde_json::from_str(requirements_json).map_err(|e| e.to_string())?;
    if reqs.len() > MAX_REQUIREMENTS_COUNT {
        return Err(format!(
            "Requirements count exceeds {MAX_REQUIREMENTS_COUNT}."
        ));
    }
    let parsed_budget = parse_budget_str(budget)?;
    let mission = compile_mission(role_title, role_slug, &reqs, parsed_budget, preferred_guide);
    let validation = validate_compiled_mission(&mission);
    let brief = generate_evidence_brief(&mission, None);
    serialize_json_str(&serde_json::json!({
        "mission": mission,
        "validation": validation,
        "brief": brief,
    }))
}

pub fn roleforge_compile_mission_v2_json_str(
    role_title: &str,
    role_slug: &str,
    requirements_json: &str,
    budget: &str,
    preferred_guide: Option<&str>,
) -> Result<String, String> {
    check_size("requirements_json", requirements_json, MAX_JSON_INPUT_BYTES)?;
    let reqs: Vec<RoleRequirement> =
        serde_json::from_str(requirements_json).map_err(|e| e.to_string())?;
    if reqs.len() > MAX_REQUIREMENTS_COUNT {
        return Err(format!(
            "Requirements count exceeds {MAX_REQUIREMENTS_COUNT}."
        ));
    }
    let parsed_budget = parse_budget_str(budget)?;
    serialize_json_str(&compile_mission_v2(
        role_title,
        role_slug,
        &reqs,
        parsed_budget,
        preferred_guide,
        None,
    ))
}

pub fn roleforge_evidence_manifest_json_str() -> Result<String, String> {
    serialize_json_str(&generate_evidence_manifest(engineering_evidence_graph()))
}

pub fn roleforge_evidence_passport_json_str(preset_slug: Option<&str>) -> Result<String, String> {
    let preset = match preset_slug {
        Some(slug) => Some(
            get_role_preset_by_slug(slug)
                .ok_or_else(|| format!("Unknown role preset slug: {slug}"))?,
        ),
        None => None,
    };
    serialize_json_str(&generate_evidence_passport(preset))
}

pub fn forge_validate_blueprint_json_str(blueprint_json: &str) -> Result<String, String> {
    check_size("blueprint_json", blueprint_json, MAX_BLUEPRINT_JSON_BYTES)?;
    let bp = parse_blueprint(blueprint_json)?;
    serialize_json_str(&validate_forge_blueprint(&bp))
}

pub fn forge_execute_blueprint_json_str(blueprint_json: &str) -> Result<String, String> {
    check_size("blueprint_json", blueprint_json, MAX_BLUEPRINT_JSON_BYTES)?;
    let bp = parse_blueprint(blueprint_json)?;
    serialize_json_str(&execute_forge_pipeline(&bp, None))
}

pub fn forge_serialize_blueprint_json_str(blueprint_json: &str) -> Result<String, String> {
    check_size("blueprint_json", blueprint_json, MAX_BLUEPRINT_JSON_BYTES)?;
    let bp = parse_blueprint(blueprint_json)?;
    serialize_blueprint(&bp)
}

pub fn defense_execute_json_str(
    track_id: &str,
    params_json: &str,
    hypothesis_id: Option<&str>,
) -> Result<String, String> {
    check_size("params_json", params_json, MAX_JSON_INPUT_BYTES)?;
    let params: Value = serde_json::from_str(params_json).map_err(|e| e.to_string())?;
    let res = try_execute_defense_track(track_id, &params, hypothesis_id)?;
    let spans = build_defense_trace_spans(&res);
    serialize_json_str(&serde_json::json!({ "result": res, "traceSpans": spans }))
}

pub fn defense_counterfactual_json_str(
    track_id: &str,
    baseline_json: &str,
    counterfactual_json: &str,
) -> Result<String, String> {
    check_size("baseline_json", baseline_json, MAX_JSON_INPUT_BYTES)?;
    check_size(
        "counterfactual_json",
        counterfactual_json,
        MAX_JSON_INPUT_BYTES,
    )?;
    let baseline: Value = serde_json::from_str(baseline_json).map_err(|e| e.to_string())?;
    let counterfactual: Value =
        serde_json::from_str(counterfactual_json).map_err(|e| e.to_string())?;
    // Ensure track exists before running counterfactual comparison
    let _ = try_execute_defense_track(track_id, &baseline, None)?;
    serialize_json_str(&run_counterfactual_comparison(
        track_id,
        &baseline,
        &counterfactual,
        None,
    ))
}

pub fn trials_evaluate_json_str(
    trial_id: &str,
    hypothesis_id: &str,
    action_id: &str,
    evidence_json: &str,
) -> Result<String, String> {
    check_size("evidence_json", evidence_json, MAX_JSON_INPUT_BYTES)?;
    let scenario =
        get_trial_by_id(trial_id).ok_or_else(|| format!("Unknown trial id: {trial_id}"))?;
    let hypothesis = scenario
        .hypotheses
        .iter()
        .find(|h| h.id == hypothesis_id)
        .ok_or_else(|| format!("Unknown hypothesis id: {hypothesis_id}"))?;
    let action = scenario
        .actions
        .iter()
        .find(|a| a.id == action_id)
        .ok_or_else(|| format!("Unknown action id: {action_id}"))?;
    let evidence: Vec<String> = serde_json::from_str(evidence_json).map_err(|e| e.to_string())?;
    if evidence.len() > 64 {
        return Err("evidence count exceeds limit of 64.".to_string());
    }
    serialize_json_str(&evaluate_trial(scenario, hypothesis, action, &evidence))
}

pub fn ml_run_experiment_json_str(
    dataset_id: &str,
    model_id: &str,
    iterations: usize,
    regularisation: f64,
) -> Result<String, String> {
    let ds = parse_dataset_id(dataset_id)?;
    let model = parse_model_id(model_id)?;
    if !regularisation.is_finite() || regularisation < 0.0 {
        return Err("regularisation must be a non-negative finite number.".to_string());
    }
    let res = run_experiment(ds, model, iterations.clamp(10, 2000), regularisation)?;
    serialize_json_str(&res)
}

pub fn pipeline_run_json_str(fault: &str, repair: &str) -> Result<String, String> {
    serialize_json_str(&run_pipeline(
        parse_fault_id(fault)?,
        parse_repair_id(repair)?,
    ))
}

pub fn xray_experiment_json_str(experiment_id: &str, params_json: &str) -> Result<String, String> {
    check_size("params_json", params_json, MAX_JSON_INPUT_BYTES)?;
    let params: Value = serde_json::from_str(params_json).map_err(|e| e.to_string())?;
    match experiment_id {
        "exp_motorsport_telemetry" => {
            let mult = params
                .get("visitorSpeedMultiplier")
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite() && *v > 0.0 && *v <= 5.0)
                .unwrap_or(1.0);
            serialize_json_str(&run_motorsport_experiment(mult))
        }
        "exp_aiml_evaluation" => {
            let leak = params
                .get("includeLeakageFeature")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let split = params
                .get("trainSplitRatio")
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite())
                .unwrap_or(0.8);
            serialize_json_str(&run_aiml_experiment(leak, split))
        }
        "exp_systems_reliability" => {
            let fault = params
                .get("faultToInject")
                .and_then(Value::as_str)
                .unwrap_or("OUT_OF_ORDER_TIMESTAMP");
            let repair = params
                .get("autoRepairEnabled")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            serialize_json_str(&run_systems_experiment(fault, repair))
        }
        other => Err(format!("Unknown experiment id: {other}")),
    }
}

pub fn sourcecore_verify_capsule_json_str(capsule_id: &str) -> Result<String, String> {
    let capsule = get_capsule(capsule_id)
        .ok_or_else(|| format!("Unknown or non-executable capsule: {capsule_id}"))?;
    serialize_json_str(&verify_capsule_integrity(capsule))
}

pub fn sourcecore_validate_registry_json_str(manifests_json: &str) -> Result<String, String> {
    check_size("manifests_json", manifests_json, MAX_JSON_INPUT_BYTES)?;
    let arr: Vec<Value> = serde_json::from_str(manifests_json).map_err(|e| e.to_string())?;
    if arr.len() > 32 {
        return Err("manifests count exceeds limit of 32.".to_string());
    }
    let validated = validate_registry(&arr).map_err(|issues| issues.join("; "))?;
    serialize_json_str(&validated)
}

pub fn sourcecore_execute_capsule_json_str(
    capsule_id: &str,
    params_json: &str,
    events_json: Option<&str>,
) -> Result<String, String> {
    check_size("params_json", params_json, MAX_JSON_INPUT_BYTES)?;
    let raw_params: BTreeMap<String, Value> =
        serde_json::from_str(params_json).map_err(|e| e.to_string())?;
    let events: Option<Vec<EventIdentity>> = match events_json {
        Some(ej) if !ej.trim().is_empty() => {
            check_size("events_json", ej, MAX_JSON_INPUT_BYTES)?;
            let evs: Vec<EventIdentity> = serde_json::from_str(ej).map_err(|e| e.to_string())?;
            if evs.len() > MAX_EVENTS_PAYLOAD {
                return Err(format!("Events count exceeds {MAX_EVENTS_PAYLOAD}."));
            }
            if let Some(err) = validate_events(Some(&evs)) {
                return Err(err);
            }
            Some(evs)
        }
        _ => None,
    };
    let output = execute_allowlisted_capsule(capsule_id, &raw_params, events.as_deref())?;
    serialize_json_str(&output)
}

pub fn sourcecore_compare_outputs_json_str(
    actual_json: &str,
    expected_json: &str,
    fixture_id: &str,
) -> Result<String, String> {
    check_size("actual_json", actual_json, MAX_JSON_INPUT_BYTES)?;
    check_size("expected_json", expected_json, MAX_JSON_INPUT_BYTES)?;
    let actual: Value = serde_json::from_str(actual_json).map_err(|e| e.to_string())?;
    let expected: Option<Value> = if expected_json.trim() == "null" {
        None
    } else {
        Some(serde_json::from_str(expected_json).map_err(|e| e.to_string())?)
    };
    serialize_json_str(&compare_outputs(
        &actual,
        expected.as_ref(),
        fixture_id,
        None,
    ))
}

pub fn sourcecore_proof_report_json_str(
    capsule_id: &str,
    fixture_id: &str,
    actual_json: &str,
    expected_json: Option<&str>,
) -> Result<String, String> {
    check_size("actual_json", actual_json, MAX_JSON_INPUT_BYTES)?;
    let actual: Value = serde_json::from_str(actual_json).map_err(|e| e.to_string())?;
    let expected: Option<Value> = match expected_json {
        Some(ej) if !ej.trim().is_empty() && ej.trim() != "null" => {
            check_size("expected_json", ej, MAX_JSON_INPUT_BYTES)?;
            Some(serde_json::from_str(ej).map_err(|e| e.to_string())?)
        }
        _ => None,
    };
    let report = build_proof_report(capsule_id, fixture_id, &actual, expected.as_ref())?;
    serialize_json_str(&report)
}

pub fn cli_execute_json_str(input: &str) -> Result<String, String> {
    check_size("cli_input", input, 4_096)?;
    serialize_json_str(&execute_cli_command(input))
}

pub fn cli_parse_json_str(input: &str) -> Result<String, String> {
    check_size("cli_input", input, 4_096)?;
    serialize_json_str(&parse_cli_input(input))
}

pub fn chaos_evaluate_json_str(
    event_rate: f64,
    latency_ms: f64,
    packet_drop_pct: f64,
    cpu_delay_ms: f64,
) -> Result<String, String> {
    if ![event_rate, latency_ms, packet_drop_pct, cpu_delay_ms]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err("Chaos parameters must be finite numbers.".to_string());
    }
    let metrics = evaluate_chaos_state(event_rate, latency_ms, packet_drop_pct, cpu_delay_ms);
    let logs = generate_chaos_logs(&metrics, None);
    serialize_json_str(&serde_json::json!({ "metrics": metrics, "logs": logs }))
}

pub fn contact_validate_json_str(payload_json: &str) -> Result<String, String> {
    check_size("payload_json", payload_json, 32_768)?;
    let val: Value = serde_json::from_str(payload_json).map_err(|e| e.to_string())?;
    match validate_contact_submission(&val) {
        Ok(sub) => serialize_json_str(&serde_json::json!({
            "ok": true,
            "value": sub,
            "email": build_contact_email(&sub.name, &sub.email, &sub.organisation, &sub.message, None),
            "draft": build_contact_draft(Some(&sub.name), Some(&sub.organisation), Some(&sub.message)),
            "mailto": build_mailto_href(Some(&sub.name), Some(&sub.organisation), Some(&sub.message)),
        })),
        Err(errors) => serialize_json_str(&serde_json::json!({ "ok": false, "errors": errors })),
    }
}

pub fn handoff_question_json_str(payload_json: &str) -> Result<String, String> {
    check_size("payload_json", payload_json, 32_768)?;
    let val: Value = serde_json::from_str(payload_json).map_err(|e| e.to_string())?;
    let project_id = val.get("projectId").and_then(Value::as_str).unwrap_or("");
    let project_name = val.get("projectName").and_then(Value::as_str).unwrap_or("");
    let module_path = val.get("modulePath").and_then(Value::as_str).unwrap_or("");
    let commit = val
        .get("auditedCommit")
        .and_then(Value::as_str)
        .unwrap_or("");
    let question = val
        .get("visitorQuestion")
        .and_then(Value::as_str)
        .unwrap_or("");
    let validation = validate_question_input(project_id, module_path, commit, question);
    if !validation.ok {
        return serialize_json_str(&serde_json::json!({ "ok": false, "validation": validation }));
    }
    let built = build_technical_question(
        project_name,
        module_path,
        commit,
        val.get("decisionId").and_then(Value::as_str),
        val.get("experimentId").and_then(Value::as_str),
        val.get("visitorName").and_then(Value::as_str),
        question,
    );
    serialize_json_str(
        &serde_json::json!({ "ok": true, "validation": validation, "question": built }),
    )
}

pub fn proofcast_compile_json_str(role: &str, mode: &str) -> Result<String, String> {
    serialize_json_str(&compile_proofcast_story(
        parse_proofcast_role(role)?,
        parse_presentation_mode(mode)?,
    ))
}

pub fn npc_plan_path_json_str(
    facility: &str,
    start_x: f64,
    start_y: f64,
    start_z: f64,
    dest_x: f64,
    dest_y: f64,
    dest_z: f64,
) -> Result<String, String> {
    if ![start_x, start_y, start_z, dest_x, dest_y, dest_z]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err("Coordinates must be finite numbers.".to_string());
    }
    serialize_json_str(&plan_path(
        facility,
        [start_x, start_y, start_z],
        [dest_x, dest_y, dest_z],
    ))
}

pub fn npc_update_pose_json_str(dt: f64, time: f64, speed: f64) -> Result<String, String> {
    if ![dt, time, speed].iter().all(|v| v.is_finite()) {
        return Err("NPC pose parameters must be finite numbers.".to_string());
    }
    let pose = update_npc_pose(
        create_initial_pose(),
        dt,
        time,
        NPCActivityState::Walking,
        speed,
        None,
        [0.0, 0.0, 0.0],
        0.0,
    );
    serialize_json_str(&pose)
}

pub fn multiverse_racemind_eval_json_str(state_json: &str) -> Result<String, String> {
    check_size("state_json", state_json, MAX_JSON_INPUT_BYTES)?;
    let state: RaceMindDemoState = serde_json::from_str(state_json).map_err(|e| e.to_string())?;
    serialize_json_str(&try_evaluate_racemind_strategy(&state)?)
}

pub fn director_transition_json_str(request_json: &str) -> Result<String, String> {
    check_size("request_json", request_json, 16_384)?;
    let req: NavigationTransitionRequest =
        serde_json::from_str(request_json).map_err(|e| e.to_string())?;
    let mut ctrl = NavigationController::new();
    let ok = ctrl.execute_transition(req);
    serialize_json_str(&serde_json::json!({ "ok": ok, "state": ctrl.state() }))
}

// =========================================================================
// wasm_bindgen exports (all delegate cleanly to *_str helpers)
// =========================================================================

#[wasm_bindgen]
pub fn part2_roleforge_skills_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(canonical_skill_taxonomy()))
}

#[wasm_bindgen]
pub fn part2_roleforge_presets_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(curated_role_presets()))
}

#[wasm_bindgen]
pub fn part2_roleforge_sanitize(raw: &str) -> Result<String, JsValue> {
    serialize_json(roleforge_sanitize_str(raw))
}

#[wasm_bindgen]
pub fn part2_roleforge_parse_jd_json(raw: &str) -> Result<String, JsValue> {
    serialize_json(roleforge_parse_jd_json_str(raw))
}

#[wasm_bindgen]
pub fn part2_roleforge_analyse_jd_json(raw: &str) -> Result<String, JsValue> {
    serialize_json(roleforge_analyse_jd_json_str(raw))
}

#[wasm_bindgen]
pub fn part2_roleforge_match_requirements_json(requirements_json: &str) -> Result<String, JsValue> {
    serialize_json(roleforge_match_requirements_json_str(requirements_json))
}

#[wasm_bindgen]
pub fn part2_roleforge_compile_mission_json(
    role_title: &str,
    role_slug: &str,
    requirements_json: &str,
    budget: &str,
    preferred_guide: Option<String>,
) -> Result<String, JsValue> {
    serialize_json(roleforge_compile_mission_json_str(
        role_title,
        role_slug,
        requirements_json,
        budget,
        preferred_guide.as_deref(),
    ))
}

#[wasm_bindgen]
pub fn part2_roleforge_compile_mission_v2_json(
    role_title: &str,
    role_slug: &str,
    requirements_json: &str,
    budget: &str,
    preferred_guide: Option<String>,
) -> Result<String, JsValue> {
    serialize_json(roleforge_compile_mission_v2_json_str(
        role_title,
        role_slug,
        requirements_json,
        budget,
        preferred_guide.as_deref(),
    ))
}

#[wasm_bindgen]
pub fn part2_roleforge_evidence_manifest_json() -> Result<String, JsValue> {
    serialize_json(roleforge_evidence_manifest_json_str())
}

#[wasm_bindgen]
pub fn part2_roleforge_evidence_passport_json(
    preset_slug: Option<String>,
) -> Result<String, JsValue> {
    serialize_json(roleforge_evidence_passport_json_str(preset_slug.as_deref()))
}

#[wasm_bindgen]
pub fn part2_forge_blocks_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(forge_blocks()))
}

#[wasm_bindgen]
pub fn part2_forge_presets_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(preset_blueprints()))
}

#[wasm_bindgen]
pub fn part2_forge_validate_blueprint_json(blueprint_json: &str) -> Result<String, JsValue> {
    serialize_json(forge_validate_blueprint_json_str(blueprint_json))
}

#[wasm_bindgen]
pub fn part2_forge_execute_blueprint_json(blueprint_json: &str) -> Result<String, JsValue> {
    serialize_json(forge_execute_blueprint_json_str(blueprint_json))
}

#[wasm_bindgen]
pub fn part2_forge_serialize_blueprint_json(blueprint_json: &str) -> Result<String, JsValue> {
    serialize_json(forge_serialize_blueprint_json_str(blueprint_json))
}

#[wasm_bindgen]
pub fn part2_defense_tracks_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(&get_all_defense_tracks()))
}

#[wasm_bindgen]
pub fn part2_defense_execute_json(
    track_id: &str,
    params_json: &str,
    hypothesis_id: Option<String>,
) -> Result<String, JsValue> {
    serialize_json(defense_execute_json_str(
        track_id,
        params_json,
        hypothesis_id.as_deref(),
    ))
}

#[wasm_bindgen]
pub fn part2_defense_counterfactual_json(
    track_id: &str,
    baseline_json: &str,
    counterfactual_json: &str,
) -> Result<String, JsValue> {
    serialize_json(defense_counterfactual_json_str(
        track_id,
        baseline_json,
        counterfactual_json,
    ))
}

#[wasm_bindgen]
pub fn part2_trials_all_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(all_trials()))
}

#[wasm_bindgen]
pub fn part2_trials_evaluate_json(
    trial_id: &str,
    hypothesis_id: &str,
    action_id: &str,
    evidence_json: &str,
) -> Result<String, JsValue> {
    serialize_json(trials_evaluate_json_str(
        trial_id,
        hypothesis_id,
        action_id,
        evidence_json,
    ))
}

#[wasm_bindgen]
pub fn part2_ml_run_experiment_json(
    dataset_id: &str,
    model_id: &str,
    iterations: usize,
    regularisation: f64,
) -> Result<String, JsValue> {
    serialize_json(ml_run_experiment_json_str(
        dataset_id,
        model_id,
        iterations,
        regularisation,
    ))
}

#[wasm_bindgen]
pub fn part2_pipeline_run_json(fault: &str, repair: &str) -> Result<String, JsValue> {
    serialize_json(pipeline_run_json_str(fault, repair))
}

#[wasm_bindgen]
pub fn part2_xray_bundled_graph_json() -> Result<String, JsValue> {
    let trace = create_bundled_motorsport_trace();
    let graph = build_execution_graph(&trace);
    serialize_json(serialize_json_str(&graph))
}

#[wasm_bindgen]
pub fn part2_xray_experiment_json(
    experiment_id: &str,
    params_json: &str,
) -> Result<String, JsValue> {
    serialize_json(xray_experiment_json_str(experiment_id, params_json))
}

#[wasm_bindgen]
pub fn part2_sourcecore_verify_capsule_json(capsule_id: &str) -> Result<String, JsValue> {
    serialize_json(sourcecore_verify_capsule_json_str(capsule_id))
}

#[wasm_bindgen]
pub fn part2_sourcecore_validate_registry_json(manifests_json: &str) -> Result<String, JsValue> {
    serialize_json(sourcecore_validate_registry_json_str(manifests_json))
}

#[wasm_bindgen]
pub fn part2_sourcecore_execute_capsule_json(
    capsule_id: &str,
    params_json: &str,
    events_json: Option<String>,
) -> Result<String, JsValue> {
    serialize_json(sourcecore_execute_capsule_json_str(
        capsule_id,
        params_json,
        events_json.as_deref(),
    ))
}

#[wasm_bindgen]
pub fn part2_sourcecore_compare_outputs_json(
    actual_json: &str,
    expected_json: &str,
    fixture_id: &str,
) -> Result<String, JsValue> {
    serialize_json(sourcecore_compare_outputs_json_str(
        actual_json,
        expected_json,
        fixture_id,
    ))
}

#[wasm_bindgen]
pub fn part2_sourcecore_proof_report_json(
    capsule_id: &str,
    fixture_id: &str,
    actual_json: &str,
    expected_json: Option<String>,
) -> Result<String, JsValue> {
    serialize_json(sourcecore_proof_report_json_str(
        capsule_id,
        fixture_id,
        actual_json,
        expected_json.as_deref(),
    ))
}

#[wasm_bindgen]
pub fn part2_handoff_health_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(&validate_handoff_content()))
}

#[wasm_bindgen]
pub fn part2_handoff_question_json(payload_json: &str) -> Result<String, JsValue> {
    serialize_json(handoff_question_json_str(payload_json))
}

#[wasm_bindgen]
pub fn part2_proofcast_compile_json(role: &str, mode: &str) -> Result<String, JsValue> {
    serialize_json(proofcast_compile_json_str(role, mode))
}

#[wasm_bindgen]
pub fn part2_live_pulse_snapshot_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(&get_live_pulse_snapshot()))
}

#[wasm_bindgen]
pub fn part2_dossier_json(track_id: Option<String>) -> Result<String, JsValue> {
    serialize_json(serialize_json_str(&get_candidate_dossier(
        track_id.as_deref(),
    )))
}

#[wasm_bindgen]
pub fn part2_chaos_scenarios_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(&CHAOS_SCENARIOS))
}

#[wasm_bindgen]
pub fn part2_chaos_evaluate_json(
    event_rate: f64,
    latency_ms: f64,
    packet_drop_pct: f64,
    cpu_delay_ms: f64,
) -> Result<String, JsValue> {
    serialize_json(chaos_evaluate_json_str(
        event_rate,
        latency_ms,
        packet_drop_pct,
        cpu_delay_ms,
    ))
}

#[wasm_bindgen]
pub fn part2_cli_parse_json(input: &str) -> Result<String, JsValue> {
    serialize_json(cli_parse_json_str(input))
}

#[wasm_bindgen]
pub fn part2_cli_execute_json(input: &str) -> Result<String, JsValue> {
    serialize_json(cli_execute_json_str(input))
}

#[wasm_bindgen]
pub fn part2_npc_plan_path_json(
    facility: &str,
    start_x: f64,
    start_y: f64,
    start_z: f64,
    dest_x: f64,
    dest_y: f64,
    dest_z: f64,
) -> Result<String, JsValue> {
    serialize_json(npc_plan_path_json_str(
        facility, start_x, start_y, start_z, dest_x, dest_y, dest_z,
    ))
}

#[wasm_bindgen]
pub fn part2_npc_update_pose_json(dt: f64, time: f64, speed: f64) -> Result<String, JsValue> {
    serialize_json(npc_update_pose_json_str(dt, time, speed))
}

#[wasm_bindgen]
pub fn part2_visitor_tour_route_json(journey_id: &str, length: &str) -> Result<String, JsValue> {
    let jid = match journey_id {
        "recruiter" => JourneyId::Recruiter,
        "developer" => JourneyId::Developer,
        "aiml" => JourneyId::Aiml,
        "enthusiast" => JourneyId::Enthusiast,
        "explorer" => JourneyId::Explorer,
        other => return Err(to_js_err(format!("Unknown journey id: {other}"))),
    };
    let len = match length {
        "short" => TourLength::Short,
        "long" => TourLength::Long,
        other => return Err(to_js_err(format!("Unknown tour length: {other}"))),
    };
    serialize_json(serialize_json_str(tour_route(jid, len)))
}

#[wasm_bindgen]
pub fn part2_contact_validate_json(payload_json: &str) -> Result<String, JsValue> {
    serialize_json(contact_validate_json_str(payload_json))
}

#[wasm_bindgen]
pub fn part2_resume_brief_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(&serde_json::json!({
        "briefLines": resume_brief_lines(),
        "resumeText": build_resume_text(),
    })))
}

#[wasm_bindgen]
pub fn part2_multiverse_projects_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(
        frontier_core::multiverse::get_all_multiverse_projects(),
    ))
}

#[wasm_bindgen]
pub fn part2_multiverse_racemind_eval_json(state_json: &str) -> Result<String, JsValue> {
    serialize_json(multiverse_racemind_eval_json_str(state_json))
}

#[wasm_bindgen]
pub fn part2_multiverse_parse_tx_json(text: &str) -> Result<String, JsValue> {
    if let Err(err) = check_size("text", text, 2_048) {
        return Err(to_js_err(err));
    }
    serialize_json(serialize_json_str(&parse_natural_language_transaction(
        text,
    )))
}

#[wasm_bindgen]
pub fn part2_director_experiences_json() -> Result<String, JsValue> {
    serialize_json(serialize_json_str(get_all_experiences()))
}

#[wasm_bindgen]
pub fn part2_director_transition_json(request_json: &str) -> Result<String, JsValue> {
    serialize_json(director_transition_json_str(request_json))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part2_wasm_helpers_reject_bad_json_unknown_enums_and_oversized_inputs() {
        assert!(
            roleforge_compile_mission_json_str("t", "s", "not-json", "QUICK_90S", None).is_err()
        );
        assert!(roleforge_compile_mission_json_str("t", "s", "[]", "BAD_BUDGET", None).is_err());
        assert!(roleforge_sanitize_str(&"a".repeat(MAX_JSON_INPUT_BYTES + 1)).is_err());
        assert!(roleforge_evidence_passport_json_str(Some("nonexistent")).is_err());

        assert!(forge_validate_blueprint_json_str("not-json").is_err());
        assert!(
            forge_validate_blueprint_json_str(&"x".repeat(MAX_BLUEPRINT_JSON_BYTES + 1)).is_err()
        );
        assert!(forge_validate_blueprint_json_str("{}").is_err());

        assert!(defense_execute_json_str("unknown-track", "{}", None).is_err());
        assert!(defense_counterfactual_json_str("systems-reliability", "{", "{}").is_err());
        assert!(trials_evaluate_json_str("unknown", "h", "a", "[]").is_err());
        assert!(ml_run_experiment_json_str("bad", "linear", 100, 0.01).is_err());
        assert!(ml_run_experiment_json_str("regression", "stump", 100, 0.01).is_err());
        assert!(ml_run_experiment_json_str("regression", "linear", 100, f64::NAN).is_err());
        assert!(pipeline_run_json_str("unknown", "none").is_err());
        assert!(pipeline_run_json_str("malformed", "unknown").is_err());
        assert!(xray_experiment_json_str("unknown", "{}").is_err());

        assert!(sourcecore_verify_capsule_json_str("sentinel-rules").is_err());
        assert!(sourcecore_execute_capsule_json_str("sentinel-rules", "{}", None).is_err());
        assert!(sourcecore_execute_capsule_json_str("racemind-undercut", "{", None).is_err());
        assert!(sourcecore_proof_report_json_str("sentinel-rules", "x", "{}", None).is_err());
        assert!(sourcecore_validate_registry_json_str("{}").is_err());

        assert!(chaos_evaluate_json_str(f64::NAN, 10.0, 0.0, 1.0).is_err());
        assert!(cli_execute_json_str(&"a".repeat(5_000)).is_err());
        assert!(proofcast_compile_json_str("bad", "RECRUITER_60S").is_err());
        assert!(proofcast_compile_json_str("motorsport", "BAD").is_err());
        assert!(npc_plan_path_json_str("garage", f64::NAN, 0.0, 0.0, 1.0, 0.0, 1.0).is_err());
        assert!(director_transition_json_str("not-json").is_err());
        assert!(contact_validate_json_str("{").is_err());
        assert!(handoff_question_json_str("{").is_err());
        assert!(multiverse_racemind_eval_json_str("{").is_err());
        assert!(
            multiverse_racemind_eval_json_str(
                r#"{"currentLap":0,"totalLaps":4294967295,"trackCondition":"DRY","safetyCarStatus":"NONE","currentPosition":1,"gapToP2":5.0,"currentTyreCompound":"HARD","currentTyreAge":10,"candidateStrategy":"BOX_FOR_SOFTS","pitLossDeltaSec":22.0,"reentryPosition":2,"reentryGapSec":-17.0,"tyreGripAdvantagePercent":10.0,"netRaceTimeDeltaSec":0.0,"recommendedAction":"","overtakeProbabilityPercent":50,"isEvaluating":false}"#
            )
            .is_err()
        );
        assert!(
            multiverse_racemind_eval_json_str(
                r#"{"currentLap":0,"totalLaps":0,"trackCondition":"DRY","safetyCarStatus":"NONE","currentPosition":1,"gapToP2":5.0,"currentTyreCompound":"HARD","currentTyreAge":10,"candidateStrategy":"BOX_FOR_SOFTS","pitLossDeltaSec":22.0,"reentryPosition":2,"reentryGapSec":-17.0,"tyreGripAdvantagePercent":10.0,"netRaceTimeDeltaSec":0.0,"recommendedAction":"","overtakeProbabilityPercent":50,"isEvaluating":false}"#
            )
            .is_err()
        );
        assert!(
            multiverse_racemind_eval_json_str(
                r#"{"currentLap":53,"totalLaps":52,"trackCondition":"DRY","safetyCarStatus":"NONE","currentPosition":1,"gapToP2":5.0,"currentTyreCompound":"HARD","currentTyreAge":10,"candidateStrategy":"BOX_FOR_SOFTS","pitLossDeltaSec":22.0,"reentryPosition":2,"reentryGapSec":-17.0,"tyreGripAdvantagePercent":10.0,"netRaceTimeDeltaSec":0.0,"recommendedAction":"","overtakeProbabilityPercent":50,"isEvaluating":false}"#
            )
            .is_err()
        );
        assert!(npc_update_pose_json_str(f64::NAN, 0.0, 1.0).is_err());
        assert!(npc_update_pose_json_str(0.016, f64::INFINITY, 1.0).is_err());
        assert!(npc_update_pose_json_str(0.016, 0.0, f64::NEG_INFINITY).is_err());
    }

    #[test]
    fn part2_wasm_helpers_roundtrip_valid_requests() {
        let san = roleforge_sanitize_str("<script>x()</script><b>Python</b>").unwrap();
        assert!(!san.contains("script"));
        assert!(san.contains("Python"));

        let bp = serde_json::to_string(&preset_blueprints()["gold_standard_telemetry"]).unwrap();
        let val: Value =
            serde_json::from_str(&forge_validate_blueprint_json_str(&bp).unwrap()).unwrap();
        assert_eq!(val["valid"], true);

        let sc = sourcecore_execute_capsule_json_str(
            "racemind-undercut",
            r#"{"gap_to_rival_s":2.4,"fresh_tyre_advantage_s_per_lap":0.6,"assumed_laps_until_rival_pits":5}"#,
            None,
        )
        .unwrap();
        let sc_val: Value = serde_json::from_str(&sc).unwrap();
        assert_eq!(sc_val["is_viable"], true);
        assert_eq!(sc_val["margin_s"], 0.6);

        let cli: Value = serde_json::from_str(
            &cli_execute_json_str("chaos --scenario silverstone-surge").unwrap(),
        )
        .unwrap();
        assert_eq!(cli["status"], "success");
    }
}
