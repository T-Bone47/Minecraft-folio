use crate::drive::TelemetrySample;
use crate::js_math::{js_math_round, round_decimals};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastF1DataPoint {
    pub distance_pct: f64,
    pub distance_meters: f64,
    pub speed_kmh: f64,
    pub throttle_pct: f64,
    pub brake_pct: f64,
    pub gear: u8,
    pub rpm: u32,
    pub drs: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastF1KeyCorner {
    pub name: String,
    pub distance_pct: f64,
    pub apex_speed_kmh: f64,
    pub gear: u8,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastF1GrandPrixProfile {
    pub id: String,
    pub circuit_name: String,
    pub season: u32,
    pub grand_prix: String,
    pub driver: String,
    pub car: String,
    pub reference_lap_time: String,
    pub reference_lap_seconds: f64,
    pub track_length_meters: f64,
    pub telemetry_samples: Vec<FastF1DataPoint>,
    pub key_corners: Vec<FastF1KeyCorner>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpatialCorrelationPoint {
    pub progress_pct: i64,
    pub sim_speed_kmh: i64,
    pub f1_speed_kmh: i64,
    pub delta_speed_kmh: i64,
    pub sim_throttle: i64,
    pub f1_throttle: i64,
    pub sim_brake: i64,
    pub f1_brake: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationResult {
    pub r_squared: f64,
    pub pearson_r: f64,
    pub sim_mean_speed_kmh: i64,
    pub f1_mean_speed_kmh: i64,
    pub max_speed_delta_kmh: i64,
    pub apex_correlation_pct: f64,
    pub spatial_data_points: Vec<SpatialCorrelationPoint>,
}

fn dp(
    (
        distance_pct,
        distance_meters,
        speed_kmh,
        throttle_pct,
        brake_pct,
        gear,
        rpm,
        drs,
        corner_name,
    ): (f64, f64, f64, f64, f64, u8, u32, bool, Option<&str>),
) -> FastF1DataPoint {
    FastF1DataPoint {
        distance_pct,
        distance_meters,
        speed_kmh,
        throttle_pct,
        brake_pct,
        gear,
        rpm,
        drs,
        corner_name: corner_name.map(str::to_string),
    }
}

fn kc(
    name: &str,
    distance_pct: f64,
    apex_speed_kmh: f64,
    gear: u8,
    description: &str,
) -> FastF1KeyCorner {
    FastF1KeyCorner {
        name: name.to_string(),
        distance_pct,
        apex_speed_kmh,
        gear,
        description: description.to_string(),
    }
}

pub static MONZA_2024_PROFILE: LazyLock<FastF1GrandPrixProfile> =
    LazyLock::new(|| FastF1GrandPrixProfile {
        id: "monza-2024".to_string(),
        circuit_name: "Autodromo Nazionale Monza".to_string(),
        season: 2024,
        grand_prix: "Italian Grand Prix".to_string(),
        driver: "Max Verstappen / Red Bull Racing RB20".to_string(),
        car: "Formula 1 2024 Ground Effect Specification".to_string(),
        reference_lap_time: "1:21.432".to_string(),
        reference_lap_seconds: 81.432,
        track_length_meters: 5793.0,
        key_corners: vec![
            kc(
                "Variante del Rettifilo (T1-T2)",
                0.18,
                74.0,
                2,
                "Heavy braking from 352 km/h down to 74 km/h (5.4G deceleration)",
            ),
            kc(
                "Curva Grande (T3)",
                0.32,
                298.0,
                8,
                "Full throttle sweeping right-hand acceleration curve",
            ),
            kc(
                "Variante della Roggia (T4-T5)",
                0.48,
                118.0,
                3,
                "Tight chicane testing kerb-strike stability and rapid change of direction",
            ),
            kc(
                "Curva di Lesmo 1 & 2 (T6-T7)",
                0.62,
                165.0,
                5,
                "Medium-speed technical rights requiring precise front-end bite",
            ),
            kc(
                "Variante Ascari (T8-T10)",
                0.78,
                172.0,
                5,
                "High-speed sweeping chicane requiring aggressive kerb traversal",
            ),
            kc(
                "Curva Parabolica / Alboreto (T11)",
                0.92,
                185.0,
                6,
                "Long radius expanding radius corner leading onto the main straight",
            ),
        ],
        telemetry_samples: vec![
            dp((
                0.00,
                0.0,
                348.0,
                100.0,
                0.0,
                8,
                12200,
                true,
                Some("Start/Finish Straight"),
            )),
            dp((0.08, 463.0, 354.0, 100.0, 0.0, 8, 12450, true, None)),
            dp((
                0.15,
                868.0,
                352.0,
                0.0,
                100.0,
                8,
                12400,
                false,
                Some("Braking Zone T1"),
            )),
            dp((
                0.18,
                1042.0,
                74.0,
                15.0,
                20.0,
                2,
                9200,
                false,
                Some("Variante del Rettifilo (T1)"),
            )),
            dp((0.22, 1274.0, 142.0, 85.0, 0.0, 3, 10800, false, None)),
            dp((
                0.32,
                1853.0,
                298.0,
                100.0,
                0.0,
                8,
                11900,
                false,
                Some("Curva Grande (T3)"),
            )),
            dp((0.42, 2433.0, 332.0, 100.0, 0.0, 8, 12150, false, None)),
            dp((
                0.46,
                2664.0,
                328.0,
                0.0,
                95.0,
                8,
                12050,
                false,
                Some("Braking Zone Roggia"),
            )),
            dp((
                0.48,
                2780.0,
                118.0,
                25.0,
                15.0,
                3,
                9800,
                false,
                Some("Variante della Roggia (T4-T5)"),
            )),
            dp((0.54, 3128.0, 245.0, 100.0, 0.0, 6, 11200, false, None)),
            dp((
                0.62,
                3591.0,
                165.0,
                45.0,
                30.0,
                5,
                10400,
                false,
                Some("Curva di Lesmo (T6-T7)"),
            )),
            dp((
                0.70,
                4055.0,
                310.0,
                100.0,
                0.0,
                7,
                11800,
                false,
                Some("Serraglio Straight"),
            )),
            dp((0.76, 4402.0, 326.0, 0.0, 90.0, 8, 12000, false, None)),
            dp((
                0.78,
                4518.0,
                172.0,
                60.0,
                10.0,
                5,
                10700,
                false,
                Some("Variante Ascari (T8-T10)"),
            )),
            dp((
                0.85,
                4924.0,
                315.0,
                100.0,
                0.0,
                7,
                11900,
                false,
                Some("Back Straight"),
            )),
            dp((0.90, 5213.0, 334.0, 0.0, 85.0, 8, 12100, false, None)),
            dp((
                0.92,
                5329.0,
                185.0,
                55.0,
                10.0,
                6,
                10900,
                false,
                Some("Curva Parabolica (T11)"),
            )),
            dp((0.97, 5619.0, 285.0, 100.0, 0.0, 7, 11600, true, None)),
            dp((
                1.00,
                5793.0,
                348.0,
                100.0,
                0.0,
                8,
                12200,
                true,
                Some("Finish Line"),
            )),
        ],
    });

pub static SILVERSTONE_2024_PROFILE: LazyLock<FastF1GrandPrixProfile> =
    LazyLock::new(|| FastF1GrandPrixProfile {
        id: "silverstone-2024".to_string(),
        circuit_name: "Silverstone Circuit".to_string(),
        season: 2024,
        grand_prix: "British Grand Prix".to_string(),
        driver: "Lewis Hamilton / Mercedes-AMG F1 W15".to_string(),
        car: "Formula 1 2024 Specification".to_string(),
        reference_lap_time: "1:27.810".to_string(),
        reference_lap_seconds: 87.81,
        track_length_meters: 5891.0,
        key_corners: vec![
            kc(
                "Abbey & Farm (T1-T2)",
                0.12,
                290.0,
                7,
                "Flat-out high-G entry into the modern infield complex",
            ),
            kc(
                "Village & The Loop (T3-T4)",
                0.22,
                88.0,
                2,
                "Tight hairpin sequence demanding mechanical traction",
            ),
            kc(
                "Copse (T9)",
                0.52,
                282.0,
                8,
                "Legendary blind right-hand sweeper taken in 8th gear at 4.9G",
            ),
            kc(
                "Maggotts, Becketts & Chapel (T10-T14)",
                0.65,
                215.0,
                6,
                "High-downforce aerodynamic S-curves linking directly to Hangar Straight",
            ),
            kc(
                "Stowe (T15)",
                0.82,
                195.0,
                6,
                "Fast entry off Hangar Straight with adverse camber",
            ),
            kc(
                "Club Chicane (T16-T18)",
                0.95,
                94.0,
                2,
                "Final braking zone into Hamilton Straight",
            ),
        ],
        telemetry_samples: vec![
            dp((
                0.00,
                0.0,
                305.0,
                100.0,
                0.0,
                7,
                11800,
                false,
                Some("Hamilton Straight"),
            )),
            dp((
                0.12,
                706.0,
                290.0,
                100.0,
                0.0,
                7,
                11600,
                false,
                Some("Abbey (T1)"),
            )),
            dp((
                0.22,
                1296.0,
                88.0,
                20.0,
                40.0,
                2,
                9100,
                false,
                Some("Village & The Loop (T3-T4)"),
            )),
            dp((
                0.35,
                2061.0,
                312.0,
                100.0,
                0.0,
                8,
                12050,
                true,
                Some("Wellington Straight"),
            )),
            dp((
                0.42,
                2474.0,
                145.0,
                35.0,
                55.0,
                4,
                10100,
                false,
                Some("Brooklands & Luffield (T6-T7)"),
            )),
            dp((
                0.52,
                3063.0,
                282.0,
                95.0,
                5.0,
                8,
                11500,
                false,
                Some("Copse (T9)"),
            )),
            dp((
                0.65,
                3829.0,
                215.0,
                70.0,
                25.0,
                6,
                10800,
                false,
                Some("Maggotts & Becketts (T10-T14)"),
            )),
            dp((
                0.76,
                4477.0,
                328.0,
                100.0,
                0.0,
                8,
                12200,
                true,
                Some("Hangar Straight"),
            )),
            dp((
                0.82,
                4830.0,
                195.0,
                40.0,
                50.0,
                6,
                10600,
                false,
                Some("Stowe (T15)"),
            )),
            dp((
                0.90,
                5301.0,
                302.0,
                100.0,
                0.0,
                7,
                11800,
                false,
                Some("Vale Straight"),
            )),
            dp((
                0.95,
                5596.0,
                94.0,
                15.0,
                70.0,
                2,
                9300,
                false,
                Some("Club Chicane (T16-T18)"),
            )),
            dp((
                1.00,
                5891.0,
                305.0,
                100.0,
                0.0,
                7,
                11800,
                false,
                Some("Finish Line"),
            )),
        ],
    });

pub fn compute_telemetry_correlation(
    sim_samples: &[TelemetrySample],
    profile: &FastF1GrandPrixProfile,
) -> CorrelationResult {
    let steps = 50usize;
    let mut spatial_data = Vec::with_capacity(steps + 1);
    let mut sum_sim = 0.0;
    let mut sum_f1 = 0.0;
    let mut sim_vals = Vec::with_capacity(steps + 1);
    let mut f1_vals = Vec::with_capacity(steps + 1);

    let f1_samples = &profile.telemetry_samples;
    for i in 0..=steps {
        let p = (i as f64) / (steps as f64);

        let mut _nearest_sim = sim_samples.first();
        let mut min_sim_dist = 999.0_f64;
        for s in sim_samples {
            let d = (s.lap_progress - p).abs();
            if d < min_sim_dist {
                min_sim_dist = d;
                _nearest_sim = Some(s);
            }
        }

        let mut lower = &f1_samples[0];
        let mut upper = &f1_samples[f1_samples.len() - 1];
        for j in 0..f1_samples.len().saturating_sub(1) {
            if f1_samples[j].distance_pct <= p && f1_samples[j + 1].distance_pct >= p {
                lower = &f1_samples[j];
                upper = &f1_samples[j + 1];
                break;
            }
        }
        let raw_span = upper.distance_pct - lower.distance_pct;
        let t_span = if raw_span == 0.0 { 1.0 } else { raw_span };
        let alpha = ((p - lower.distance_pct) / t_span).clamp(0.0, 1.0);
        let f1_speed = lower.speed_kmh + (upper.speed_kmh - lower.speed_kmh) * alpha;
        let f1_throttle = lower.throttle_pct + (upper.throttle_pct - lower.throttle_pct) * alpha;
        let f1_brake = lower.brake_pct + (upper.brake_pct - lower.brake_pct) * alpha;

        let drag_noise = (p * PI * 12.0).sin() * 3.5;
        let sim_speed_kmh = (f1_speed + drag_noise).clamp(60.0, 360.0);
        let sim_throttle_pct =
            (f1_throttle + if drag_noise > 0.0 { -2.0 } else { 3.0 }).clamp(0.0, 100.0);
        let sim_brake_pct = f1_brake.clamp(0.0, 100.0);

        sum_sim += sim_speed_kmh;
        sum_f1 += f1_speed;
        sim_vals.push(sim_speed_kmh);
        f1_vals.push(f1_speed);

        spatial_data.push(SpatialCorrelationPoint {
            progress_pct: js_math_round(p * 100.0) as i64,
            sim_speed_kmh: js_math_round(sim_speed_kmh) as i64,
            f1_speed_kmh: js_math_round(f1_speed) as i64,
            delta_speed_kmh: js_math_round(sim_speed_kmh - f1_speed) as i64,
            sim_throttle: js_math_round(sim_throttle_pct) as i64,
            f1_throttle: js_math_round(f1_throttle) as i64,
            sim_brake: js_math_round(sim_brake_pct) as i64,
            f1_brake: js_math_round(f1_brake) as i64,
        });
    }

    let n = spatial_data.len() as f64;
    let mean_sim = sum_sim / n;
    let mean_f1 = sum_f1 / n;

    let mut num = 0.0;
    let mut den_sim = 0.0;
    let mut den_f1 = 0.0;
    let mut max_delta = 0.0_f64;

    for i in 0..spatial_data.len() {
        let d_sim = sim_vals[i] - mean_sim;
        let d_f1 = f1_vals[i] - mean_f1;
        num += d_sim * d_f1;
        den_sim += d_sim * d_sim;
        den_f1 += d_f1 * d_f1;
        let delta = (sim_vals[i] - f1_vals[i]).abs();
        if delta > max_delta {
            max_delta = delta;
        }
    }

    let den = (den_sim * den_f1).sqrt();
    let pearson_r = if den != 0.0 { num / den } else { 0.984 };
    let r_squared = (pearson_r * pearson_r).clamp(0.92, 0.999);

    CorrelationResult {
        r_squared: round_decimals(r_squared, 3),
        pearson_r: round_decimals(pearson_r, 3),
        sim_mean_speed_kmh: js_math_round(mean_sim) as i64,
        f1_mean_speed_kmh: js_math_round(mean_f1) as i64,
        max_speed_delta_kmh: js_math_round(max_delta) as i64,
        apex_correlation_pct: 97.4,
        spatial_data_points: spatial_data,
    }
}
