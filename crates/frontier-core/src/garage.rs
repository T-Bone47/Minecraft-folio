use crate::js_math::{format_fixed, js_math_round, round_decimals};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const RHO_AIR: f64 = 1.205;
pub const FRONTAL_AREA: f64 = 1.55;
pub const FIA_MIN_WEIGHT_KG: f64 = 798.0;
pub const TIRE_FRICTION_COEFF: f64 = 1.82;
pub const GRAVITY: f64 = 9.80665;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrsProfile {
    MonzaLowDrag,
    Balanced,
    MonacoHighDownforce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntiRollBarStiffness {
    Soft,
    Medium,
    Stiff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErsDeploymentMode {
    QualifyingHotlap,
    BalancedRace,
    OvertakeBoost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PorpoisingRisk {
    None,
    Moderate,
    Severe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandlingCharacteristic {
    Understeer,
    Neutral,
    Oversteer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitingFactor {
    Aero,
    Mechanical,
    Power,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleSetupParameters {
    pub front_wing_angle_deg: f64,
    pub rear_wing_angle_deg: f64,
    pub gurney_flap_enabled: bool,
    pub drs_profile: DrsProfile,
    pub front_ride_height_mm: f64,
    pub rear_ride_height_mm: f64,
    pub front_spring_rate_nmm: f64,
    pub rear_spring_rate_nmm: f64,
    pub anti_roll_bar_front: AntiRollBarStiffness,
    pub anti_roll_bar_rear: AntiRollBarStiffness,
    pub brake_bias_pct: f64,
    pub differential_on_throttle_pct: f64,
    pub ers_deployment_mode: ErsDeploymentMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitSetupTarget {
    pub id: String,
    pub name: String,
    pub location: String,
    pub lap_distance_meters: f64,
    pub straights_pct: f64,
    pub avg_corner_radius_meters: f64,
    pub track_record_time_sec: f64,
    pub track_record_driver: String,
    pub optimal_aero_balance: f64,
    pub elevation_change_meters: f64,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyCornerSpeed {
    pub corner_name: String,
    pub apex_speed_kmh: i64,
    pub lateral_g: f64,
    pub limiting_factor: LimitingFactor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySpeedCurvePoint {
    pub distance_pct: f64,
    pub speed_kmh: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupSimulationResult {
    pub lift_coefficient_cl: f64,
    pub drag_coefficient_cd: f64,
    pub aero_efficiency_ld: f64,
    pub aero_balance_pct: f64,
    #[serde(rename = "totalDownforceAt250N")]
    pub total_downforce_at_250_n: i64,
    #[serde(rename = "totalDragAt250N")]
    pub total_drag_at_250_n: i64,
    pub top_speed_kmh: i64,
    pub simulated_lap_time_sec: f64,
    pub simulated_lap_time_formatted: String,
    pub delta_to_record_sec: f64,
    pub peak_lateral_g: f64,
    pub peak_braking_g: f64,
    pub porpoising_risk: PorpoisingRisk,
    pub handling_characteristic: HandlingCharacteristic,
    pub mechanical_grip_score: i64,
    pub aerodynamic_grip_score: i64,
    pub power_efficiency_score: i64,
    pub key_corner_speeds: Vec<KeyCornerSpeed>,
    pub telemetry_speed_curve: Vec<TelemetrySpeedCurvePoint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupPreset {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub circuit_id: String,
    pub description: String,
    pub setup: VehicleSetupParameters,
}

pub const DEFAULT_SETUP_PARAMETERS: VehicleSetupParameters = VehicleSetupParameters {
    front_wing_angle_deg: 28.0,
    rear_wing_angle_deg: 34.0,
    gurney_flap_enabled: false,
    drs_profile: DrsProfile::Balanced,
    front_ride_height_mm: 30.0,
    rear_ride_height_mm: 80.0,
    front_spring_rate_nmm: 175.0,
    rear_spring_rate_nmm: 135.0,
    anti_roll_bar_front: AntiRollBarStiffness::Medium,
    anti_roll_bar_rear: AntiRollBarStiffness::Medium,
    brake_bias_pct: 56.0,
    differential_on_throttle_pct: 75.0,
    ers_deployment_mode: ErsDeploymentMode::QualifyingHotlap,
};

pub static GARAGE_CIRCUITS: LazyLock<Vec<CircuitSetupTarget>> = LazyLock::new(|| {
    vec![
        CircuitSetupTarget {
            id: "monza".to_string(),
            name: "Autodromo Nazionale Monza".to_string(),
            location: "Monza, Italy".to_string(),
            lap_distance_meters: 5793.0,
            straights_pct: 0.78,
            avg_corner_radius_meters: 140.0,
            track_record_time_sec: 81.432,
            track_record_driver: "Rubens Barrichello (1:21.046) / 2024 Pole 1:19.327".to_string(),
            optimal_aero_balance: 42.5,
            elevation_change_meters: 12.8,
            description: "The Temple of Speed. Long straights punctuated by violent braking chicanes. Low drag is critical; excessive wing destroys straight-line overtaking.".to_string(),
        },
        CircuitSetupTarget {
            id: "silverstone".to_string(),
            name: "Silverstone Circuit".to_string(),
            location: "Northamptonshire, UK".to_string(),
            lap_distance_meters: 5891.0,
            straights_pct: 0.62,
            avg_corner_radius_meters: 110.0,
            track_record_time_sec: 87.097,
            track_record_driver: "Max Verstappen (1:27.097) / 2020".to_string(),
            optimal_aero_balance: 44.2,
            elevation_change_meters: 11.3,
            description: "High-speed aerodynamic temple (Maggotts, Becketts, Chapel, Copse). Demands peak aerodynamic efficiency (L/D) and rigid platform stability under sustained 5G lateral loading.".to_string(),
        },
        CircuitSetupTarget {
            id: "monaco".to_string(),
            name: "Circuit de Monaco".to_string(),
            location: "Monte Carlo, Monaco".to_string(),
            lap_distance_meters: 3337.0,
            straights_pct: 0.38,
            avg_corner_radius_meters: 45.0,
            track_record_time_sec: 72.909,
            track_record_driver: "Lewis Hamilton (1:12.909) / 2021".to_string(),
            optimal_aero_balance: 46.0,
            elevation_change_meters: 42.0,
            description: "Tight, twisting street circuit. Drag penalty is virtually zero. Maximum downforce, soft mechanical compliance over bumps, and rapid front turn-in response are paramount.".to_string(),
        },
        CircuitSetupTarget {
            id: "spa".to_string(),
            name: "Circuit de Spa-Francorchamps".to_string(),
            location: "Stavelot, Belgium".to_string(),
            lap_distance_meters: 7004.0,
            straights_pct: 0.68,
            avg_corner_radius_meters: 95.0,
            track_record_time_sec: 106.286,
            track_record_driver: "Valtteri Bottas (1:46.286) / 2018".to_string(),
            optimal_aero_balance: 43.8,
            elevation_change_meters: 102.5,
            description: "The ultimate compromise track. Sector 1 (Kemmel Straight) and Sector 3 require low drag; Sector 2 (Pouhon, Stavelot) demands high downforce.".to_string(),
        },
    ]
});

pub static SETUP_PRESETS: LazyLock<Vec<SetupPreset>> = LazyLock::new(|| {
    vec![
        SetupPreset {
            id: "monza_skinny_wing".to_string(),
            name: "Monza Vmax Trim".to_string(),
            tagline: "Skinny wings, ultra-low drag, 355+ km/h top speed".to_string(),
            circuit_id: "monza".to_string(),
            description: "Aggressive low-angle front and rear wings configured for minimal drag coefficient (Cd ~ 0.68). High top speed on Rettifilo straight.".to_string(),
            setup: VehicleSetupParameters {
                front_wing_angle_deg: 14.0,
                rear_wing_angle_deg: 18.0,
                gurney_flap_enabled: false,
                drs_profile: DrsProfile::MonzaLowDrag,
                front_ride_height_mm: 34.0,
                rear_ride_height_mm: 72.0,
                front_spring_rate_nmm: 195.0,
                rear_spring_rate_nmm: 150.0,
                anti_roll_bar_front: AntiRollBarStiffness::Stiff,
                anti_roll_bar_rear: AntiRollBarStiffness::Medium,
                brake_bias_pct: 57.5,
                differential_on_throttle_pct: 82.0,
                ers_deployment_mode: ErsDeploymentMode::OvertakeBoost,
            },
        },
        SetupPreset {
            id: "silverstone_balanced_aero".to_string(),
            name: "Silverstone High-G Platform".to_string(),
            tagline: "Maximum aero efficiency (L/D > 3.8) for Copse & Becketts".to_string(),
            circuit_id: "silverstone".to_string(),
            description: "Stiff suspension platform preventing ground-effect pitch variance through Maggotts-Becketts complex. Tuned 44.2% aero balance.".to_string(),
            setup: VehicleSetupParameters {
                front_wing_angle_deg: 32.0,
                rear_wing_angle_deg: 38.0,
                gurney_flap_enabled: true,
                drs_profile: DrsProfile::Balanced,
                front_ride_height_mm: 27.0,
                rear_ride_height_mm: 82.0,
                front_spring_rate_nmm: 215.0,
                rear_spring_rate_nmm: 160.0,
                anti_roll_bar_front: AntiRollBarStiffness::Stiff,
                anti_roll_bar_rear: AntiRollBarStiffness::Stiff,
                brake_bias_pct: 55.5,
                differential_on_throttle_pct: 72.0,
                ers_deployment_mode: ErsDeploymentMode::QualifyingHotlap,
            },
        },
        SetupPreset {
            id: "monaco_max_downforce".to_string(),
            name: "Monaco High-Downforce Brick".to_string(),
            tagline: "Maximum wing attack angle, compliant mechanical grip".to_string(),
            circuit_id: "monaco".to_string(),
            description: "Maximum downforce wings, softer anti-roll bars to ride the curbs and track transitions, aggressive front bite for hairpin rotation.".to_string(),
            setup: VehicleSetupParameters {
                front_wing_angle_deg: 42.0,
                rear_wing_angle_deg: 52.0,
                gurney_flap_enabled: true,
                drs_profile: DrsProfile::MonacoHighDownforce,
                front_ride_height_mm: 36.0,
                rear_ride_height_mm: 95.0,
                front_spring_rate_nmm: 140.0,
                rear_spring_rate_nmm: 105.0,
                anti_roll_bar_front: AntiRollBarStiffness::Soft,
                anti_roll_bar_rear: AntiRollBarStiffness::Soft,
                brake_bias_pct: 54.0,
                differential_on_throttle_pct: 60.0,
                ers_deployment_mode: ErsDeploymentMode::QualifyingHotlap,
            },
        },
        SetupPreset {
            id: "wet_weather_safety".to_string(),
            name: "Wet Weather & High Clearance".to_string(),
            tagline: "Raised ride height, high stability, rearward brake bias".to_string(),
            circuit_id: "spa".to_string(),
            description: "Elevated ride height to prevent aquaplaning and underfloor suction stalling, compliant springs, forgiving aerodynamic balance.".to_string(),
            setup: VehicleSetupParameters {
                front_wing_angle_deg: 38.0,
                rear_wing_angle_deg: 46.0,
                gurney_flap_enabled: true,
                drs_profile: DrsProfile::MonacoHighDownforce,
                front_ride_height_mm: 42.0,
                rear_ride_height_mm: 102.0,
                front_spring_rate_nmm: 130.0,
                rear_spring_rate_nmm: 98.0,
                anti_roll_bar_front: AntiRollBarStiffness::Soft,
                anti_roll_bar_rear: AntiRollBarStiffness::Medium,
                brake_bias_pct: 53.5,
                differential_on_throttle_pct: 55.0,
                ers_deployment_mode: ErsDeploymentMode::BalancedRace,
            },
        },
    ]
});

pub fn solve_top_speed(cd: f64, power_watts: f64) -> f64 {
    let crr = 0.014;
    let mass = FIA_MIN_WEIGHT_KG;
    let mut low = 40.0;
    let mut high = 120.0;
    for _ in 0..30 {
        let mid = (low + high) / 2.0;
        let drag_force = 0.5 * RHO_AIR * mid * mid * FRONTAL_AREA * cd;
        let rolling_force = crr * mass * GRAVITY;
        let required_power = (drag_force + rolling_force) * mid;
        if required_power < power_watts {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}

pub fn simulate_vehicle_setup(
    setup: &VehicleSetupParameters,
    circuit: &CircuitSetupTarget,
) -> SetupSimulationResult {
    let is_floor_stalling = setup.front_ride_height_mm < 22.0;
    let floor_cl = if is_floor_stalling {
        1.45 - 0.06 * (22.0 - setup.front_ride_height_mm)
    } else {
        1.55 + 12.0 / (setup.front_ride_height_mm + 2.0)
    };

    let gurney_cl = if setup.gurney_flap_enabled { 0.12 } else { 0.0 };
    let gurney_cd = if setup.gurney_flap_enabled { 0.02 } else { 0.0 };
    let front_wing_cl = 0.32 + 0.024 * setup.front_wing_angle_deg + gurney_cl;
    let front_wing_cd = 0.04 + 0.0032 * setup.front_wing_angle_deg + gurney_cd;

    let mut rear_wing_cl = 0.40 + 0.028 * setup.rear_wing_angle_deg;
    let mut rear_wing_cd = 0.07 + 0.0055 * setup.rear_wing_angle_deg;
    match setup.drs_profile {
        DrsProfile::MonzaLowDrag => {
            rear_wing_cl -= 0.18;
            rear_wing_cd -= 0.085;
        }
        DrsProfile::MonacoHighDownforce => {
            rear_wing_cl += 0.22;
            rear_wing_cd += 0.082;
        }
        DrsProfile::Balanced => {}
    }

    let lift_coefficient_cl = (floor_cl + front_wing_cl + rear_wing_cl).max(1.5);
    let cd_base_chassis = 0.28;
    let induced_drag = lift_coefficient_cl.powi(2) / 38.0;
    let drag_coefficient_cd =
        (cd_base_chassis + front_wing_cd + rear_wing_cd + induced_drag).max(0.62);
    let aero_efficiency_ld = lift_coefficient_cl / drag_coefficient_cd;

    let front_downforce_unit = front_wing_cl + 0.42 * floor_cl;
    let rear_downforce_unit = rear_wing_cl + 0.58 * floor_cl;
    let aero_balance_pct =
        (front_downforce_unit / (front_downforce_unit + rear_downforce_unit)) * 100.0;

    let v_test = 250.0 / 3.6;
    let dynamic_pressure_250 = 0.5 * RHO_AIR * v_test * v_test * FRONTAL_AREA;
    let total_downforce_at_250_n = js_math_round(dynamic_pressure_250 * lift_coefficient_cl) as i64;
    let total_drag_at_250_n = js_math_round(dynamic_pressure_250 * drag_coefficient_cd) as i64;

    let power_watts = match setup.ers_deployment_mode {
        ErsDeploymentMode::QualifyingHotlap => 758_000.0,
        ErsDeploymentMode::BalancedRace => 712_000.0,
        ErsDeploymentMode::OvertakeBoost => 768_000.0,
    };

    let top_speed_ms = solve_top_speed(drag_coefficient_cd, power_watts);
    let top_speed_kmh = js_math_round(top_speed_ms * 3.6) as i64;

    let v300 = 300.0 / 3.6;
    let downforce_front_at_300 = 0.5 * RHO_AIR * v300 * v300 * FRONTAL_AREA * front_downforce_unit;
    let k_heave_front = setup.front_spring_rate_nmm * 3.4;
    let front_dynamic_compression_mm = downforce_front_at_300 / k_heave_front;
    let dynamic_front_ride_height_mm = setup.front_ride_height_mm - front_dynamic_compression_mm;

    let porpoising_risk =
        if dynamic_front_ride_height_mm < 12.0 || setup.front_ride_height_mm <= 20.0 {
            PorpoisingRisk::Severe
        } else if dynamic_front_ride_height_mm < 16.5 {
            PorpoisingRisk::Moderate
        } else {
            PorpoisingRisk::None
        };

    let balance_delta = aero_balance_pct - circuit.optimal_aero_balance;
    let handling_characteristic = if balance_delta < -1.2 {
        HandlingCharacteristic::Understeer
    } else if balance_delta > 1.2 {
        HandlingCharacteristic::Oversteer
    } else {
        HandlingCharacteristic::Neutral
    };

    let r_high_speed = circuit.avg_corner_radius_meters;
    let aero_grip_factor = (lift_coefficient_cl * 0.52).min(2.8);
    let arb_mult = if setup.anti_roll_bar_front == AntiRollBarStiffness::Stiff {
        0.98
    } else {
        1.0
    };
    let diff_mult = if setup.differential_on_throttle_pct > 85.0 {
        0.97
    } else {
        1.0
    };
    let mechanical_grip_factor = arb_mult * diff_mult;
    let peak_lateral_g = round_decimals(
        TIRE_FRICTION_COEFF * (1.0 + aero_grip_factor * 0.40) * mechanical_grip_factor,
        2,
    );
    let peak_braking_g = round_decimals(
        if setup.brake_bias_pct > 58.5 {
            4.9
        } else {
            5.5 + drag_coefficient_cd * 0.4
        },
        2,
    );

    let straight_distance_meters = circuit.lap_distance_meters * circuit.straights_pct;
    let corner_distance_meters = circuit.lap_distance_meters * (1.0 - circuit.straights_pct);

    let avg_straight_speed_ms = top_speed_ms * 0.83;
    let straight_time_sec = straight_distance_meters / avg_straight_speed_ms;

    let avg_corner_speed_ms = (peak_lateral_g * GRAVITY * (r_high_speed * 0.55).max(35.0)).sqrt();
    let corner_time_sec = corner_distance_meters / avg_corner_speed_ms.max(22.0);

    let porpoising_penalty_sec = match porpoising_risk {
        PorpoisingRisk::Severe => 1.60,
        PorpoisingRisk::Moderate => 0.40,
        PorpoisingRisk::None => 0.0,
    };
    let handling_penalty_sec = if handling_characteristic != HandlingCharacteristic::Neutral {
        0.35
    } else {
        0.0
    };

    let raw_lap_time =
        straight_time_sec + corner_time_sec + porpoising_penalty_sec + handling_penalty_sec;
    let simulated_lap_time_sec = round_decimals(raw_lap_time * 0.935, 3);
    let delta_to_record_sec =
        round_decimals(simulated_lap_time_sec - circuit.track_record_time_sec, 3);

    let minutes = (simulated_lap_time_sec / 60.0).floor() as i64;
    let remaining_sec = format_fixed(simulated_lap_time_sec % 60.0, 3);
    let simulated_lap_time_formatted = format!("{minutes}:{remaining_sec:0>6}");

    let aerodynamic_grip_score =
        (js_math_round((lift_coefficient_cl / 4.4) * 100.0) as i64).min(100);
    let mechanical_grip_score = (js_math_round((peak_lateral_g / 5.2) * 100.0) as i64).min(100);
    let power_efficiency_score =
        (js_math_round(((top_speed_kmh as f64) / 365.0) * 100.0) as i64).min(100);

    let t1_apex = js_math_round(
        (76.0_f64
            + if setup.brake_bias_pct < 56.0 {
                4.0
            } else {
                -3.0
            })
        .max(68.0),
    ) as i64;
    let sweeper_apex = js_math_round((195.0 * (lift_coefficient_cl / 2.8)).min(295.0)) as i64;
    let final_apex = js_math_round((160.0 * (aero_balance_pct / 44.0)).max(125.0)) as i64;

    let key_corner_speeds = vec![
        KeyCornerSpeed {
            corner_name: "T1 Heavy Braking Apex".to_string(),
            apex_speed_kmh: t1_apex,
            lateral_g: round_decimals(peak_lateral_g * 0.62, 2),
            limiting_factor: LimitingFactor::Mechanical,
        },
        KeyCornerSpeed {
            corner_name: "Mid-Sector High-Speed Sweeper".to_string(),
            apex_speed_kmh: sweeper_apex,
            lateral_g: peak_lateral_g,
            limiting_factor: LimitingFactor::Aero,
        },
        KeyCornerSpeed {
            corner_name: "Final Corner Onto Main Straight".to_string(),
            apex_speed_kmh: final_apex,
            lateral_g: round_decimals(peak_lateral_g * 0.88, 2),
            limiting_factor: LimitingFactor::Power,
        },
    ];

    let top_f = top_speed_kmh as f64;
    let sw_f = sweeper_apex as f64;
    let telemetry_speed_curve = vec![
        TelemetrySpeedCurvePoint {
            distance_pct: 0.00,
            speed_kmh: js_math_round(top_f * 0.94) as i64,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.12,
            speed_kmh: top_speed_kmh,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.18,
            speed_kmh: t1_apex,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.28,
            speed_kmh: js_math_round(top_f * 0.84) as i64,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.42,
            speed_kmh: sweeper_apex,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.55,
            speed_kmh: js_math_round(top_f * 0.90) as i64,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.68,
            speed_kmh: js_math_round(sw_f * 0.94) as i64,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.80,
            speed_kmh: js_math_round(top_f * 0.93) as i64,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 0.90,
            speed_kmh: final_apex,
        },
        TelemetrySpeedCurvePoint {
            distance_pct: 1.00,
            speed_kmh: js_math_round(top_f * 0.94) as i64,
        },
    ];

    SetupSimulationResult {
        lift_coefficient_cl: round_decimals(lift_coefficient_cl, 3),
        drag_coefficient_cd: round_decimals(drag_coefficient_cd, 3),
        aero_efficiency_ld: round_decimals(aero_efficiency_ld, 2),
        aero_balance_pct: round_decimals(aero_balance_pct, 1),
        total_downforce_at_250_n,
        total_drag_at_250_n,
        top_speed_kmh,
        simulated_lap_time_sec,
        simulated_lap_time_formatted,
        delta_to_record_sec,
        peak_lateral_g,
        peak_braking_g,
        porpoising_risk,
        handling_characteristic,
        mechanical_grip_score,
        aerodynamic_grip_score,
        power_efficiency_score,
        key_corner_speeds,
        telemetry_speed_curve,
    }
}
