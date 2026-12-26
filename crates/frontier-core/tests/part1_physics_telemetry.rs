use frontier_core::audio_targets::driving_sound_targets;
use frontier_core::digital_twin::{
    CANONICAL_UNITS, PRESET_SCENARIOS, SCHEMA_VERSION, analyze_corners, analyze_sectors,
    compute_lap_summary, create_lap_record, generate_actionable_insights,
    perform_complete_lap_analysis, simulate_what_if_scenario, solve_distance_aligned_deltas,
    validate_telemetry_schema,
};
use frontier_core::drive::{
    DriveInput, DriveState, MAX_STEER, TRACK_HALF_WIDTH, TRACK_RADIUS, WALL_CONTACT_SPEED,
    WHEELBASE, generate_reference, new_drive, reference_input, steer_axis, steering_lock,
    steering_travel, step_drive, track_phase,
};
use frontier_core::fast_f1::{
    MONZA_2024_PROFILE, SILVERSTONE_2024_PROFILE, compute_telemetry_correlation,
};
use frontier_core::garage::{
    DEFAULT_SETUP_PARAMETERS, GARAGE_CIRCUITS, SETUP_PRESETS, VehicleSetupParameters,
    simulate_vehicle_setup, solve_top_speed,
};
use frontier_core::ghost_lap::{
    compute_ghost_lap_delta, get_ghost_lap_reference, sample_ghost_car_at_progress,
};
use frontier_core::silicon::{canonical_circuits, evaluate_circuit};
use frontier_core::strategy::{
    CANONICAL_STRATEGY_PLANS, MONZA_DEFAULT_ENVIRONMENT, RaceStrategyPlan, TireCompound,
    run_monte_carlo_race_simulation, simulate_strategy_laps, try_run_monte_carlo_race_simulation,
    try_simulate_strategy_laps,
};
use frontier_core::terrain::{
    CAMPUS_HALF_EXTENT, CAMPUS_ISLAND_RADIUS, PLAYER_CLAMP_RADIUS, POND, TREE_POSITIONS,
    can_plant_tree_at, chunk_coordinate_for, chunk_key, collides_at, depenetrate, get_facility_pad,
    get_terrain_surface_y, is_block_exposed, is_circuit_area, is_facility_area, is_flattened_area,
    is_inside_island, is_path_area, is_pond_area, quantize_hill_height, resolve_movement,
    sample_column,
};
use frontier_core::world_bridge::{
    ActiveFacilityKind, StationPromptPayload, WorldDriveState, WorldTelemetrySnapshot,
};
use frontier_data::FACILITIES;
use serde_json::Value;
use std::collections::BTreeMap;

fn decode_num(v: &Value) -> f64 {
    if let Some(n) = v.as_f64() {
        return n;
    }
    if let Some(obj) = v.as_object()
        && let Some(tag) = obj.get("$num").and_then(|s| s.as_str())
    {
        return match tag {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.0,
            other => panic!("unknown $num tag: {other}"),
        };
    }
    panic!("expected number or $num marker, got {v}");
}

fn decode_json_markers(v: &Value) -> Value {
    match v {
        Value::Array(items) => Value::Array(items.iter().map(decode_json_markers).collect()),
        Value::Object(map) => {
            if map.len() == 1
                && let Some(tag) = map.get("$num").and_then(|s| s.as_str())
            {
                let f = match tag {
                    "NaN" => f64::NAN,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    "-0" => -0.0,
                    _ => return Value::Object(map.clone()),
                };
                return serde_json::Number::from_f64(f)
                    .map(Value::Number)
                    .unwrap_or(Value::Null);
            }
            let out = map
                .iter()
                .map(|(k, val)| (k.clone(), decode_json_markers(val)))
                .collect();
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn assert_approx_f64(actual: f64, expected: f64, tol: f64, ctx: &str) {
    if expected.is_nan() {
        assert!(actual.is_nan(), "{ctx}: expected NaN, got {actual}");
    } else if expected.is_infinite() {
        assert_eq!(actual, expected, "{ctx}: infinity mismatch");
    } else {
        let diff = (actual - expected).abs();
        assert!(
            diff <= tol,
            "{ctx}: actual {actual} vs expected {expected} (diff {diff} > tol {tol})"
        );
    }
}

fn assert_json_approx(actual: &Value, expected: &Value, tol: f64, path: &str) {
    if let Some(obj) = expected.as_object()
        && obj.len() == 1
        && obj.contains_key("$num")
    {
        let exp_num = decode_num(expected);
        let act_num = decode_num(actual);
        assert_approx_f64(act_num, exp_num, tol, path);
        return;
    }
    match (actual, expected) {
        (Value::Null, Value::Null) => {}
        (Value::Bool(a), Value::Bool(b)) => assert_eq!(a, b, "{path}"),
        (Value::String(a), Value::String(b)) => assert_eq!(a, b, "{path}"),
        (Value::Number(a), Value::Number(b)) => {
            let af = a.as_f64().unwrap();
            let bf = b.as_f64().unwrap();
            assert_approx_f64(af, bf, tol, path);
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: array len mismatch");
            for (i, (ai, bi)) in a.iter().zip(b.iter()).enumerate() {
                assert_json_approx(ai, bi, tol, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, bv) in b {
                let av = a
                    .get(k)
                    .unwrap_or_else(|| panic!("{path}: missing key '{k}' in {actual}"));
                assert_json_approx(av, bv, tol, &format!("{path}.{k}"));
            }
        }
        _ => panic!("{path}: mismatched JSON types actual={actual} expected={expected}"),
    }
}

#[test]
fn drive_cockpit_and_frontier_invariants() {
    // Reference reproducibility & lap invariants
    let a = generate_reference();
    let b = generate_reference();
    assert_eq!(a, b);
    assert_eq!(a.state.next_gate, 5);
    assert_eq!(a.state.sectors.len(), 4);
    assert!(a.state.time > 8.0 && a.state.time < 120.0);
    assert!(a.samples.len() > 100);
    assert!(
        a.samples
            .iter()
            .all(|s| (s.x.hypot(s.z) - TRACK_RADIUS).abs() < TRACK_HALF_WIDTH)
    );
    for s in &a.samples {
        assert!(s.yaw.is_finite());
        assert!(s.steering.is_finite());
        assert!(s.brake.is_finite());
        assert!(s.throttle.is_finite());
        assert!(s.timestamp.is_finite());
    }
    assert_eq!(a.samples.last().unwrap().timestamp, a.state.time);

    // Braking, reverse, boundaries finite
    let mut s = new_drive();
    for _ in 0..300 {
        s = step_drive(
            &s,
            DriveInput {
                throttle: 1.0,
                brake: 0.0,
                steering: 0.0,
            },
            None,
        )
        .state;
    }
    assert!(s.speed > 0.0);
    for _ in 0..180 {
        s = step_drive(
            &s,
            DriveInput {
                throttle: 0.0,
                brake: 1.0,
                steering: 0.0,
            },
            None,
        )
        .state;
    }
    assert_eq!(s.speed, 0.0);
    for _ in 0..60 {
        s = step_drive(
            &s,
            DriveInput {
                throttle: -1.0,
                brake: 0.0,
                steering: 1.0,
            },
            None,
        )
        .state;
    }
    assert!(s.speed < 0.0);
    assert!(s.yaw.is_finite());
    assert!(!s.completed);

    // Steering ramp and return toward centre
    let tap = step_drive(
        &new_drive(),
        DriveInput {
            throttle: 0.0,
            brake: 0.0,
            steering: 1.0,
        },
        None,
    )
    .state;
    assert!(tap.steering > 0.0);
    assert!(tap.steering < MAX_STEER * 0.2);
    let mut held = new_drive();
    for _ in 0..120 {
        held = step_drive(
            &held,
            DriveInput {
                throttle: 0.0,
                brake: 0.0,
                steering: 1.0,
            },
            None,
        )
        .state;
    }
    assert!(held.steering > tap.steering * 4.0);
    assert!((held.steering - MAX_STEER).abs() < 1e-9);
    let released = step_drive(
        &held,
        DriveInput {
            throttle: 0.0,
            brake: 0.0,
            steering: 0.0,
        },
        None,
    );
    assert!(released.state.steering < held.steering && released.state.steering > 0.0);
    assert_eq!(released.sample.steering, released.state.steering);
    assert_eq!(released.sample.yaw, released.state.yaw);
    assert_eq!(released.sample.throttle, released.state.throttle);

    // Steering lock falloff & axis
    assert_eq!(steering_lock(0.0), MAX_STEER);
    assert!(steering_lock(10.0) < steering_lock(0.0));
    assert!(steering_lock(22.0) < steering_lock(10.0));
    assert!(steering_lock(22.0) > 0.15);
    assert_eq!(steer_axis(true, false), 1.0);
    assert_eq!(steer_axis(false, true), -1.0);
    assert_eq!(steer_axis(false, false), 0.0);

    // Held key against barrier counts one contact & keeps momentum
    let mut barrier = new_drive();
    for _ in 0..300 {
        barrier = step_drive(
            &barrier,
            DriveInput {
                throttle: 1.0,
                brake: 0.0,
                steering: 0.0,
            },
            None,
        )
        .state;
    }
    assert_eq!(barrier.collisions, 1);
    assert!(barrier.speed > 8.0);
    assert!(barrier.wall_contact);

    // Stationary cannot complete lap
    let mut idle = new_drive();
    for _ in 0..900 {
        idle = step_drive(
            &idle,
            DriveInput {
                throttle: 0.0,
                brake: 0.0,
                steering: 0.0,
            },
            None,
        )
        .state;
    }
    assert_eq!(idle.next_gate, 1);
    assert!(!idle.completed);
    let _ = WHEELBASE;
}

#[test]
fn drive_review_focus_edge_cases() {
    let d0 = new_drive();

    // dt = 0.0
    let zero_dt = step_drive(
        &d0,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: 0.5,
        },
        Some(0.0),
    );
    assert_eq!(zero_dt.state.time, 0.0);
    assert_eq!(zero_dt.state.speed, 0.0);
    assert_eq!(zero_dt.sample.acceleration, 0.0);

    // dt = 1.0 clamped to 1/30
    let big_dt = step_drive(
        &d0,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: 0.5,
        },
        Some(1.0),
    );
    assert!((big_dt.state.time - 1.0 / 30.0).abs() < 1e-12);
    assert!((big_dt.sample.acceleration - 8.0).abs() < 1e-12);

    // NaN & Inf steering match JS clamp semantics without panicking
    let nan_step = step_drive(
        &d0,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: f64::NAN,
        },
        None,
    );
    assert!(nan_step.state.steering.is_nan());
    assert!(nan_step.state.wall_contact);
    assert_eq!(nan_step.state.collisions, 1);

    let inf_step = step_drive(
        &d0,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: f64::INFINITY,
        },
        None,
    );
    assert!(inf_step.state.steering.is_finite());
    assert!(inf_step.state.steering > 0.0);

    // 2*PI -> 0 phase wrap applying WALL_CONTACT_SPEED (0.75) once per contact
    let mut pre_wrap = new_drive();
    pre_wrap.x = -46.65;
    pre_wrap.z = -0.05;
    pre_wrap.yaw = -0.15;
    pre_wrap.speed = 12.0;
    pre_wrap.progress = std::f64::consts::TAU - 0.003;
    let s1 = step_drive(
        &pre_wrap,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: 0.0,
        },
        None,
    );
    let s2 = step_drive(
        &s1.state,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: 0.0,
        },
        None,
    );
    assert!(!s1.state.wall_contact);
    assert!(s1.state.progress > pre_wrap.progress);
    assert!(s2.state.wall_contact);
    assert!(s2.state.progress > s1.state.progress);
    assert_eq!(s2.state.collisions, 1);
    let drag_before_contact =
        0.015 * s1.state.speed * s1.state.speed.abs() + 0.35 * s1.state.speed.signum();
    let expected_pre_contact =
        (s1.state.speed + (8.0 - drag_before_contact) * (1.0 / 60.0)).clamp(-5.0, 22.0);
    assert!((s2.state.speed - expected_pre_contact * WALL_CONTACT_SPEED).abs() < 1e-12);
    // Third step while still scraping barrier does NOT re-apply WALL_CONTACT_SPEED
    let s3 = step_drive(
        &s2.state,
        DriveInput {
            throttle: 1.0,
            brake: 0.0,
            steering: 0.0,
        },
        None,
    );
    assert!(s3.state.wall_contact);
    assert!(s3.state.progress > s2.state.progress);
    assert_eq!(s3.state.collisions, 1);
    assert!(s3.state.speed > s2.state.speed);
    let _ = (
        WALL_CONTACT_SPEED,
        steering_travel(0.0, 0.55, 0.0, 1.0 / 60.0),
        track_phase(-45.0, 0.0),
        reference_input(&d0),
    );
}

#[test]
fn audio_targets_bounded_for_extreme_and_invalid_inputs() {
    for &speed in &[f64::NAN, f64::INFINITY, -20.0, 0.0, 0.5, 1.0, 10000.0] {
        for &throttle in &[
            f64::NAN,
            f64::INFINITY,
            -10000.0,
            -1.0,
            0.0,
            0.5,
            1.0,
            10000.0,
        ] {
            let sound = driving_sound_targets(speed, throttle);
            assert!(sound.gain >= 0.18 && sound.gain <= 0.36);
            assert!(sound.frequency >= 65.0 && sound.frequency <= 385.0);
            assert!(sound.cutoff >= 300.0 && sound.cutoff <= 2300.0);
        }
    }
    assert!(driving_sound_targets(0.5, 1.0).frequency > driving_sound_targets(0.0, 1.0).frequency);
    assert_eq!(
        driving_sound_targets(0.5, -1.0).gain,
        driving_sound_targets(0.5, 1.0).gain
    );
}

#[test]
fn terrain_model_heights_facilities_doorways_and_depenetration() {
    assert_eq!(get_terrain_surface_y(0.0, 0.0), 1.5);
    assert_eq!(get_terrain_surface_y(POND.x, POND.z), -0.5);
    assert_eq!(get_terrain_surface_y(-12.0, -8.0), 0.5);
    let hill_y = get_terrain_surface_y(25.0, 20.0);
    assert!((0.5..=3.5).contains(&hill_y));

    assert!(is_circuit_area(-24.0, 0.0));
    assert!(!is_circuit_area(0.0, 0.0));
    assert!(is_path_area(-12.0, 5.0));
    assert!(is_facility_area(-12.0, -8.0));

    // All 7 facility pads flatten ground to 0.5 and approaches allow walking to coordinates
    for fac in FACILITIES.iter() {
        let mid_x = (fac.pad[0] + fac.pad[1]) / 2.0;
        let mid_z = (fac.pad[2] + fac.pad[3]) / 2.0;
        assert_eq!(get_terrain_surface_y(mid_x, mid_z), 0.5);
        let ax = fac.approach_position[0];
        let az = fac.approach_position[2];
        assert!(!collides_at(ax, az, 0.38));

        let mut px = ax;
        let mut pz = az;
        let gx = fac.coordinates[0];
        let gz = fac.coordinates[2];
        for _ in 0..400 {
            let dx = gx - px;
            let dz = gz - pz;
            let d = dx.hypot(dz);
            if d < 0.4 {
                break;
            }
            let next = resolve_movement(px, pz, dx / d * 0.1, dz / d * 0.1, 0.38);
            px = next.x;
            pz = next.z;
        }
        assert!(
            (px - gx).hypot(pz - gz) < 0.5,
            "facility {} blocked",
            fac.id
        );
        assert!(!collides_at(px, pz, 0.38));
    }

    // Pit wall doorway cutout allows passing at z in [6.0, 11.0] while solid pit wall blocks at z=2.0
    assert!(!collides_at(-19.0, 8.5, 0.38));
    assert!(collides_at(-19.0, 2.0, 0.38));
    let doorway_stay = depenetrate(-19.0, 8.5, 0.38);
    assert_eq!(doorway_stay.x, -19.0);
    assert_eq!(doorway_stay.z, 8.5);

    // Wall slide & long step anti-tunneling
    let slide = resolve_movement(-12.0, -13.5, 0.0, -1.5, 0.42);
    assert!(slide.z > -14.0);
    let long_step = resolve_movement(-12.0, -10.0, 0.0, -10.0, 0.38);
    assert!(long_step.z > -14.0);

    // Depenetrate frees embedded coordinates
    let freed = resolve_movement(22.0, 12.0, 0.0, 0.5, 0.38);
    assert!(!collides_at(freed.x, freed.z, 0.38));
    let _ = (
        PLAYER_CLAMP_RADIUS < CAMPUS_ISLAND_RADIUS - 1.0,
        PLAYER_CLAMP_RADIUS < CAMPUS_HALF_EXTENT,
        sample_column(0, 0),
        is_block_exposed(0, 0, 0),
        can_plant_tree_at(TREE_POSITIONS[0].0, TREE_POSITIONS[0].1),
        get_facility_pad("garage"),
        is_inside_island(0.0, 0.0),
        is_pond_area(POND.x, POND.z),
        is_flattened_area(0.0, 0.0),
        quantize_hill_height(2.0),
        chunk_coordinate_for(-1.0),
        chunk_key(1, -2),
        depenetrate(22.0, 12.0, 0.38),
    );
}

#[test]
fn garage_vehicle_setup_and_aerodynamics() {
    let speed_low = solve_top_speed(0.68, 750_000.0);
    let speed_high = solve_top_speed(1.22, 750_000.0);
    assert!(speed_low > speed_high);
    assert!(speed_low * 3.6 > 340.0);
    assert!(speed_high * 3.6 < 320.0);

    let monza = GARAGE_CIRCUITS.iter().find(|c| c.id == "monza").unwrap();
    let monza_preset = SETUP_PRESETS
        .iter()
        .find(|p| p.id == "monza_skinny_wing")
        .unwrap();
    let monaco_preset = SETUP_PRESETS
        .iter()
        .find(|p| p.id == "monaco_max_downforce")
        .unwrap();
    let sim_monza = simulate_vehicle_setup(&monza_preset.setup, monza);
    let sim_monaco = simulate_vehicle_setup(&monaco_preset.setup, monza);
    assert!(sim_monza.drag_coefficient_cd < sim_monaco.drag_coefficient_cd);
    assert!(sim_monza.top_speed_kmh > sim_monaco.top_speed_kmh);
    assert!(sim_monaco.lift_coefficient_cl > sim_monza.lift_coefficient_cl);
    assert!(sim_monaco.total_downforce_at_250_n > sim_monza.total_downforce_at_250_n);

    let low_ride = VehicleSetupParameters {
        front_ride_height_mm: 20.0,
        front_spring_rate_nmm: 120.0,
        ..DEFAULT_SETUP_PARAMETERS.clone()
    };
    let porpoise_res = simulate_vehicle_setup(&low_ride, monza);
    assert_eq!(
        format!("{:?}", porpoise_res.porpoising_risk).to_lowercase(),
        "severe"
    );

    let oversteer_setup = VehicleSetupParameters {
        front_wing_angle_deg: 45.0,
        rear_wing_angle_deg: 15.0,
        ..DEFAULT_SETUP_PARAMETERS.clone()
    };
    let sim_oversteer = simulate_vehicle_setup(&oversteer_setup, monza);
    assert!(sim_oversteer.aero_balance_pct > 44.0);
    assert_eq!(
        format!("{:?}", sim_oversteer.handling_characteristic).to_lowercase(),
        "oversteer"
    );

    let understeer_setup = VehicleSetupParameters {
        front_wing_angle_deg: 10.0,
        rear_wing_angle_deg: 55.0,
        ..DEFAULT_SETUP_PARAMETERS.clone()
    };
    let sim_understeer = simulate_vehicle_setup(&understeer_setup, monza);
    assert!(sim_understeer.aero_balance_pct < 41.5);
    assert_eq!(
        format!("{:?}", sim_understeer.handling_characteristic).to_lowercase(),
        "understeer"
    );

    for preset in SETUP_PRESETS.iter() {
        let circuit = GARAGE_CIRCUITS
            .iter()
            .find(|c| c.id == preset.circuit_id)
            .unwrap_or(&GARAGE_CIRCUITS[0]);
        let sim = simulate_vehicle_setup(&preset.setup, circuit);
        assert!(sim.simulated_lap_time_sec > 60.0 && sim.simulated_lap_time_sec < 150.0);
        assert!(sim.top_speed_kmh >= 280 && sim.top_speed_kmh <= 375);
        assert_eq!(sim.telemetry_speed_curve.len(), 10);
    }
}

#[test]
fn strategy_tire_degradation_and_monte_carlo() {
    let plan = &CANONICAL_STRATEGY_PLANS[0];
    let laps = simulate_strategy_laps(&plan.stints, &MONZA_DEFAULT_ENVIRONMENT);
    assert_eq!(laps.len(), 53);
    assert_eq!(laps[0].fuel_correction_sec, 0.0);
    assert!(laps[52].fuel_correction_sec < -3.0);
    assert!(laps[25].is_pit_in_lap);
    assert_eq!(laps[25].pit_loss_sec, 22.5);
    for i in 1..laps.len() {
        assert!(laps[i].cumulative_time_sec > laps[i - 1].cumulative_time_sec);
    }

    let soft = vec![frontier_core::strategy::StintPlan {
        compound: TireCompound::Soft,
        start_lap: 1,
        end_lap: 25,
    }];
    let hard = vec![frontier_core::strategy::StintPlan {
        compound: TireCompound::Hard,
        start_lap: 1,
        end_lap: 25,
    }];
    let soft_laps = simulate_strategy_laps(&soft, &MONZA_DEFAULT_ENVIRONMENT);
    let hard_laps = simulate_strategy_laps(&hard, &MONZA_DEFAULT_ENVIRONMENT);
    assert!(soft_laps[0].raw_pace_sec < hard_laps[0].raw_pace_sec);
    assert!(soft_laps[21].tire_degradation_sec > hard_laps[21].tire_degradation_sec);

    for strategy in CANONICAL_STRATEGY_PLANS.iter() {
        let summary = run_monte_carlo_race_simulation(strategy, &MONZA_DEFAULT_ENVIRONMENT, 100);
        assert_eq!(summary.strategy_id, strategy.id);
        assert!(summary.stochastic_std_dev_sec > 0.0);
        assert!(summary.stochastic_best_time_sec <= summary.stochastic_mean_time_sec);
        assert!(summary.stochastic_worst_time_sec >= summary.stochastic_mean_time_sec);
        assert!((5..=95).contains(&summary.win_probability_pct));
        assert_eq!(summary.pit_stops_count, strategy.stints.len() - 1);
    }
}

#[test]
fn digital_twin_fast_f1_ghost_lap_and_silicon() {
    assert_eq!(SCHEMA_VERSION, 2);
    assert_eq!(CANONICAL_UNITS.speed, "m/s");

    let raw_ref = generate_reference();
    let rec = create_lap_record(
        &raw_ref.state,
        &raw_ref.samples,
        frontier_core::drive::LapSource::Reference,
        Some("DT-UNIT-001".to_string()),
        Some("2026-12-24T00:00:00.000Z".to_string()),
    );
    let rec_val = serde_json::to_value(&rec).unwrap();
    assert!(validate_telemetry_schema(&rec_val).valid);
    assert!(!validate_telemetry_schema(&Value::Null).valid);
    assert!(!validate_telemetry_schema(&serde_json::json!({})).valid);
    assert!(!validate_telemetry_schema(&serde_json::json!({"schemaVersion": 99})).valid);

    let summary = compute_lap_summary(&raw_ref.state, &raw_ref.samples);
    assert!(summary.valid);
    assert_eq!(summary.sample_count, raw_ref.samples.len());

    let corners = analyze_corners(&raw_ref.samples, Some(&raw_ref.samples));
    assert_eq!(corners.len(), 4);
    let deltas = solve_distance_aligned_deltas(&raw_ref.samples, &raw_ref.samples, 100);
    assert_eq!(deltas.len(), 101);
    let sectors = analyze_sectors(&[18.5, 18.2, 19.0, 18.1], &[18.0, 18.0, 18.0, 18.0]);
    assert_eq!(sectors.len(), 4);
    assert_eq!(sectors[0].delta_s, 0.5);
    let insights = generate_actionable_insights(&corners, &sectors, 0.0, 0);
    assert!(!insights.is_empty());
    let analysis = perform_complete_lap_analysis(&rec, &rec);
    assert_eq!(analysis.total_delta_s, 0.0);

    let base_visitor = create_lap_record(
        &raw_ref.state,
        &raw_ref.samples,
        frontier_core::drive::LapSource::Visitor,
        Some("DT-VISITOR".to_string()),
        Some("2026-12-24T00:00:00.000Z".to_string()),
    );
    for sc in PRESET_SCENARIOS.iter() {
        let out = simulate_what_if_scenario(
            &base_visitor,
            sc,
            Some("WHATIF-FIXED".to_string()),
            Some("2026-12-24T00:00:00.000Z".to_string()),
        );
        assert!(out.predicted_lap_time_s.is_finite());
        assert_eq!(
            out.hypothetical_lap.source,
            frontier_core::drive::LapSource::Hypothetical
        );
    }

    let monza_corr = compute_telemetry_correlation(&raw_ref.samples, &MONZA_2024_PROFILE);
    assert!(monza_corr.r_squared >= 0.92);
    assert!(monza_corr.pearson_r >= 0.95);
    assert_eq!(monza_corr.spatial_data_points.len(), 51);
    let silver_corr = compute_telemetry_correlation(&raw_ref.samples, &SILVERSTONE_2024_PROFILE);
    assert!(silver_corr.r_squared >= 0.92);

    let ghost_ref = get_ghost_lap_reference();
    assert!(!ghost_ref.samples.is_empty());
    let g_mid = sample_ghost_car_at_progress(0.5);
    let faster = compute_ghost_lap_delta(g_mid.time - 0.75, 0.5, 15.0);
    assert!(faster.is_ahead);
    assert_eq!(faster.formatted_delta, "-0.75s");
    let slower = compute_ghost_lap_delta(g_mid.time + 1.25, 0.5, 10.0);
    assert!(!slower.is_ahead);
    assert_eq!(slower.formatted_delta, "+1.25s");

    // Silicon circuits & all truth tables
    let circuits = canonical_circuits();
    assert_eq!(circuits.len(), 4);
    for c in circuits {
        for row in &c.truth_table {
            let eval = evaluate_circuit(&c.id, &row.inputs).expect("circuit must evaluate");
            for (k, expected_val) in &row.outputs {
                assert_eq!(eval.outputs.get(k), Some(expected_val));
            }
        }
    }
}

#[test]
fn world_bridge_dto_contracts_roundtrip() {
    let drive = new_drive();
    let w_drive = WorldDriveState::from_drive_state(&drive, true);
    let snap = WorldTelemetrySnapshot {
        timestamp_s: 12.5,
        drive: w_drive,
        ghost_delta_s: Some(-0.42),
        ghost_delta_formatted: Some("-0.42s".to_string()),
        is_ahead_of_ghost: Some(true),
        active_facility: Some(ActiveFacilityKind::Garage),
        sample_count: 100,
    };
    let prompt = StationPromptPayload::from_facility(ActiveFacilityKind::Collaboration, 2.4, true);
    assert_eq!(prompt.facility_id, "collaboration");
    assert!(prompt.in_range);

    let snap_json = serde_json::to_string(&snap).unwrap();
    let snap_back: WorldTelemetrySnapshot = serde_json::from_str(&snap_json).unwrap();
    assert_eq!(snap, snap_back);

    let prompt_json = serde_json::to_string(&prompt).unwrap();
    let prompt_back: StationPromptPayload = serde_json::from_str(&prompt_json).unwrap();
    assert_eq!(prompt, prompt_back);
}

#[test]
fn replay_ts_recorded_part1_cases_jsonl() {
    let raw = include_str!("fixtures/part1_cases.jsonl");
    let mut count = 0usize;
    for (line_idx, line) in raw.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        count += 1;
        let case: Value = serde_json::from_str(line).unwrap();
        let module = case["module"].as_str().unwrap();
        let func = case["fn"].as_str().unwrap();
        let label = case["label"].as_str().unwrap();
        let args = case["args"].as_array().unwrap();
        let expected = &case["expected"];
        let ctx = format!("line {} [{module}.{func}::{label}]", line_idx + 1);

        let actual: Value = match (module, func) {
            ("drive", "newDrive") => serde_json::to_value(new_drive()).unwrap(),
            ("drive", "steeringLock") => {
                let speed = decode_num(&args[0]);
                let res = steering_lock(speed);
                if res.is_nan() {
                    serde_json::json!({ "$num": "NaN" })
                } else {
                    serde_json::to_value(res).unwrap()
                }
            }
            ("drive", "steeringTravel") => {
                let res = steering_travel(
                    decode_num(&args[0]),
                    decode_num(&args[1]),
                    decode_num(&args[2]),
                    decode_num(&args[3]),
                );
                if res.is_nan() {
                    serde_json::json!({ "$num": "NaN" })
                } else {
                    serde_json::to_value(res).unwrap()
                }
            }
            ("drive", "steerAxis") => serde_json::to_value(steer_axis(
                args[0].as_bool().unwrap(),
                args[1].as_bool().unwrap(),
            ))
            .unwrap(),
            ("drive", "trackPhase") => {
                serde_json::to_value(track_phase(decode_num(&args[0]), decode_num(&args[1])))
                    .unwrap()
            }
            ("drive", "stepDrive") => {
                let prev: DriveState =
                    serde_json::from_value(decode_json_markers(&args[0])).unwrap();
                let inp = DriveInput {
                    throttle: decode_num(&args[1]["throttle"]),
                    brake: decode_num(&args[1]["brake"]),
                    steering: decode_num(&args[1]["steering"]),
                };
                let dt = Some(decode_num(&args[2]));
                let out = step_drive(&prev, inp, dt);
                // Re-encode any NaN fields for comparison
                fn encode_nan(v: Value) -> Value {
                    match v {
                        Value::Null => serde_json::json!({ "$num": "NaN" }),
                        Value::Array(a) => Value::Array(a.into_iter().map(encode_nan).collect()),
                        Value::Object(m) => {
                            Value::Object(m.into_iter().map(|(k, v)| (k, encode_nan(v))).collect())
                        }
                        other => other,
                    }
                }
                let raw_val = serde_json::to_value(out).unwrap();
                if label == "nan_steering" {
                    encode_nan(raw_val)
                } else {
                    raw_val
                }
            }
            ("drive", "stepDrive_sustained_barrier") => {
                let steps = args[0].as_u64().unwrap();
                let mut s = new_drive();
                for _ in 0..steps {
                    s = step_drive(
                        &s,
                        DriveInput {
                            throttle: 1.0,
                            brake: 0.0,
                            steering: 0.0,
                        },
                        None,
                    )
                    .state;
                }
                serde_json::to_value(s).unwrap()
            }
            ("drive", "generateReference") => {
                let r = generate_reference();
                serde_json::json!({
                    "state": r.state,
                    "sampleCount": r.samples.len(),
                    "firstSample": r.samples[0],
                    "midSample": r.samples[r.samples.len() / 2],
                    "lastSample": r.samples[r.samples.len() - 1],
                })
            }
            ("drive", "referenceInput") => {
                let s: DriveState = serde_json::from_value(args[0].clone()).unwrap();
                serde_json::to_value(reference_input(&s)).unwrap()
            }
            ("audio", "drivingSoundTargets") => {
                let res = driving_sound_targets(decode_num(&args[0]), decode_num(&args[1]));
                serde_json::to_value(res).unwrap()
            }
            ("terrain", "sampleColumn") => serde_json::to_value(sample_column(
                args[0].as_i64().unwrap() as i32,
                args[1].as_i64().unwrap() as i32,
            ))
            .unwrap(),
            ("terrain", "isCircuitArea") => serde_json::to_value(is_circuit_area(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "isPathArea") => serde_json::to_value(is_path_area(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "isFacilityArea") => serde_json::to_value(is_facility_area(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "isInsideIsland") => serde_json::to_value(is_inside_island(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "isPondArea") => serde_json::to_value(is_pond_area(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "isFlattenedArea") => serde_json::to_value(is_flattened_area(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "getTerrainSurfaceY") => serde_json::to_value(get_terrain_surface_y(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "quantizeHillHeight") => {
                serde_json::to_value(quantize_hill_height(args[0].as_f64().unwrap())).unwrap()
            }
            ("terrain", "isBlockExposed") => serde_json::to_value(is_block_exposed(
                args[0].as_i64().unwrap() as i32,
                args[1].as_i64().unwrap() as i32,
                args[2].as_i64().unwrap() as i32,
            ))
            .unwrap(),
            ("terrain", "canPlantTreeAt") => serde_json::to_value(can_plant_tree_at(
                args[0].as_i64().unwrap() as i32,
                args[1].as_i64().unwrap() as i32,
            ))
            .unwrap(),
            ("terrain", "resolveMovement") => serde_json::to_value(resolve_movement(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
                args[2].as_f64().unwrap(),
                args[3].as_f64().unwrap(),
                args[4].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "collidesAt") => serde_json::to_value(collides_at(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
                args[2].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "depenetrate") => serde_json::to_value(depenetrate(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
                args[2].as_f64().unwrap(),
            ))
            .unwrap(),
            ("terrain", "getFacilityPad") => {
                serde_json::to_value(get_facility_pad(args[0].as_str().unwrap())).unwrap()
            }
            ("terrain", "chunkCoordinateFor") => {
                serde_json::to_value(chunk_coordinate_for(args[0].as_f64().unwrap())).unwrap()
            }
            ("terrain", "chunkKey") => serde_json::to_value(chunk_key(
                args[0].as_i64().unwrap() as i32,
                args[1].as_i64().unwrap() as i32,
            ))
            .unwrap(),
            ("garage", "solveTopSpeed") => serde_json::to_value(solve_top_speed(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
            ))
            .unwrap(),
            ("garage", "simulateVehicleSetup") => {
                let setup: VehicleSetupParameters =
                    serde_json::from_value(args[0].clone()).unwrap();
                let circuit: frontier_core::garage::CircuitSetupTarget =
                    serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(simulate_vehicle_setup(&setup, &circuit)).unwrap()
            }
            ("strategy", "simulateStrategyLaps") => {
                let stints: Vec<frontier_core::strategy::StintPlan> =
                    serde_json::from_value(args[0].clone()).unwrap();
                let env: frontier_core::strategy::StrategyEnvironment =
                    serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(simulate_strategy_laps(&stints, &env)).unwrap()
            }
            ("strategy", "runMonteCarloRaceSimulation") => {
                let plan: frontier_core::strategy::RaceStrategyPlan =
                    serde_json::from_value(args[0].clone()).unwrap();
                let env: frontier_core::strategy::StrategyEnvironment =
                    serde_json::from_value(args[1].clone()).unwrap();
                let iters = args[2].as_u64().unwrap() as usize;
                serde_json::to_value(run_monte_carlo_race_simulation(&plan, &env, iters)).unwrap()
            }
            ("digital_twin", "validateTelemetrySchema") => {
                serde_json::to_value(validate_telemetry_schema(&args[0])).unwrap()
            }
            ("digital_twin", "computeLapSummary") => {
                let st: DriveState = serde_json::from_value(args[0].clone()).unwrap();
                let samples: Vec<frontier_core::drive::TelemetrySample> =
                    serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(compute_lap_summary(&st, &samples)).unwrap()
            }
            ("digital_twin", "analyzeCorners") => {
                let samples: Vec<frontier_core::drive::TelemetrySample> =
                    serde_json::from_value(args[0].clone()).unwrap();
                let ref_samples: Vec<frontier_core::drive::TelemetrySample> =
                    serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(analyze_corners(&samples, Some(&ref_samples))).unwrap()
            }
            ("digital_twin", "solveDistanceAlignedDeltas") => {
                let vs: Vec<frontier_core::drive::TelemetrySample> =
                    serde_json::from_value(args[0].clone()).unwrap();
                let rs: Vec<frontier_core::drive::TelemetrySample> =
                    serde_json::from_value(args[1].clone()).unwrap();
                let steps = args[2].as_u64().unwrap() as usize;
                serde_json::to_value(solve_distance_aligned_deltas(&vs, &rs, steps)).unwrap()
            }
            ("digital_twin", "analyzeSectors") => {
                let vs: Vec<f64> = serde_json::from_value(args[0].clone()).unwrap();
                let rs: Vec<f64> = serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(analyze_sectors(&vs, &rs)).unwrap()
            }
            ("digital_twin", "generateActionableInsights") => {
                let corners: Vec<frontier_core::digital_twin::CornerTelemetryMetrics> =
                    serde_json::from_value(args[0].clone()).unwrap();
                let sectors: Vec<frontier_core::digital_twin::SectorAnalysisResult> =
                    serde_json::from_value(args[1].clone()).unwrap();
                let td = args[2].as_f64().unwrap();
                let cols = args[3].as_u64().unwrap() as u32;
                serde_json::to_value(generate_actionable_insights(&corners, &sectors, td, cols))
                    .unwrap()
            }
            ("digital_twin", "performCompleteLapAnalysis") => {
                let vl: frontier_core::digital_twin::LapRecord =
                    serde_json::from_value(args[0].clone()).unwrap();
                let rl: frontier_core::digital_twin::LapRecord =
                    serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(perform_complete_lap_analysis(&vl, &rl)).unwrap()
            }
            ("digital_twin", "simulateWhatIfScenario") => {
                let vl: frontier_core::digital_twin::LapRecord =
                    serde_json::from_value(args[0].clone()).unwrap();
                let sc: frontier_core::digital_twin::EngineeringScenarioConfig =
                    serde_json::from_value(args[1].clone()).unwrap();
                let r = simulate_what_if_scenario(
                    &vl,
                    &sc,
                    Some("WHATIF-FIXED".to_string()),
                    Some("2026-12-24T00:00:00.000Z".to_string()),
                );
                serde_json::json!({
                    "scenarioName": r.scenario_name,
                    "category": r.category,
                    "originalLapTimeS": r.original_lap_time_s,
                    "predictedLapTimeS": r.predicted_lap_time_s,
                    "deltaS": r.delta_s,
                    "sectorDeltas": r.sector_deltas,
                    "assumptions": r.assumptions,
                    "tradeOffs": r.trade_offs,
                    "recommendationVerdict": r.recommendation_verdict,
                    "hypotheticalState": r.hypothetical_lap.state,
                    "hypotheticalSummary": r.hypothetical_lap.summary,
                })
            }
            ("fast_f1", "computeTelemetryCorrelation") => {
                let samples: Vec<frontier_core::drive::TelemetrySample> =
                    serde_json::from_value(args[0].clone()).unwrap();
                let prof: frontier_core::fast_f1::FastF1GrandPrixProfile =
                    serde_json::from_value(args[1].clone()).unwrap();
                serde_json::to_value(compute_telemetry_correlation(&samples, &prof)).unwrap()
            }
            ("ghost_lap", "getGhostLapReference") => {
                let r = get_ghost_lap_reference();
                serde_json::json!({
                    "state": r.state,
                    "sampleCount": r.samples.len(),
                })
            }
            ("ghost_lap", "sampleGhostCarAtProgress") => {
                serde_json::to_value(sample_ghost_car_at_progress(args[0].as_f64().unwrap()))
                    .unwrap()
            }
            ("ghost_lap", "computeGhostLapDelta") => serde_json::to_value(compute_ghost_lap_delta(
                args[0].as_f64().unwrap(),
                args[1].as_f64().unwrap(),
                args[2].as_f64().unwrap(),
            ))
            .unwrap(),
            ("silicon", "evaluateCircuit") => {
                let id = args[0].as_str().unwrap();
                let inputs: BTreeMap<String, bool> =
                    serde_json::from_value(args[1].clone()).unwrap();
                let res = evaluate_circuit(id, &inputs).unwrap();
                serde_json::json!({
                    "outputs": res.outputs,
                    "internalSignals": res.internal_signals,
                })
            }
            other => panic!("unhandled case type: {other:?}"),
        };

        // Intentional divergence from upstream 0ac043a TS recording at the exact
        // outer rim radius hypot(x, z) == 52.0: TS used `< TRACK_HALF_WIDTH + 4.5`
        // leaving 12 orphan height-3 dirt-and-grass pillars around the circuit edge.
        // Rust uses `<=` in `is_circuit_area` to flatten those rim columns cleanly.
        match (module, func, label) {
            ("terrain", "sampleColumn", "col_52_0") => {
                assert_json_approx(
                    &actual,
                    &serde_json::json!({"height": 0, "surfaceY": 0.5, "kind": "grass"}),
                    1e-9,
                    &ctx,
                );
                continue;
            }
            ("terrain", "isCircuitArea", "circ_52_0")
            | ("terrain", "isFlattenedArea", "flat_52_0") => {
                assert_json_approx(&actual, &Value::Bool(true), 1e-9, &ctx);
                continue;
            }
            _ => {}
        }

        assert_json_approx(&actual, expected, 1e-9, &ctx);
    }
    assert_eq!(count, 297, "expected all 297 TS-recorded cases to replay");
}

#[test]
fn core_safety_guards_reject_unbounded_or_empty_inputs() {
    assert!(try_simulate_strategy_laps(&[], &MONZA_DEFAULT_ENVIRONMENT).is_err());
    assert!(simulate_strategy_laps(&[], &MONZA_DEFAULT_ENVIRONMENT).is_empty());

    let empty_plan = RaceStrategyPlan {
        id: "empty".to_string(),
        name: "Empty".to_string(),
        tagline: "".to_string(),
        description: "".to_string(),
        stints: Vec::new(),
    };
    assert!(
        try_run_monte_carlo_race_simulation(&empty_plan, &MONZA_DEFAULT_ENVIRONMENT, 10).is_err()
    );
    let fallback_mc = run_monte_carlo_race_simulation(&empty_plan, &MONZA_DEFAULT_ENVIRONMENT, 0);
    assert!(fallback_mc.laps_data.is_empty());

    let inf_move = resolve_movement(0.0, 0.0, f64::INFINITY, 0.0, 0.38);
    assert!((inf_move.x - 0.0).abs() < 1e-12 && (inf_move.z - 0.0).abs() < 1e-12);
    let huge_move = resolve_movement(0.0, 0.0, 1e9, 0.0, 0.38);
    assert!(huge_move.x.is_finite() && huge_move.z.is_finite());

    assert!(is_block_exposed(i32::MIN, 0, i32::MAX));
    assert!(is_block_exposed(i32::MAX, -1, i32::MIN));
    assert!(!can_plant_tree_at(i32::MIN, i32::MAX));

    let ref_lap = generate_reference();
    let zero_steps = solve_distance_aligned_deltas(&ref_lap.samples, &ref_lap.samples, 0);
    assert_eq!(zero_steps.len(), 2);
    assert!((zero_steps[0].progress - 0.0).abs() < 1e-12);
    assert!((zero_steps[1].progress - 1.0).abs() < 1e-12);
    let clamped_steps =
        solve_distance_aligned_deltas(&ref_lap.samples, &ref_lap.samples, usize::MAX);
    assert_eq!(clamped_steps.len(), 10_001);
}
