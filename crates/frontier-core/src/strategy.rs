use crate::js_math::{format_fixed, js_math_round, round_decimals};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TireCompound {
    Soft,
    Medium,
    Hard,
    Intermediate,
    Wet,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompoundCoefficients {
    pub pace_offset_sec: f64,
    pub deg_alpha: f64,
    pub deg_beta: f64,
    pub thermal_sensitivity: f64,
    pub cliff_lap_threshold: u32,
}

impl TireCompound {
    pub fn physics(self) -> CompoundCoefficients {
        match self {
            Self::Soft => CompoundCoefficients {
                pace_offset_sec: -0.65,
                deg_alpha: 0.042,
                deg_beta: 1.34,
                thermal_sensitivity: 0.018,
                cliff_lap_threshold: 18,
            },
            Self::Medium => CompoundCoefficients {
                pace_offset_sec: 0.0,
                deg_alpha: 0.024,
                deg_beta: 1.21,
                thermal_sensitivity: 0.010,
                cliff_lap_threshold: 30,
            },
            Self::Hard => CompoundCoefficients {
                pace_offset_sec: 0.58,
                deg_alpha: 0.012,
                deg_beta: 1.08,
                thermal_sensitivity: -0.005,
                cliff_lap_threshold: 45,
            },
            Self::Intermediate => CompoundCoefficients {
                pace_offset_sec: 4.5,
                deg_alpha: 0.065,
                deg_beta: 1.40,
                thermal_sensitivity: 0.05,
                cliff_lap_threshold: 22,
            },
            Self::Wet => CompoundCoefficients {
                pace_offset_sec: 8.5,
                deg_alpha: 0.085,
                deg_beta: 1.45,
                thermal_sensitivity: 0.08,
                cliff_lap_threshold: 25,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StintPlan {
    pub compound: TireCompound,
    pub start_lap: u32,
    pub end_lap: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceStrategyPlan {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub stints: Vec<StintPlan>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LapPaceDataPoint {
    pub lap: u32,
    pub compound: TireCompound,
    pub tire_age: u32,
    pub raw_pace_sec: f64,
    pub tire_degradation_sec: f64,
    pub fuel_correction_sec: f64,
    pub is_pit_in_lap: bool,
    pub pit_loss_sec: f64,
    pub net_lap_time_sec: f64,
    pub net_lap_time_formatted: String,
    pub cumulative_time_sec: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonteCarloSimulationSummary {
    pub strategy_id: String,
    pub strategy_name: String,
    pub deterministic_total_time_sec: f64,
    pub deterministic_total_time_formatted: String,
    pub stochastic_mean_time_sec: f64,
    pub stochastic_std_dev_sec: f64,
    pub stochastic_best_time_sec: f64,
    pub stochastic_worst_time_sec: f64,
    pub win_probability_pct: i64,
    pub pit_stops_count: usize,
    pub laps_data: Vec<LapPaceDataPoint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrategyEnvironment {
    pub track_name: String,
    pub total_laps: u32,
    pub base_pace_sec: f64,
    pub pit_lane_loss_sec: f64,
    pub vsc_pit_loss_sec: f64,
    pub track_temp_celsius: f64,
    pub safety_car_probability_per_lap: f64,
}

pub static MONZA_DEFAULT_ENVIRONMENT: LazyLock<StrategyEnvironment> =
    LazyLock::new(|| StrategyEnvironment {
        track_name: "Autodromo Nazionale Monza (53 Laps)".to_string(),
        total_laps: 53,
        base_pace_sec: 83.2,
        pit_lane_loss_sec: 22.5,
        vsc_pit_loss_sec: 13.5,
        track_temp_celsius: 38.0,
        safety_car_probability_per_lap: 0.024,
    });

pub static CANONICAL_STRATEGY_PLANS: LazyLock<Vec<RaceStrategyPlan>> = LazyLock::new(|| {
    vec![
        RaceStrategyPlan {
            id: "1_stop_med_hard".to_string(),
            name: "1-Stop: Medium → Hard".to_string(),
            tagline: "The Monza Textbook Baseline · Low Risk & Predictable Track Position".to_string(),
            description: "Start on Mediums to survive initial Turn 1 chaos, extend to Lap 25-28, then bolt on durable Hards to the chequered flag. Standard strategy for high thermal tracks.".to_string(),
            stints: vec![
                StintPlan { compound: TireCompound::Medium, start_lap: 1, end_lap: 26 },
                StintPlan { compound: TireCompound::Hard, start_lap: 27, end_lap: 53 },
            ],
        },
        RaceStrategyPlan {
            id: "2_stop_soft_med_soft".to_string(),
            name: "2-Stop: Soft → Medium → Soft".to_string(),
            tagline: "High-Pace Sprint Aggression · Pure Undercut Threat".to_string(),
            description: "Exploits peak mechanical grip of Soft compound at the start and finish. Sacrifices an additional 22.5s pit loss, requiring driver to maintain qualifying-like pace in clean air.".to_string(),
            stints: vec![
                StintPlan { compound: TireCompound::Soft, start_lap: 1, end_lap: 16 },
                StintPlan { compound: TireCompound::Medium, start_lap: 17, end_lap: 35 },
                StintPlan { compound: TireCompound::Soft, start_lap: 36, end_lap: 53 },
            ],
        },
        RaceStrategyPlan {
            id: "1_stop_hard_soft".to_string(),
            name: "1-Stop Reverse: Hard → Soft".to_string(),
            tagline: "Late Race Charge · Safety Car Opportunist".to_string(),
            description: "Start on durable Hards in dirty air, extend deep into the Grand Prix (Lap 34+), and attack with fresh Softs on low fuel in the closing 18 laps.".to_string(),
            stints: vec![
                StintPlan { compound: TireCompound::Hard, start_lap: 1, end_lap: 34 },
                StintPlan { compound: TireCompound::Soft, start_lap: 35, end_lap: 53 },
            ],
        },
        RaceStrategyPlan {
            id: "2_stop_soft_hard_med".to_string(),
            name: "2-Stop Compromise: Soft → Hard → Medium".to_string(),
            tagline: "Flexible Mid-Stint · Defensive Undercut Coverage".to_string(),
            description: "Aggressive start on Softs, long stabilizing middle stint on Hards, finishing with high tire grip on Mediums for late overtakes.".to_string(),
            stints: vec![
                StintPlan { compound: TireCompound::Soft, start_lap: 1, end_lap: 14 },
                StintPlan { compound: TireCompound::Hard, start_lap: 15, end_lap: 37 },
                StintPlan { compound: TireCompound::Medium, start_lap: 38, end_lap: 53 },
            ],
        },
    ]
});

pub const MAX_STRATEGY_LAPS: u32 = 1_000;
pub const MAX_MONTE_CARLO_ITERATIONS: usize = 100_000;

pub fn try_simulate_strategy_laps(
    stints: &[StintPlan],
    env: &StrategyEnvironment,
) -> Result<Vec<LapPaceDataPoint>, String> {
    if stints.is_empty() {
        return Err("stints must be non-empty".to_string());
    }
    if env.total_laps == 0 || env.total_laps > MAX_STRATEGY_LAPS {
        return Err(format!(
            "total_laps must be in 1..={MAX_STRATEGY_LAPS}, got {}",
            env.total_laps
        ));
    }

    let Some(last_stint) = stints.last() else {
        return Err("stints must be non-empty".to_string());
    };

    let mut result = Vec::with_capacity(env.total_laps as usize);
    let mut cumulative_time = 0.0;
    let initial_fuel_kg = 105.0;
    let fuel_burn_per_lap_kg = initial_fuel_kg / f64::from(env.total_laps);
    let fuel_time_savings_per_kg = 0.033;

    let mut current_stint_index = 0usize;
    let mut tire_age = 0u32;

    for lap in 1..=env.total_laps {
        let current_stint = stints.get(current_stint_index).unwrap_or(last_stint);
        tire_age += 1;

        let compound_coeff = current_stint.compound.physics();
        let tire_age_f = f64::from(tire_age);

        let mut deg_sec = compound_coeff.deg_alpha * tire_age_f.powf(compound_coeff.deg_beta);
        let temp_delta = (env.track_temp_celsius - 35.0).max(0.0);
        deg_sec += temp_delta * compound_coeff.thermal_sensitivity * (tire_age_f / 10.0);

        if tire_age > compound_coeff.cliff_lap_threshold {
            let cliff_overage = f64::from(tire_age - compound_coeff.cliff_lap_threshold);
            deg_sec += cliff_overage.powf(1.6) * 0.12;
        }

        let fuel_burned_so_far_kg = f64::from(lap - 1) * fuel_burn_per_lap_kg;
        let fuel_correction_sec = -(fuel_burned_so_far_kg * fuel_time_savings_per_kg);

        let is_pit_in_lap = lap == current_stint.end_lap && lap < env.total_laps;
        let pit_loss_sec = if is_pit_in_lap {
            env.pit_lane_loss_sec
        } else {
            0.0
        };

        let raw_pace_sec = env.base_pace_sec + compound_coeff.pace_offset_sec;
        let net_lap_time_sec = round_decimals(
            raw_pace_sec + deg_sec + fuel_correction_sec + pit_loss_sec,
            3,
        );
        cumulative_time += net_lap_time_sec;

        let minutes = (net_lap_time_sec / 60.0).floor() as i64;
        let remaining_sec = format_fixed(net_lap_time_sec % 60.0, 3);
        let net_lap_time_formatted = format!("{minutes}:{remaining_sec:0>6}");

        result.push(LapPaceDataPoint {
            lap,
            compound: current_stint.compound,
            tire_age,
            raw_pace_sec: round_decimals(raw_pace_sec, 3),
            tire_degradation_sec: round_decimals(deg_sec, 3),
            fuel_correction_sec: round_decimals(fuel_correction_sec, 3),
            is_pit_in_lap,
            pit_loss_sec,
            net_lap_time_sec,
            net_lap_time_formatted,
            cumulative_time_sec: round_decimals(cumulative_time, 3),
        });

        if is_pit_in_lap && current_stint_index + 1 < stints.len() {
            current_stint_index += 1;
            tire_age = 0;
        }
    }

    Ok(result)
}

pub fn simulate_strategy_laps(
    stints: &[StintPlan],
    env: &StrategyEnvironment,
) -> Vec<LapPaceDataPoint> {
    try_simulate_strategy_laps(stints, env).unwrap_or_default()
}

pub fn try_run_monte_carlo_race_simulation(
    strategy: &RaceStrategyPlan,
    env: &StrategyEnvironment,
    iterations: usize,
) -> Result<MonteCarloSimulationSummary, String> {
    if iterations == 0 || iterations > MAX_MONTE_CARLO_ITERATIONS {
        return Err(format!(
            "iterations must be in 1..={MAX_MONTE_CARLO_ITERATIONS}, got {iterations}"
        ));
    }
    let laps_data = try_simulate_strategy_laps(&strategy.stints, env)?;
    let deterministic_total_time_sec = laps_data
        .last()
        .map(|l| l.cumulative_time_sec)
        .unwrap_or(0.0);

    let total_min = (deterministic_total_time_sec / 60.0).floor() as i64;
    let remaining_sec = format_fixed(deterministic_total_time_sec % 60.0, 2);
    let deterministic_total_time_formatted = format!("{total_min}m {remaining_sec}s");

    let mut total_times = Vec::with_capacity(iterations);
    let mut seed: u64 = 42;
    let mut pseudo_random = || -> f64 {
        seed = (seed * 9301 + 49297) % 233_280;
        (seed as f64) / 233_280.0
    };

    for _ in 0..iterations {
        let mut race_time = 0.0;
        let mut safety_car_active = false;
        let mut safety_car_laps_remaining: i32 = 0;

        for lap in 1..=env.total_laps {
            let Some(base_lap) = laps_data.get((lap - 1) as usize) else {
                continue;
            };
            let mut lap_time = base_lap.net_lap_time_sec;

            if !safety_car_active && pseudo_random() < env.safety_car_probability_per_lap {
                safety_car_active = true;
                safety_car_laps_remaining = (pseudo_random() * 3.0).floor() as i32 + 3;
            }

            if safety_car_active {
                lap_time = env.base_pace_sec + 32.0;
                if base_lap.is_pit_in_lap {
                    let discount = env.pit_lane_loss_sec - env.vsc_pit_loss_sec;
                    lap_time -= discount;
                }
                safety_car_laps_remaining -= 1;
                if safety_car_laps_remaining <= 0 {
                    safety_car_active = false;
                }
            } else {
                let driver_noise = (pseudo_random() - 0.5) * 0.5;
                lap_time += driver_noise;
            }

            race_time += lap_time;
        }

        total_times.push(round_decimals(race_time, 2));
    }

    total_times.sort_by(|a, b| a.total_cmp(b));
    let iter_f = iterations as f64;
    let sum: f64 = total_times.iter().sum();
    let stochastic_mean_time_sec = round_decimals(sum / iter_f, 2);

    let variance = total_times
        .iter()
        .map(|&t| (t - stochastic_mean_time_sec).powi(2))
        .sum::<f64>()
        / iter_f;
    let stochastic_std_dev_sec = round_decimals(variance.sqrt(), 2);
    let stochastic_best_time_sec = total_times.first().copied().unwrap_or(0.0);
    let stochastic_worst_time_sec = total_times.last().copied().unwrap_or(0.0);

    let benchmark_time = 4485.0;
    let time_delta = benchmark_time - stochastic_mean_time_sec;
    let win_probability_pct = (js_math_round(50.0 + time_delta * 1.8) as i64).clamp(5, 95);

    Ok(MonteCarloSimulationSummary {
        strategy_id: strategy.id.clone(),
        strategy_name: strategy.name.clone(),
        deterministic_total_time_sec,
        deterministic_total_time_formatted,
        stochastic_mean_time_sec,
        stochastic_std_dev_sec,
        stochastic_best_time_sec,
        stochastic_worst_time_sec,
        win_probability_pct,
        pit_stops_count: strategy.stints.len().saturating_sub(1),
        laps_data,
    })
}

pub fn run_monte_carlo_race_simulation(
    strategy: &RaceStrategyPlan,
    env: &StrategyEnvironment,
    iterations: usize,
) -> MonteCarloSimulationSummary {
    let safe_iterations = iterations.clamp(1, MAX_MONTE_CARLO_ITERATIONS);
    try_run_monte_carlo_race_simulation(strategy, env, safe_iterations).unwrap_or_else(|_| {
        MonteCarloSimulationSummary {
            strategy_id: strategy.id.clone(),
            strategy_name: strategy.name.clone(),
            deterministic_total_time_sec: 0.0,
            deterministic_total_time_formatted: "0m 0.00s".to_string(),
            stochastic_mean_time_sec: 0.0,
            stochastic_std_dev_sec: 0.0,
            stochastic_best_time_sec: 0.0,
            stochastic_worst_time_sec: 0.0,
            win_probability_pct: 5,
            pit_stops_count: strategy.stints.len().saturating_sub(1),
            laps_data: Vec::new(),
        }
    })
}
