use frontier_core::audio_targets::driving_sound_targets;
use frontier_core::digital_twin::{
    CornerTelemetryMetrics, EngineeringScenarioConfig, LapRecord, MAX_DISTANCE_ALIGNED_STEPS,
    SectorAnalysisResult, analyze_corners, analyze_sectors, compute_lap_summary, create_lap_record,
    generate_actionable_insights, perform_complete_lap_analysis, simulate_what_if_scenario,
    solve_distance_aligned_deltas, validate_telemetry_schema,
};
use frontier_core::drive::{
    DriveInput, DriveState, LapSource, TelemetrySample, generate_reference, new_drive,
    reference_input, steer_axis, steering_lock, steering_travel, step_drive, track_phase,
};
use frontier_core::fast_f1::{
    MONZA_2024_PROFILE, SILVERSTONE_2024_PROFILE, compute_telemetry_correlation,
};
use frontier_core::garage::{
    CircuitSetupTarget, GARAGE_CIRCUITS, SETUP_PRESETS, VehicleSetupParameters,
    simulate_vehicle_setup, solve_top_speed,
};
use frontier_core::ghost_lap::{
    compute_ghost_lap_delta, get_ghost_lap_reference, sample_ghost_car_at_progress,
};
use frontier_core::silicon::{canonical_circuits, evaluate_circuit};
use frontier_core::strategy::{
    CANONICAL_STRATEGY_PLANS, MONZA_DEFAULT_ENVIRONMENT, RaceStrategyPlan, StintPlan,
    StrategyEnvironment, try_run_monte_carlo_race_simulation, try_simulate_strategy_laps,
};
use frontier_core::terrain::{
    MAX_MOVEMENT_DELTA, can_plant_tree_at, collides_at, depenetrate, get_facility_pad,
    get_terrain_surface_y, is_block_exposed, is_circuit_area, is_facility_area, is_path_area,
    resolve_movement, sample_column,
};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

fn to_js_err(err: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&err.to_string())
}

fn serialize_json_str<T: serde::Serialize + ?Sized>(val: &T) -> Result<String, String> {
    serde_json::to_string(val).map_err(|e| e.to_string())
}

fn serialize_json<T: serde::Serialize + ?Sized>(val: &T) -> Result<String, JsValue> {
    serialize_json_str(val).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_new_drive_json() -> Result<String, JsValue> {
    serialize_json(&new_drive())
}

#[wasm_bindgen]
pub fn part1_steering_lock(speed: f64) -> f64 {
    steering_lock(speed)
}

#[wasm_bindgen]
pub fn part1_steering_travel(from: f64, target: f64, speed: f64, dt: f64) -> f64 {
    steering_travel(from, target, speed, dt)
}

#[wasm_bindgen]
pub fn part1_steer_axis(left: bool, right: bool) -> f64 {
    steer_axis(left, right)
}

#[wasm_bindgen]
pub fn part1_track_phase(x: f64, z: f64) -> f64 {
    track_phase(x, z)
}

#[wasm_bindgen]
pub fn part1_step_drive_json(
    previous_json: &str,
    input_json: &str,
    dt: Option<f64>,
) -> Result<String, JsValue> {
    let previous: DriveState = serde_json::from_str(previous_json).map_err(to_js_err)?;
    let input: DriveInput = serde_json::from_str(input_json).map_err(to_js_err)?;
    serialize_json(&step_drive(&previous, input, dt))
}

#[wasm_bindgen]
pub fn part1_reference_input_json(state_json: &str) -> Result<String, JsValue> {
    let state: DriveState = serde_json::from_str(state_json).map_err(to_js_err)?;
    serialize_json(&reference_input(&state))
}

#[wasm_bindgen]
pub fn part1_generate_reference_json() -> Result<String, JsValue> {
    serialize_json(&generate_reference())
}

#[wasm_bindgen]
pub fn part1_driving_sound_targets_json(
    speed_ratio: f64,
    throttle: f64,
) -> Result<String, JsValue> {
    serialize_json(&driving_sound_targets(speed_ratio, throttle))
}

#[wasm_bindgen]
pub fn part1_get_terrain_surface_y(x: f64, z: f64) -> f64 {
    get_terrain_surface_y(x, z)
}

#[wasm_bindgen]
pub fn part1_sample_column_json(x: i32, z: i32) -> Result<String, JsValue> {
    serialize_json(&sample_column(x, z))
}

#[wasm_bindgen]
pub fn part1_collides_at(x: f64, z: f64, radius: f64) -> bool {
    collides_at(x, z, radius)
}

fn resolve_movement_json_str(
    from_x: f64,
    from_z: f64,
    delta_x: f64,
    delta_z: f64,
    radius: f64,
) -> Result<String, String> {
    if !from_x.is_finite()
        || !from_z.is_finite()
        || !delta_x.is_finite()
        || !delta_z.is_finite()
        || !radius.is_finite()
    {
        return Err("movement arguments must be finite numbers".to_string());
    }
    if radius < 0.0 {
        return Err(format!("radius must be non-negative, got {radius}"));
    }
    let distance = delta_x.hypot(delta_z);
    if !distance.is_finite() || distance > MAX_MOVEMENT_DELTA {
        return Err(format!(
            "movement delta exceeds safe bound ({MAX_MOVEMENT_DELTA}m)"
        ));
    }
    serialize_json_str(&resolve_movement(from_x, from_z, delta_x, delta_z, radius))
}

#[wasm_bindgen]
pub fn part1_resolve_movement_json(
    from_x: f64,
    from_z: f64,
    delta_x: f64,
    delta_z: f64,
    radius: f64,
) -> Result<String, JsValue> {
    resolve_movement_json_str(from_x, from_z, delta_x, delta_z, radius).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_depenetrate_json(x: f64, z: f64, radius: f64) -> Result<String, JsValue> {
    serialize_json(&depenetrate(x, z, radius))
}

#[wasm_bindgen]
pub fn part1_is_circuit_area(x: f64, z: f64) -> bool {
    is_circuit_area(x, z)
}

#[wasm_bindgen]
pub fn part1_is_path_area(x: f64, z: f64) -> bool {
    is_path_area(x, z)
}

#[wasm_bindgen]
pub fn part1_is_facility_area(x: f64, z: f64) -> bool {
    is_facility_area(x, z)
}

#[wasm_bindgen]
pub fn part1_is_block_exposed(x: i32, y: i32, z: i32) -> bool {
    is_block_exposed(x, y, z)
}

#[wasm_bindgen]
pub fn part1_can_plant_tree_at(x: i32, z: i32) -> bool {
    can_plant_tree_at(x, z)
}

#[wasm_bindgen]
pub fn part1_get_facility_pad_json(facility_id: &str) -> Result<String, JsValue> {
    serialize_json(&get_facility_pad(facility_id))
}

#[wasm_bindgen]
pub fn part1_solve_top_speed(cd: f64, power_watts: f64) -> f64 {
    solve_top_speed(cd, power_watts)
}

#[wasm_bindgen]
pub fn part1_garage_circuits_json() -> Result<String, JsValue> {
    serialize_json(&*GARAGE_CIRCUITS)
}

#[wasm_bindgen]
pub fn part1_garage_presets_json() -> Result<String, JsValue> {
    serialize_json(&*SETUP_PRESETS)
}

#[wasm_bindgen]
pub fn part1_simulate_vehicle_setup_json(
    setup_json: &str,
    circuit_json: &str,
) -> Result<String, JsValue> {
    let setup: VehicleSetupParameters = serde_json::from_str(setup_json).map_err(to_js_err)?;
    let circuit: CircuitSetupTarget = serde_json::from_str(circuit_json).map_err(to_js_err)?;
    serialize_json(&simulate_vehicle_setup(&setup, &circuit))
}

#[wasm_bindgen]
pub fn part1_canonical_strategy_plans_json() -> Result<String, JsValue> {
    serialize_json(&*CANONICAL_STRATEGY_PLANS)
}

fn simulate_strategy_laps_json_str(
    stints_json: &str,
    env_json: Option<&str>,
) -> Result<String, String> {
    let stints: Vec<StintPlan> = serde_json::from_str(stints_json).map_err(|e| e.to_string())?;
    let env: StrategyEnvironment = match env_json {
        Some(raw) => serde_json::from_str(raw).map_err(|e| e.to_string())?,
        None => MONZA_DEFAULT_ENVIRONMENT.clone(),
    };
    let laps = try_simulate_strategy_laps(&stints, &env)?;
    serialize_json_str(&laps)
}

#[wasm_bindgen]
pub fn part1_simulate_strategy_laps_json(
    stints_json: &str,
    env_json: Option<String>,
) -> Result<String, JsValue> {
    simulate_strategy_laps_json_str(stints_json, env_json.as_deref()).map_err(to_js_err)
}

fn run_monte_carlo_strategy_json_str(
    strategy_json: &str,
    env_json: Option<&str>,
    iterations: Option<u32>,
) -> Result<String, String> {
    let strategy: RaceStrategyPlan =
        serde_json::from_str(strategy_json).map_err(|e| e.to_string())?;
    let env: StrategyEnvironment = match env_json {
        Some(raw) => serde_json::from_str(raw).map_err(|e| e.to_string())?,
        None => MONZA_DEFAULT_ENVIRONMENT.clone(),
    };
    let summary =
        try_run_monte_carlo_race_simulation(&strategy, &env, iterations.unwrap_or(300) as usize)?;
    serialize_json_str(&summary)
}

#[wasm_bindgen]
pub fn part1_run_monte_carlo_strategy_json(
    strategy_json: &str,
    env_json: Option<String>,
    iterations: Option<u32>,
) -> Result<String, JsValue> {
    run_monte_carlo_strategy_json_str(strategy_json, env_json.as_deref(), iterations)
        .map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_validate_telemetry_schema_json(data_json: &str) -> Result<String, JsValue> {
    let data: serde_json::Value = serde_json::from_str(data_json).map_err(to_js_err)?;
    serialize_json(&validate_telemetry_schema(&data))
}

#[wasm_bindgen]
pub fn part1_compute_lap_summary_json(
    state_json: &str,
    samples_json: &str,
) -> Result<String, JsValue> {
    let state: DriveState = serde_json::from_str(state_json).map_err(to_js_err)?;
    let samples: Vec<TelemetrySample> = serde_json::from_str(samples_json).map_err(to_js_err)?;
    serialize_json(&compute_lap_summary(&state, &samples))
}

fn create_lap_record_json_str(
    state_json: &str,
    samples_json: &str,
    source: Option<&str>,
    session_id: Option<String>,
    created_at: Option<String>,
) -> Result<String, String> {
    let state: DriveState = serde_json::from_str(state_json).map_err(|e| e.to_string())?;
    let samples: Vec<TelemetrySample> =
        serde_json::from_str(samples_json).map_err(|e| e.to_string())?;
    let src = match source {
        None | Some("visitor") => LapSource::Visitor,
        Some("reference") => LapSource::Reference,
        Some("hypothetical") => LapSource::Hypothetical,
        Some(other) => return Err(format!("Unknown lap source: {other}")),
    };
    serialize_json_str(&create_lap_record(
        &state, &samples, src, session_id, created_at,
    ))
}

#[wasm_bindgen]
pub fn part1_create_lap_record_json(
    state_json: &str,
    samples_json: &str,
    source: Option<String>,
    session_id: Option<String>,
    created_at: Option<String>,
) -> Result<String, JsValue> {
    create_lap_record_json_str(
        state_json,
        samples_json,
        source.as_deref(),
        session_id,
        created_at,
    )
    .map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_analyze_corners_json(
    samples_json: &str,
    ref_samples_json: Option<String>,
) -> Result<String, JsValue> {
    let samples: Vec<TelemetrySample> = serde_json::from_str(samples_json).map_err(to_js_err)?;
    let ref_samples: Option<Vec<TelemetrySample>> = match ref_samples_json {
        Some(raw) => Some(serde_json::from_str(&raw).map_err(to_js_err)?),
        None => None,
    };
    serialize_json(&analyze_corners(&samples, ref_samples.as_deref()))
}

fn solve_distance_aligned_deltas_json_str(
    visitor_samples_json: &str,
    ref_samples_json: &str,
    steps: Option<u32>,
) -> Result<String, String> {
    let step_count = steps.unwrap_or(100);
    if step_count == 0 || (step_count as usize) > MAX_DISTANCE_ALIGNED_STEPS {
        return Err(format!(
            "steps must be in 1..={MAX_DISTANCE_ALIGNED_STEPS}, got {step_count}"
        ));
    }
    let visitor: Vec<TelemetrySample> =
        serde_json::from_str(visitor_samples_json).map_err(|e| e.to_string())?;
    let reference: Vec<TelemetrySample> =
        serde_json::from_str(ref_samples_json).map_err(|e| e.to_string())?;
    serialize_json_str(&solve_distance_aligned_deltas(
        &visitor,
        &reference,
        step_count as usize,
    ))
}

#[wasm_bindgen]
pub fn part1_solve_distance_aligned_deltas_json(
    visitor_samples_json: &str,
    ref_samples_json: &str,
    steps: Option<u32>,
) -> Result<String, JsValue> {
    solve_distance_aligned_deltas_json_str(visitor_samples_json, ref_samples_json, steps)
        .map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_analyze_sectors_json(
    visitor_sectors_json: &str,
    ref_sectors_json: &str,
) -> Result<String, JsValue> {
    let visitor: Vec<f64> = serde_json::from_str(visitor_sectors_json).map_err(to_js_err)?;
    let reference: Vec<f64> = serde_json::from_str(ref_sectors_json).map_err(to_js_err)?;
    serialize_json(&analyze_sectors(&visitor, &reference))
}

fn generate_actionable_insights_json_str(
    corners_json: &str,
    sectors_json: &str,
    total_delta: f64,
    collisions: u32,
) -> Result<String, String> {
    if !total_delta.is_finite() {
        return Err("total_delta must be finite".to_string());
    }
    let corners: Vec<CornerTelemetryMetrics> =
        serde_json::from_str(corners_json).map_err(|e| e.to_string())?;
    let sectors: Vec<SectorAnalysisResult> =
        serde_json::from_str(sectors_json).map_err(|e| e.to_string())?;
    serialize_json_str(&generate_actionable_insights(
        &corners,
        &sectors,
        total_delta,
        collisions,
    ))
}

#[wasm_bindgen]
pub fn part1_generate_actionable_insights_json(
    corners_json: &str,
    sectors_json: &str,
    total_delta: f64,
    collisions: u32,
) -> Result<String, JsValue> {
    generate_actionable_insights_json_str(corners_json, sectors_json, total_delta, collisions)
        .map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_perform_complete_lap_analysis_json(
    visitor_lap_json: &str,
    reference_lap_json: &str,
) -> Result<String, JsValue> {
    let visitor: LapRecord = serde_json::from_str(visitor_lap_json).map_err(to_js_err)?;
    let reference: LapRecord = serde_json::from_str(reference_lap_json).map_err(to_js_err)?;
    serialize_json(&perform_complete_lap_analysis(&visitor, &reference))
}

#[wasm_bindgen]
pub fn part1_simulate_what_if_scenario_json(
    base_lap_json: &str,
    config_json: &str,
    session_id: Option<String>,
    created_at: Option<String>,
) -> Result<String, JsValue> {
    let base_lap: LapRecord = serde_json::from_str(base_lap_json).map_err(to_js_err)?;
    let config: EngineeringScenarioConfig = serde_json::from_str(config_json).map_err(to_js_err)?;
    serialize_json(&simulate_what_if_scenario(
        &base_lap, &config, session_id, created_at,
    ))
}

fn compute_telemetry_correlation_json_str(
    sim_samples_json: &str,
    profile_id: Option<&str>,
) -> Result<String, String> {
    let sim_samples: Vec<TelemetrySample> =
        serde_json::from_str(sim_samples_json).map_err(|e| e.to_string())?;
    let profile = match profile_id {
        None | Some("monza-2024") => &*MONZA_2024_PROFILE,
        Some("silverstone-2024") => &*SILVERSTONE_2024_PROFILE,
        Some(other) => return Err(format!("Unknown telemetry profile id: {other}")),
    };
    serialize_json_str(&compute_telemetry_correlation(&sim_samples, profile))
}

#[wasm_bindgen]
pub fn part1_compute_telemetry_correlation_json(
    sim_samples_json: &str,
    profile_id: Option<String>,
) -> Result<String, JsValue> {
    compute_telemetry_correlation_json_str(sim_samples_json, profile_id.as_deref())
        .map_err(to_js_err)
}

#[wasm_bindgen]
pub fn part1_get_ghost_lap_reference_json() -> Result<String, JsValue> {
    serialize_json(get_ghost_lap_reference())
}

#[wasm_bindgen]
pub fn part1_sample_ghost_car_at_progress_json(progress: f64) -> Result<String, JsValue> {
    serialize_json(&sample_ghost_car_at_progress(progress))
}

#[wasm_bindgen]
pub fn part1_compute_ghost_lap_delta_json(
    player_time: f64,
    player_progress: f64,
    player_speed: f64,
) -> Result<String, JsValue> {
    serialize_json(&compute_ghost_lap_delta(
        player_time,
        player_progress,
        player_speed,
    ))
}

#[wasm_bindgen]
pub fn part1_canonical_circuits_json() -> Result<String, JsValue> {
    serialize_json(canonical_circuits())
}

fn evaluate_circuit_json_str(id: &str, inputs_json: &str) -> Result<String, String> {
    let inputs: BTreeMap<String, bool> =
        serde_json::from_str(inputs_json).map_err(|e| e.to_string())?;
    let Some(eval) = evaluate_circuit(id, &inputs) else {
        return Err(format!("Unknown silicon circuit id: {id}"));
    };
    serde_json::to_string(&serde_json::json!({
        "outputs": eval.outputs,
        "internalSignals": eval.internal_signals,
    }))
    .map_err(|e| e.to_string())
}

#[wasm_bindgen]
pub fn part1_evaluate_circuit_json(id: &str, inputs_json: &str) -> Result<String, JsValue> {
    evaluate_circuit_json_str(id, inputs_json).map_err(to_js_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_wasm_json_wrappers_roundtrip() {
        let drive_json = part1_new_drive_json().unwrap();
        let step_json = part1_step_drive_json(
            &drive_json,
            r#"{"throttle":1,"brake":0,"steering":0.5}"#,
            None,
        )
        .unwrap();
        assert!(step_json.contains("\"speed\""));
        let silicon_json = part1_evaluate_circuit_json(
            "abs-interlock",
            r#"{"wheelSlip":true,"brakeDepressed":true,"vehicleSpeed":true}"#,
        )
        .unwrap();
        assert!(silicon_json.contains("\"absPumpActive\":true"));
        assert!(evaluate_circuit_json_str("unknown", "{}").is_err());
    }

    #[test]
    fn part1_wasm_boundary_guards_and_actionable_insights() {
        // 1. Empty stints & unbounded total_laps / iterations guards
        assert!(simulate_strategy_laps_json_str("[]", None).is_err());
        let empty_strategy = serde_json::json!({
            "id": "empty",
            "name": "Empty",
            "tagline": "",
            "description": "",
            "stints": []
        })
        .to_string();
        assert!(run_monte_carlo_strategy_json_str(&empty_strategy, None, Some(10)).is_err());

        let valid_strategy = serde_json::to_string(&CANONICAL_STRATEGY_PLANS[0]).unwrap();
        let valid_stints = serde_json::to_string(&CANONICAL_STRATEGY_PLANS[0].stints).unwrap();
        let mut bad_env = MONZA_DEFAULT_ENVIRONMENT.clone();
        bad_env.total_laps = 0;
        let zero_laps_env = serde_json::to_string(&bad_env).unwrap();
        assert!(simulate_strategy_laps_json_str(&valid_stints, Some(&zero_laps_env)).is_err());

        bad_env.total_laps = 1_001;
        let huge_laps_env = serde_json::to_string(&bad_env).unwrap();
        assert!(simulate_strategy_laps_json_str(&valid_stints, Some(&huge_laps_env)).is_err());
        assert!(
            run_monte_carlo_strategy_json_str(&valid_strategy, Some(&huge_laps_env), Some(10))
                .is_err()
        );
        assert!(run_monte_carlo_strategy_json_str(&valid_strategy, None, Some(0)).is_err());
        assert!(run_monte_carlo_strategy_json_str(&valid_strategy, None, Some(100_001)).is_err());
        assert!(run_monte_carlo_strategy_json_str(&valid_strategy, None, Some(10)).is_ok());

        // 2. Movement delta finiteness & upper bound guards
        assert!(resolve_movement_json_str(0.0, 0.0, f64::INFINITY, 0.0, 0.38).is_err());
        assert!(resolve_movement_json_str(f64::NAN, 0.0, 1.0, 0.0, 0.38).is_err());
        assert!(resolve_movement_json_str(0.0, 0.0, 1e9, 0.0, 0.38).is_err());
        assert!(resolve_movement_json_str(0.0, 0.0, 1.0, 0.0, -0.1).is_err());
        assert!(resolve_movement_json_str(0.0, 0.0, 1.0, 0.0, 0.38).is_ok());

        // 3. Distance-aligned delta steps bounds (0, u32::MAX, 10_001 rejected)
        let ref_lap = generate_reference();
        let samples_json = serde_json::to_string(&ref_lap.samples).unwrap();
        assert!(
            solve_distance_aligned_deltas_json_str(&samples_json, &samples_json, Some(0)).is_err()
        );
        assert!(
            solve_distance_aligned_deltas_json_str(&samples_json, &samples_json, Some(u32::MAX))
                .is_err()
        );
        assert!(
            solve_distance_aligned_deltas_json_str(&samples_json, &samples_json, Some(10_001))
                .is_err()
        );
        assert!(
            solve_distance_aligned_deltas_json_str(&samples_json, &samples_json, Some(20)).is_ok()
        );

        // 4. Block exposure i32::MIN / i32::MAX overflow guard
        assert!(part1_is_block_exposed(i32::MIN, 0, i32::MAX));
        assert!(part1_is_block_exposed(i32::MAX, -1, i32::MIN));

        // 5. Explicit error on unknown LapSource & telemetry profile_id
        let state_json = serde_json::to_string(&ref_lap.state).unwrap();
        assert!(
            create_lap_record_json_str(&state_json, &samples_json, Some("unknown"), None, None)
                .is_err()
        );
        assert!(
            create_lap_record_json_str(&state_json, &samples_json, Some("reference"), None, None)
                .is_ok()
        );
        assert!(compute_telemetry_correlation_json_str(&samples_json, Some("spa-2024")).is_err());
        assert!(
            compute_telemetry_correlation_json_str(&samples_json, Some("silverstone-2024")).is_ok()
        );

        // 6. Actionable insights WASM export wrapper
        let insights = generate_actionable_insights_json_str("[]", "[]", 1.25, 2).unwrap();
        assert!(insights.contains("boundary-collisions"));
        assert!(generate_actionable_insights_json_str("[]", "[]", f64::NAN, 0).is_err());
        assert!(generate_actionable_insights_json_str("{bad", "[]", 0.0, 0).is_err());
    }
}
