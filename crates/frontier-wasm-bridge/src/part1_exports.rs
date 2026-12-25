use frontier_core::audio_targets::driving_sound_targets;
use frontier_core::digital_twin::{
    EngineeringScenarioConfig, LapRecord, analyze_corners, analyze_sectors, compute_lap_summary,
    create_lap_record, perform_complete_lap_analysis, simulate_what_if_scenario,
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
    StrategyEnvironment, run_monte_carlo_race_simulation, simulate_strategy_laps,
};
use frontier_core::terrain::{
    can_plant_tree_at, collides_at, depenetrate, get_facility_pad, get_terrain_surface_y,
    is_block_exposed, is_circuit_area, is_facility_area, is_path_area, resolve_movement,
    sample_column,
};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

fn to_js_err(err: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&err.to_string())
}

fn serialize_json<T: serde::Serialize + ?Sized>(val: &T) -> Result<String, JsValue> {
    serde_json::to_string(val).map_err(to_js_err)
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

#[wasm_bindgen]
pub fn part1_resolve_movement_json(
    from_x: f64,
    from_z: f64,
    delta_x: f64,
    delta_z: f64,
    radius: f64,
) -> Result<String, JsValue> {
    serialize_json(&resolve_movement(from_x, from_z, delta_x, delta_z, radius))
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

#[wasm_bindgen]
pub fn part1_simulate_strategy_laps_json(
    stints_json: &str,
    env_json: Option<String>,
) -> Result<String, JsValue> {
    let stints: Vec<StintPlan> = serde_json::from_str(stints_json).map_err(to_js_err)?;
    let env: StrategyEnvironment = match env_json {
        Some(raw) => serde_json::from_str(&raw).map_err(to_js_err)?,
        None => MONZA_DEFAULT_ENVIRONMENT.clone(),
    };
    serialize_json(&simulate_strategy_laps(&stints, &env))
}

#[wasm_bindgen]
pub fn part1_run_monte_carlo_strategy_json(
    strategy_json: &str,
    env_json: Option<String>,
    iterations: Option<u32>,
) -> Result<String, JsValue> {
    let strategy: RaceStrategyPlan = serde_json::from_str(strategy_json).map_err(to_js_err)?;
    let env: StrategyEnvironment = match env_json {
        Some(raw) => serde_json::from_str(&raw).map_err(to_js_err)?,
        None => MONZA_DEFAULT_ENVIRONMENT.clone(),
    };
    serialize_json(&run_monte_carlo_race_simulation(
        &strategy,
        &env,
        iterations.unwrap_or(300) as usize,
    ))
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

#[wasm_bindgen]
pub fn part1_create_lap_record_json(
    state_json: &str,
    samples_json: &str,
    source: Option<String>,
    session_id: Option<String>,
    created_at: Option<String>,
) -> Result<String, JsValue> {
    let state: DriveState = serde_json::from_str(state_json).map_err(to_js_err)?;
    let samples: Vec<TelemetrySample> = serde_json::from_str(samples_json).map_err(to_js_err)?;
    let src = match source.as_deref() {
        Some("reference") => LapSource::Reference,
        Some("hypothetical") => LapSource::Hypothetical,
        _ => LapSource::Visitor,
    };
    serialize_json(&create_lap_record(
        &state, &samples, src, session_id, created_at,
    ))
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

#[wasm_bindgen]
pub fn part1_solve_distance_aligned_deltas_json(
    visitor_samples_json: &str,
    ref_samples_json: &str,
    steps: Option<u32>,
) -> Result<String, JsValue> {
    let visitor: Vec<TelemetrySample> =
        serde_json::from_str(visitor_samples_json).map_err(to_js_err)?;
    let reference: Vec<TelemetrySample> =
        serde_json::from_str(ref_samples_json).map_err(to_js_err)?;
    serialize_json(&solve_distance_aligned_deltas(
        &visitor,
        &reference,
        steps.unwrap_or(100) as usize,
    ))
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

#[wasm_bindgen]
pub fn part1_compute_telemetry_correlation_json(
    sim_samples_json: &str,
    profile_id: Option<String>,
) -> Result<String, JsValue> {
    let sim_samples: Vec<TelemetrySample> =
        serde_json::from_str(sim_samples_json).map_err(to_js_err)?;
    let profile = match profile_id.as_deref() {
        Some("silverstone-2024") => &*SILVERSTONE_2024_PROFILE,
        _ => &*MONZA_2024_PROFILE,
    };
    serialize_json(&compute_telemetry_correlation(&sim_samples, profile))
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
}
