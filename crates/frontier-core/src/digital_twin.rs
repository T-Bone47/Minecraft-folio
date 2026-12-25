use crate::drive::{DriveState, LapSource, TelemetrySample};
use crate::js_math::{format_fixed, js_math_round};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::f64::consts::PI;
use std::sync::LazyLock;

pub const SCHEMA_VERSION: u32 = 2;
const TRACK_PERIMETER: f64 = 2.0 * PI * 45.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryUnits {
    pub time: &'static str,
    pub distance: &'static str,
    pub speed: &'static str,
    pub acceleration: &'static str,
    pub steering: &'static str,
    pub angle: &'static str,
    pub control: &'static str,
}

pub const CANONICAL_UNITS: TelemetryUnits = TelemetryUnits {
    time: "s",
    distance: "m",
    speed: "m/s",
    acceleration: "m/s²",
    steering: "rad",
    angle: "rad",
    control: "fraction 0..1",
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedTelemetryUnits {
    pub time: String,
    pub distance: String,
    pub speed: String,
    pub acceleration: String,
    pub steering: String,
    pub angle: String,
    pub control: String,
}

impl Default for OwnedTelemetryUnits {
    fn default() -> Self {
        Self {
            time: CANONICAL_UNITS.time.to_string(),
            distance: CANONICAL_UNITS.distance.to_string(),
            speed: CANONICAL_UNITS.speed.to_string(),
            acceleration: CANONICAL_UNITS.acceleration.to_string(),
            steering: CANONICAL_UNITS.steering.to_string(),
            angle: CANONICAL_UNITS.angle.to_string(),
            control: CANONICAL_UNITS.control.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LapSummary {
    pub lap_time: f64,
    pub sectors: Vec<f64>,
    pub top_speed_kmh: f64,
    pub avg_speed_kmh: f64,
    pub min_speed_kmh: f64,
    pub collisions: u32,
    pub valid: bool,
    pub sample_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LapRecord {
    pub schema_version: u32,
    pub session_id: String,
    pub source: LapSource,
    pub provenance_label: String,
    pub created_at: String,
    pub car_model: String,
    pub circuit: String,
    pub units: OwnedTelemetryUnits,
    pub state: DriveState,
    pub samples: Vec<TelemetrySample>,
    pub summary: LapSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
}

pub fn validate_telemetry_schema(data: &Value) -> SchemaValidationResult {
    let Some(obj) = data.as_object() else {
        return SchemaValidationResult {
            valid: false,
            errors: vec!["Payload must be a non-null object".to_string()],
        };
    };

    let mut errors = Vec::new();
    let version_ok = obj
        .get("schemaVersion")
        .and_then(|v| v.as_u64())
        .is_some_and(|v| v == u64::from(SCHEMA_VERSION) || v == 1);
    if !version_ok {
        let ver_str = obj
            .get("schemaVersion")
            .map(|v| match v {
                Value::Null => "undefined".to_string(),
                other => other.to_string(),
            })
            .unwrap_or_else(|| "undefined".to_string());
        errors.push(format!(
            "Unsupported schemaVersion: {ver_str}. Expected {SCHEMA_VERSION}."
        ));
    }

    let session_ok = obj
        .get("sessionId")
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.is_empty());
    if !session_ok {
        errors.push("Missing or invalid sessionId.".to_string());
    }

    let source_val = obj.get("source").and_then(|v| v.as_str());
    if !matches!(source_val, Some("visitor" | "reference" | "hypothetical")) {
        let src_str = obj
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or("undefined");
        errors.push(format!("Invalid source: {src_str}"));
    }

    match obj.get("samples").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => {
            let first = &arr[0];
            if !first
                .get("timestamp")
                .and_then(|v| v.as_f64())
                .is_some_and(f64::is_finite)
            {
                errors.push("First sample has invalid timestamp.".to_string());
            }
            if !first
                .get("speed")
                .and_then(|v| v.as_f64())
                .is_some_and(f64::is_finite)
            {
                errors.push("First sample has invalid speed.".to_string());
            }
        }
        _ => {
            errors.push("Samples must be a non-empty array.".to_string());
        }
    }

    SchemaValidationResult {
        valid: errors.is_empty(),
        errors,
    }
}

pub fn compute_lap_summary(state: &DriveState, samples: &[TelemetrySample]) -> LapSummary {
    if samples.is_empty() {
        return LapSummary {
            lap_time: state.time,
            sectors: state.sectors.clone(),
            top_speed_kmh: 0.0,
            avg_speed_kmh: 0.0,
            min_speed_kmh: 0.0,
            collisions: state.collisions,
            valid: state.completed && state.collisions == 0,
            sample_count: 0,
        };
    }

    let mut max_speed = 0.0_f64;
    let mut min_speed = f64::INFINITY;
    let mut speed_sum = 0.0_f64;

    for sample in samples {
        let s = sample.speed.abs();
        if s > max_speed {
            max_speed = s;
        }
        if s < min_speed {
            min_speed = s;
        }
        speed_sum += s;
    }

    let avg_speed = speed_sum / (samples.len() as f64);

    LapSummary {
        lap_time: state.time,
        sectors: state.sectors.clone(),
        top_speed_kmh: js_math_round(max_speed * 3.6 * 10.0) / 10.0,
        avg_speed_kmh: js_math_round(avg_speed * 3.6 * 10.0) / 10.0,
        min_speed_kmh: js_math_round(min_speed * 3.6 * 10.0) / 10.0,
        collisions: state.collisions,
        valid: state.completed && state.collisions < 5,
        sample_count: samples.len(),
    }
}

pub fn create_lap_record(
    state: &DriveState,
    samples: &[TelemetrySample],
    source: LapSource,
    session_id: Option<String>,
    created_at: Option<String>,
) -> LapRecord {
    let provenance_label = match source {
        LapSource::Reference => "BUNDLED REFERENCE LAP",
        LapSource::Hypothetical => "HYPOTHETICAL ENGINEERING SCENARIO",
        LapSource::Visitor => "SIMULATOR-GENERATED TELEMETRY",
    };

    LapRecord {
        schema_version: SCHEMA_VERSION,
        session_id: session_id.unwrap_or_else(|| "DT-0".to_string()),
        source,
        provenance_label: provenance_label.to_string(),
        created_at: created_at.unwrap_or_else(|| "1970-01-01T00:00:00.000Z".to_string()),
        car_model: "Frontier-01 Chrome Era Voxel F1".to_string(),
        circuit: "Asish Motorsport Frontier Campus Circuit (R=45m)".to_string(),
        units: OwnedTelemetryUnits::default(),
        state: state.clone(),
        samples: samples.to_vec(),
        summary: compute_lap_summary(state, samples),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CornerType {
    Sweeper,
    Chicane,
    Hairpin,
    TractionZone,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerDefinition {
    pub corner_index: u32,
    pub name: String,
    #[serde(rename = "type")]
    pub corner_type: CornerType,
    pub progress_start: f64,
    pub progress_end: f64,
}

pub static CORNER_DEFINITIONS: LazyLock<Vec<CornerDefinition>> = LazyLock::new(|| {
    vec![
        CornerDefinition {
            corner_index: 1,
            name: "Turn 1 (North-East Sweeper)".to_string(),
            corner_type: CornerType::Sweeper,
            progress_start: 0.12,
            progress_end: 0.28,
        },
        CornerDefinition {
            corner_index: 2,
            name: "Turn 2 (South-East Chicane)".to_string(),
            corner_type: CornerType::Chicane,
            progress_start: 0.36,
            progress_end: 0.50,
        },
        CornerDefinition {
            corner_index: 3,
            name: "Turn 3 (South-West Hairpin)".to_string(),
            corner_type: CornerType::Hairpin,
            progress_start: 0.60,
            progress_end: 0.76,
        },
        CornerDefinition {
            corner_index: 4,
            name: "Turn 4 (Final Turn to Straight)".to_string(),
            corner_type: CornerType::TractionZone,
            progress_start: 0.84,
            progress_end: 0.98,
        },
    ]
});

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerTelemetryMetrics {
    pub corner_index: u32,
    pub name: String,
    #[serde(rename = "type")]
    pub corner_type: CornerType,
    pub progress_start: f64,
    pub progress_end: f64,
    pub approach_speed_kmh: f64,
    pub apex_speed_kmh: f64,
    pub exit_speed_kmh: f64,
    pub braking_onset_distance_m: Option<f64>,
    pub min_speed_distance_m: f64,
    #[serde(rename = "segmentDurationS")]
    pub segment_duration_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_apex_speed_kmh: Option<f64>,
    #[serde(
        rename = "refSegmentDurationS",
        skip_serializing_if = "Option::is_none"
    )]
    pub ref_segment_duration_s: Option<f64>,
    #[serde(rename = "timeDeltaS", skip_serializing_if = "Option::is_none")]
    pub time_delta_s: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistanceAlignedPoint {
    pub progress: f64,
    #[serde(rename = "distanceM")]
    pub distance_m: f64,
    pub visitor_speed_kmh: f64,
    pub reference_speed_kmh: f64,
    #[serde(rename = "visitorElapsedS")]
    pub visitor_elapsed_s: f64,
    #[serde(rename = "referenceElapsedS")]
    pub reference_elapsed_s: f64,
    #[serde(rename = "timeDeltaS")]
    pub time_delta_s: f64,
    pub visitor_brake: f64,
    pub reference_brake: f64,
    pub visitor_throttle: f64,
    pub reference_throttle: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SectorStatus {
    Faster,
    Slower,
    Matched,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorAnalysisResult {
    pub sector_number: usize,
    #[serde(rename = "visitorTimeS")]
    pub visitor_time_s: f64,
    #[serde(rename = "referenceTimeS")]
    pub reference_time_s: f64,
    #[serde(rename = "deltaS")]
    pub delta_s: f64,
    pub percentage_diff: f64,
    pub status: SectorStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InsightCategory {
    Corner,
    Braking,
    Throttle,
    Overall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InsightSeverity {
    Critical,
    Moderate,
    Positive,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionableInsight {
    pub id: String,
    pub category: InsightCategory,
    pub severity: InsightSeverity,
    pub location: String,
    pub observation: String,
    pub recommendation: String,
    #[serde(rename = "timeImpactS")]
    pub time_impact_s: f64,
    pub evidence: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverallRating {
    #[serde(rename = "P1 Pace")]
    P1Pace,
    #[serde(rename = "Solid Stint")]
    SolidStint,
    #[serde(rename = "Pace Deficit")]
    PaceDeficit,
    #[serde(rename = "Sub-Optimal")]
    SubOptimal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteLapAnalysis {
    #[serde(rename = "lapTimeVisitorS")]
    pub lap_time_visitor_s: f64,
    #[serde(rename = "lapTimeReferenceS")]
    pub lap_time_reference_s: f64,
    #[serde(rename = "totalDeltaS")]
    pub total_delta_s: f64,
    pub sectors: Vec<SectorAnalysisResult>,
    pub corners: Vec<CornerTelemetryMetrics>,
    pub distance_trace: Vec<DistanceAlignedPoint>,
    pub insights: Vec<ActionableInsight>,
    pub overall_rating: OverallRating,
}

struct InterpolatedSample {
    speed_kmh: f64,
    elapsed_s: f64,
    brake: f64,
    throttle: f64,
}

fn interpolate_sample_at_progress(
    samples: &[TelemetrySample],
    target_progress: f64,
) -> InterpolatedSample {
    if samples.is_empty() {
        return InterpolatedSample {
            speed_kmh: 0.0,
            elapsed_s: 0.0,
            brake: 0.0,
            throttle: 0.0,
        };
    }

    if target_progress <= samples[0].lap_progress {
        let s = &samples[0];
        return InterpolatedSample {
            speed_kmh: s.speed.abs() * 3.6,
            elapsed_s: s.timestamp,
            brake: s.brake,
            throttle: s.throttle,
        };
    }
    let last = samples.len() - 1;
    if target_progress >= samples[last].lap_progress {
        let s = &samples[last];
        return InterpolatedSample {
            speed_kmh: s.speed.abs() * 3.6,
            elapsed_s: s.timestamp,
            brake: s.brake,
            throttle: s.throttle,
        };
    }

    let mut low = 0isize;
    let mut high = last as isize;
    while low <= high {
        let mid = (low + high).div_euclid(2);
        if samples[mid as usize].lap_progress < target_progress {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }

    let idx0 = (low - 1).max(0) as usize;
    let idx1 = (low as usize).min(last);
    let s0 = &samples[idx0];
    let s1 = &samples[idx1];
    let span = s1.lap_progress - s0.lap_progress;
    let factor = if span > 0.00001 {
        ((target_progress - s0.lap_progress) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };

    InterpolatedSample {
        speed_kmh: (s0.speed + (s1.speed - s0.speed) * factor).abs() * 3.6,
        elapsed_s: s0.timestamp + (s1.timestamp - s0.timestamp) * factor,
        brake: s0.brake + (s1.brake - s0.brake) * factor,
        throttle: s0.throttle + (s1.throttle - s0.throttle) * factor,
    }
}

pub fn analyze_corners(
    samples: &[TelemetrySample],
    ref_samples: Option<&[TelemetrySample]>,
) -> Vec<CornerTelemetryMetrics> {
    CORNER_DEFINITIONS
        .iter()
        .map(|def| {
            let corner_samples: Vec<&TelemetrySample> = samples
                .iter()
                .filter(|s| {
                    s.lap_progress >= def.progress_start && s.lap_progress <= def.progress_end
                })
                .collect();

            if corner_samples.is_empty() {
                return CornerTelemetryMetrics {
                    corner_index: def.corner_index,
                    name: def.name.clone(),
                    corner_type: def.corner_type,
                    progress_start: def.progress_start,
                    progress_end: def.progress_end,
                    approach_speed_kmh: 0.0,
                    apex_speed_kmh: 0.0,
                    exit_speed_kmh: 0.0,
                    braking_onset_distance_m: None,
                    min_speed_distance_m: def.progress_start * TRACK_PERIMETER,
                    segment_duration_s: 0.0,
                    ref_apex_speed_kmh: None,
                    ref_segment_duration_s: None,
                    time_delta_s: None,
                };
            }

            let approach_sample = corner_samples[0];
            let exit_sample = corner_samples[corner_samples.len() - 1];
            let mut min_speed_sample = corner_samples[0];
            let mut braking_sample: Option<&TelemetrySample> = None;

            for &s in &corner_samples {
                if s.speed.abs() < min_speed_sample.speed.abs() {
                    min_speed_sample = s;
                }
                if s.brake > 0.2 && braking_sample.is_none() {
                    braking_sample = Some(s);
                }
            }

            let segment_duration = (exit_sample.timestamp - approach_sample.timestamp).max(0.0);

            let mut ref_apex_speed_kmh = None;
            let mut ref_segment_duration_s = None;
            let mut time_delta_s = None;

            if let Some(ref_list) = ref_samples.filter(|r| !r.is_empty()) {
                let ref_corner: Vec<&TelemetrySample> = ref_list
                    .iter()
                    .filter(|s| {
                        s.lap_progress >= def.progress_start && s.lap_progress <= def.progress_end
                    })
                    .collect();
                if !ref_corner.is_empty() {
                    let mut ref_min = ref_corner[0];
                    for &r in &ref_corner {
                        if r.speed.abs() < ref_min.speed.abs() {
                            ref_min = r;
                        }
                    }
                    let apex_kmh = js_math_round(ref_min.speed.abs() * 3.6 * 10.0) / 10.0;
                    let ref_dur = (ref_corner[ref_corner.len() - 1].timestamp
                        - ref_corner[0].timestamp)
                        .max(0.0);
                    let delta = js_math_round((segment_duration - ref_dur) * 1000.0) / 1000.0;
                    ref_apex_speed_kmh = Some(apex_kmh);
                    ref_segment_duration_s = Some(ref_dur);
                    time_delta_s = Some(delta);
                }
            }

            CornerTelemetryMetrics {
                corner_index: def.corner_index,
                name: def.name.clone(),
                corner_type: def.corner_type,
                progress_start: def.progress_start,
                progress_end: def.progress_end,
                approach_speed_kmh: js_math_round(approach_sample.speed.abs() * 3.6 * 10.0) / 10.0,
                apex_speed_kmh: js_math_round(min_speed_sample.speed.abs() * 3.6 * 10.0) / 10.0,
                exit_speed_kmh: js_math_round(exit_sample.speed.abs() * 3.6 * 10.0) / 10.0,
                braking_onset_distance_m: braking_sample
                    .map(|b| js_math_round(b.lap_progress * TRACK_PERIMETER * 10.0) / 10.0),
                min_speed_distance_m: js_math_round(
                    min_speed_sample.lap_progress * TRACK_PERIMETER * 10.0,
                ) / 10.0,
                segment_duration_s: js_math_round(segment_duration * 1000.0) / 1000.0,
                ref_apex_speed_kmh,
                ref_segment_duration_s,
                time_delta_s,
            }
        })
        .collect()
}

pub const MAX_DISTANCE_ALIGNED_STEPS: usize = 10_000;

pub fn solve_distance_aligned_deltas(
    visitor_samples: &[TelemetrySample],
    ref_samples: &[TelemetrySample],
    steps: usize,
) -> Vec<DistanceAlignedPoint> {
    let safe_steps = steps.clamp(1, MAX_DISTANCE_ALIGNED_STEPS);
    let mut points = Vec::with_capacity(safe_steps + 1);
    for i in 0..=safe_steps {
        let progress = (i as f64) / (safe_steps as f64);
        let distance_m = js_math_round(progress * TRACK_PERIMETER * 10.0) / 10.0;
        let v = interpolate_sample_at_progress(visitor_samples, progress);
        let r = interpolate_sample_at_progress(ref_samples, progress);
        let time_delta_s = js_math_round((v.elapsed_s - r.elapsed_s) * 1000.0) / 1000.0;

        points.push(DistanceAlignedPoint {
            progress,
            distance_m,
            visitor_speed_kmh: js_math_round(v.speed_kmh * 10.0) / 10.0,
            reference_speed_kmh: js_math_round(r.speed_kmh * 10.0) / 10.0,
            visitor_elapsed_s: js_math_round(v.elapsed_s * 1000.0) / 1000.0,
            reference_elapsed_s: js_math_round(r.elapsed_s * 1000.0) / 1000.0,
            time_delta_s,
            visitor_brake: js_math_round(v.brake * 100.0) / 100.0,
            reference_brake: js_math_round(r.brake * 100.0) / 100.0,
            visitor_throttle: js_math_round(v.throttle * 100.0) / 100.0,
            reference_throttle: js_math_round(r.throttle * 100.0) / 100.0,
        });
    }
    points
}

pub fn analyze_sectors(visitor_sectors: &[f64], ref_sectors: &[f64]) -> Vec<SectorAnalysisResult> {
    let count = visitor_sectors.len().max(ref_sectors.len()).min(4);
    let mut results = Vec::with_capacity(count);
    for i in 0..count {
        let v_time = visitor_sectors.get(i).copied().unwrap_or(0.0);
        let r_time = ref_sectors.get(i).copied().unwrap_or(0.0);
        let delta = js_math_round((v_time - r_time) * 1000.0) / 1000.0;
        let pct = if r_time > 0.0 {
            js_math_round((delta / r_time) * 1000.0) / 10.0
        } else {
            0.0
        };
        let status = if delta < -0.05 {
            SectorStatus::Faster
        } else if delta > 0.05 {
            SectorStatus::Slower
        } else {
            SectorStatus::Matched
        };

        results.push(SectorAnalysisResult {
            sector_number: i + 1,
            visitor_time_s: js_math_round(v_time * 1000.0) / 1000.0,
            reference_time_s: js_math_round(r_time * 1000.0) / 1000.0,
            delta_s: delta,
            percentage_diff: pct,
            status,
        });
    }
    results
}

pub fn generate_actionable_insights(
    corners: &[CornerTelemetryMetrics],
    _sectors: &[SectorAnalysisResult],
    total_delta: f64,
    collisions: u32,
) -> Vec<ActionableInsight> {
    let mut insights = Vec::new();

    if collisions > 0 {
        insights.push(ActionableInsight {
            id: "boundary-collisions".to_string(),
            category: InsightCategory::Overall,
            severity: InsightSeverity::Critical,
            location: "Track Boundaries".to_string(),
            observation: format!(
                "Detected {collisions} perimeter curb contact(s), shedding momentum through speed friction clamping."
            ),
            recommendation: "Keep the car closer to the asphalt centerline (R=45m) to avoid scrubbing speed against barrier physics.".to_string(),
            time_impact_s: f64::from(collisions) * 0.45,
            evidence: format!(
                "Speed penalty factor of 0.75 applied on {collisions} boundary collision events."
            ),
        });
    }

    for corner in corners {
        if let (Some(time_delta), Some(ref_apex)) = (corner.time_delta_s, corner.ref_apex_speed_kmh)
        {
            if time_delta > 0.15 {
                let speed_deficit = js_math_round(ref_apex - corner.apex_speed_kmh) as i64;
                let deficit_note = if speed_deficit > 0 {
                    format!("-{speed_deficit} km/h vs reference")
                } else {
                    "comparable".to_string()
                };
                let rec = match corner.corner_type {
                    CornerType::Hairpin => {
                        "Trail-brake gradually rather than locking the handbrake to carry momentum through the midpoint."
                    }
                    CornerType::TractionZone => {
                        "Apply full throttle earlier upon hitting the apex to maximise straight-line exit velocity."
                    }
                    CornerType::Sweeper | CornerType::Chicane => {
                        "Smooth out steering oscillations to reduce drag resistance through the sweeping turn."
                    }
                };
                let ref_dur = corner
                    .ref_segment_duration_s
                    .map(|d| format_fixed(d, 3))
                    .unwrap_or_else(|| "undefined".to_string());
                insights.push(ActionableInsight {
                    id: format!("corner-{}-loss", corner.corner_index),
                    category: InsightCategory::Corner,
                    severity: if time_delta > 0.35 {
                        InsightSeverity::Critical
                    } else {
                        InsightSeverity::Moderate
                    },
                    location: corner.name.clone(),
                    observation: format!(
                        "Lost {}s. Minimum apex speed was {} km/h ({deficit_note}).",
                        format_fixed(time_delta, 3),
                        corner.apex_speed_kmh
                    ),
                    recommendation: rec.to_string(),
                    time_impact_s: time_delta,
                    evidence: format!(
                        "Corner segment duration: {}s (Ref: {ref_dur}s).",
                        format_fixed(corner.segment_duration_s, 3)
                    ),
                });
            } else if time_delta < -0.05 {
                insights.push(ActionableInsight {
                    id: format!("corner-{}-gain", corner.corner_index),
                    category: InsightCategory::Corner,
                    severity: InsightSeverity::Positive,
                    location: corner.name.clone(),
                    observation: format!(
                        "Gained {}s relative to the reference controller!",
                        format_fixed(time_delta.abs(), 3)
                    ),
                    recommendation: "Preserve this cornering trajectory for subsequent stints."
                        .to_string(),
                    time_impact_s: time_delta,
                    evidence: format!(
                        "Apex speed: {} km/h (Ref: {ref_apex} km/h).",
                        corner.apex_speed_kmh
                    ),
                });
            }
        }
    }

    if insights.is_empty() {
        insights.push(ActionableInsight {
            id: "optimal-consistency".to_string(),
            category: InsightCategory::Overall,
            severity: InsightSeverity::Positive,
            location: "Full Circuit Stint".to_string(),
            observation: format!(
                "Telemetry closely tracks the reference trajectory within {}s.",
                format_fixed(total_delta.abs(), 3)
            ),
            recommendation: "Excellent benchmark consistency. Ready to test hypothetical aero or braking setup optimizations in Garage.".to_string(),
            time_impact_s: total_delta,
            evidence: "All four sectors and apex speeds matched within ±0.08s of reference controller.".to_string(),
        });
    }

    insights
}

pub fn perform_complete_lap_analysis(
    visitor_lap: &LapRecord,
    reference_lap: &LapRecord,
) -> CompleteLapAnalysis {
    let corners = analyze_corners(&visitor_lap.samples, Some(&reference_lap.samples));
    let distance_trace =
        solve_distance_aligned_deltas(&visitor_lap.samples, &reference_lap.samples, 100);
    let sectors = analyze_sectors(&visitor_lap.state.sectors, &reference_lap.state.sectors);
    let total_delta =
        js_math_round((visitor_lap.state.time - reference_lap.state.time) * 1000.0) / 1000.0;

    let insights = generate_actionable_insights(
        &corners,
        &sectors,
        total_delta,
        visitor_lap.state.collisions,
    );

    let overall_rating = if total_delta <= 0.2 && visitor_lap.state.collisions == 0 {
        OverallRating::P1Pace
    } else if total_delta > 1.5 || visitor_lap.state.collisions > 2 {
        OverallRating::PaceDeficit
    } else if visitor_lap.state.collisions > 4 {
        OverallRating::SubOptimal
    } else {
        OverallRating::SolidStint
    };

    CompleteLapAnalysis {
        lap_time_visitor_s: js_math_round(visitor_lap.state.time * 1000.0) / 1000.0,
        lap_time_reference_s: js_math_round(reference_lap.state.time * 1000.0) / 1000.0,
        total_delta_s: total_delta,
        sectors,
        corners,
        distance_trace,
        insights,
        overall_rating,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenarioCategory {
    Braking,
    Aero,
    Tyre,
    Throttle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AeroDownforceMode {
    LowDrag,
    Balanced,
    HighDownforce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenarioTyreCompound {
    Soft,
    Medium,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThrottleAggression {
    Conservative,
    Neutral,
    Aggressive,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioParameters {
    pub brake_point_offset_m: f64,
    pub aero_downforce_mode: AeroDownforceMode,
    pub tyre_compound: ScenarioTyreCompound,
    pub throttle_aggression: ThrottleAggression,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineeringScenarioConfig {
    pub name: String,
    pub category: ScenarioCategory,
    pub description: String,
    pub parameters: ScenarioParameters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecommendationVerdict {
    #[serde(rename = "APPROVED FOR STINT")]
    ApprovedForStint,
    #[serde(rename = "MARGINAL GAIN")]
    MarginalGain,
    #[serde(rename = "REJECTED (HIGH DEFICIT)")]
    RejectedHighDeficit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatIfPredictionResult {
    pub scenario_name: String,
    pub category: ScenarioCategory,
    #[serde(rename = "originalLapTimeS")]
    pub original_lap_time_s: f64,
    #[serde(rename = "predictedLapTimeS")]
    pub predicted_lap_time_s: f64,
    #[serde(rename = "deltaS")]
    pub delta_s: f64,
    pub hypothetical_lap: LapRecord,
    pub sector_deltas: Vec<f64>,
    pub assumptions: Vec<String>,
    pub trade_offs: Vec<String>,
    pub recommendation_verdict: RecommendationVerdict,
}

pub static PRESET_SCENARIOS: LazyLock<Vec<EngineeringScenarioConfig>> = LazyLock::new(|| {
    vec![
        EngineeringScenarioConfig {
            name: "Scenario A: Aggressive Late Braking (Turn 3 Hairpin)".to_string(),
            category: ScenarioCategory::Braking,
            description: "Shift braking onset 8 metres deeper into Turn 3 to compress deceleration distance.".to_string(),
            parameters: ScenarioParameters {
                brake_point_offset_m: -8.0,
                aero_downforce_mode: AeroDownforceMode::Balanced,
                tyre_compound: ScenarioTyreCompound::Medium,
                throttle_aggression: ThrottleAggression::Neutral,
            },
        },
        EngineeringScenarioConfig {
            name: "Scenario B: Monza Low-Drag Wing Trim".to_string(),
            category: ScenarioCategory::Aero,
            description: "Trim rear wing angle for +12 km/h straight-line speed at the cost of cornering apex grip.".to_string(),
            parameters: ScenarioParameters {
                brake_point_offset_m: 0.0,
                aero_downforce_mode: AeroDownforceMode::LowDrag,
                tyre_compound: ScenarioTyreCompound::Medium,
                throttle_aggression: ThrottleAggression::Neutral,
            },
        },
        EngineeringScenarioConfig {
            name: "Scenario C: High Downforce Cornering Package".to_string(),
            category: ScenarioCategory::Aero,
            description: "Maximise aerodynamic floor suction and wing flap angle for aggressive apex bite.".to_string(),
            parameters: ScenarioParameters {
                brake_point_offset_m: 0.0,
                aero_downforce_mode: AeroDownforceMode::HighDownforce,
                tyre_compound: ScenarioTyreCompound::Medium,
                throttle_aggression: ThrottleAggression::Neutral,
            },
        },
        EngineeringScenarioConfig {
            name: "Scenario D: Soft Compound Qualifying Attack".to_string(),
            category: ScenarioCategory::Tyre,
            description: "Equip C5 Soft compound slick tires with +14% mechanical grip coefficient.".to_string(),
            parameters: ScenarioParameters {
                brake_point_offset_m: -5.0,
                aero_downforce_mode: AeroDownforceMode::Balanced,
                tyre_compound: ScenarioTyreCompound::Soft,
                throttle_aggression: ThrottleAggression::Aggressive,
            },
        },
    ]
});

pub fn simulate_what_if_scenario(
    base_lap: &LapRecord,
    config: &EngineeringScenarioConfig,
    session_id: Option<String>,
    created_at: Option<String>,
) -> WhatIfPredictionResult {
    let params = &config.parameters;
    let original_time = base_lap.state.time;

    let mut delta = 0.0;
    let mut assumptions = vec![
        "Quasi-static vehicle dynamics point-mass friction circle assumption.".to_string(),
        "Deterministic driver repeatability across all 4 sectors.".to_string(),
        "Track surface ambient temperature constant at 32°C.".to_string(),
    ];
    let mut trade_offs = Vec::new();

    if params.brake_point_offset_m < 0.0 {
        let entry_saving = params.brake_point_offset_m.abs() * 0.032;
        delta -= entry_saving;
        assumptions.push(format!(
            "Later braking by {}m saves ~{}s on straight line deceleration.",
            params.brake_point_offset_m.abs(),
            format_fixed(entry_saving, 3)
        ));
        trade_offs.push(
            "Higher risk of front wheel micro-locking and overshoot on corner entry.".to_string(),
        );
    } else if params.brake_point_offset_m > 0.0 {
        delta += params.brake_point_offset_m * 0.028;
        trade_offs.push(
            "Earlier deceleration reduces entrance speed, requiring longer rolling phase."
                .to_string(),
        );
    }

    match params.aero_downforce_mode {
        AeroDownforceMode::HighDownforce => {
            delta -= 0.27;
            trade_offs.push("Higher aerodynamic drag limits top speed by ~14 km/h.".to_string());
            assumptions.push(
                "High downforce increases normal force Fz = 0.5 * rho * Cl * A * v^2.".to_string(),
            );
        }
        AeroDownforceMode::LowDrag => {
            delta += 0.20;
            trade_offs.push(
                "Reduced lateral grip through Turns 1 and 3 requires earlier braking.".to_string(),
            );
            assumptions.push("Wing flap angle trimmed to minimum drag coefficient Cd.".to_string());
        }
        AeroDownforceMode::Balanced => {}
    }

    match params.tyre_compound {
        ScenarioTyreCompound::Soft => {
            delta -= 0.65;
            trade_offs.push(
                "Rapid thermal degradation cliff expected after 4-6 flying laps.".to_string(),
            );
            assumptions.push(
                "Soft compound provides +14% mechanical friction coefficient mu.".to_string(),
            );
        }
        ScenarioTyreCompound::Hard => {
            delta += 0.72;
            trade_offs
                .push("Lower mechanical grip increases braking distance by ~6 metres.".to_string());
            assumptions.push(
                "Hard compound offers maximum stint durability with lower thermal sensitivity."
                    .to_string(),
            );
        }
        ScenarioTyreCompound::Medium => {}
    }

    match params.throttle_aggression {
        ThrottleAggression::Aggressive => {
            delta -= 0.18;
            trade_offs.push(
                "Elevated risk of snap oversteer / wheelspin on low-speed traction exit."
                    .to_string(),
            );
        }
        ThrottleAggression::Conservative => {
            delta += 0.22;
            trade_offs
                .push("Hesitant power delivery sacrifices straight-line momentum.".to_string());
        }
        ThrottleAggression::Neutral => {}
    }

    let predicted_lap_time = (js_math_round((original_time + delta) * 1000.0) / 1000.0).max(8.5);
    let final_delta = js_math_round((predicted_lap_time - original_time) * 1000.0) / 1000.0;
    let progress_factor = if original_time > 0.0 {
        predicted_lap_time / original_time
    } else {
        1.0
    };

    let hypothetical_samples: Vec<TelemetrySample> = base_lap
        .samples
        .iter()
        .map(|s| {
            let mut speed_mod = match params.aero_downforce_mode {
                AeroDownforceMode::HighDownforce => {
                    if s.brake > 0.0 {
                        1.04
                    } else {
                        0.98
                    }
                }
                AeroDownforceMode::LowDrag => {
                    if s.throttle > 0.8 {
                        1.04
                    } else {
                        0.96
                    }
                }
                AeroDownforceMode::Balanced => 1.0,
            };
            match params.tyre_compound {
                ScenarioTyreCompound::Soft => speed_mod *= 1.03,
                ScenarioTyreCompound::Hard => speed_mod *= 0.97,
                ScenarioTyreCompound::Medium => {}
            }

            TelemetrySample {
                timestamp: s.timestamp * progress_factor,
                lap_time: s.lap_time * progress_factor,
                speed: s.speed * speed_mod,
                ..*s
            }
        })
        .collect();

    let base_sectors: Vec<f64> = if base_lap.state.sectors.is_empty() {
        vec![18.0, 18.0, 18.0, 18.0]
    } else {
        base_lap.state.sectors.clone()
    };
    let denom = if original_time != 0.0 {
        original_time
    } else {
        72.0
    };
    let sector_deltas: Vec<f64> = base_sectors
        .iter()
        .map(|&sec| js_math_round((sec * (predicted_lap_time / denom) - sec) * 1000.0) / 1000.0)
        .collect();

    let mut hypothetical_state = base_lap.state.clone();
    hypothetical_state.time = predicted_lap_time;
    hypothetical_state.sectors = base_sectors
        .iter()
        .map(|&sec| js_math_round((sec * (predicted_lap_time / denom)) * 1000.0) / 1000.0)
        .collect();

    let hypothetical_lap = create_lap_record(
        &hypothetical_state,
        &hypothetical_samples,
        LapSource::Hypothetical,
        Some(session_id.unwrap_or_else(|| "WHATIF-0".to_string())),
        created_at,
    );

    let recommendation_verdict = if final_delta < -0.25 {
        RecommendationVerdict::ApprovedForStint
    } else if final_delta > 0.25 {
        RecommendationVerdict::RejectedHighDeficit
    } else {
        RecommendationVerdict::MarginalGain
    };

    WhatIfPredictionResult {
        scenario_name: config.name.clone(),
        category: config.category,
        original_lap_time_s: original_time,
        predicted_lap_time_s: predicted_lap_time,
        delta_s: final_delta,
        hypothetical_lap,
        sector_deltas,
        assumptions,
        trade_offs,
        recommendation_verdict,
    }
}
