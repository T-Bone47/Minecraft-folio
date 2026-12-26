use crate::js_math::{format_fixed, js_math_round, round_decimals};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

const PROJECTS_JSON: &str = include_str!("../data/multiverse_projects.json");
const EVIDENCE_JSON: &str = include_str!("../data/multiverse_evidence.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiverseProject {
    pub id: String,
    pub slug: String,
    pub repository_url: String,
    pub commit_sha: String,
    pub theme_color: String,
    pub portal_offset: [f64; 3],
    pub key_metrics: Vec<Value>,
    pub role_relevance: Value,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

static PROJECTS_CACHE: LazyLock<Vec<MultiverseProject>> = LazyLock::new(|| {
    serde_json::from_str(PROJECTS_JSON).expect("valid embedded multiverse_projects.json")
});

static EVIDENCE_CACHE: LazyLock<IndexMap<String, Value>> = LazyLock::new(|| {
    serde_json::from_str(EVIDENCE_JSON).expect("valid embedded multiverse_evidence.json")
});

pub fn get_all_multiverse_projects() -> &'static [MultiverseProject] {
    &PROJECTS_CACHE
}

pub fn get_multiverse_project_by_id(id: &str) -> Option<&'static MultiverseProject> {
    PROJECTS_CACHE.iter().find(|p| p.id == id)
}

pub fn get_multiverse_project_by_slug(slug: &str) -> Option<&'static MultiverseProject> {
    PROJECTS_CACHE.iter().find(|p| p.slug == slug)
}

pub fn multiverse_evidence_records() -> &'static IndexMap<String, Value> {
    &EVIDENCE_CACHE
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceMindDemoState {
    pub current_lap: u32,
    pub total_laps: u32,
    pub track_condition: String,
    pub safety_car_status: String,
    pub current_position: u32,
    pub gap_to_p2: f64,
    pub current_tyre_compound: String,
    pub current_tyre_age: u32,
    pub candidate_strategy: String,
    pub pit_loss_delta_sec: f64,
    pub reentry_position: u32,
    pub reentry_gap_sec: f64,
    pub tyre_grip_advantage_percent: f64,
    pub net_race_time_delta_sec: f64,
    pub recommended_action: String,
    pub overtake_probability_percent: i64,
    pub is_evaluating: bool,
}

pub static INITIAL_RACEMIND_DEMO_STATE: LazyLock<RaceMindDemoState> =
    LazyLock::new(|| RaceMindDemoState {
        current_lap: 28,
        total_laps: 52,
        track_condition: "DRY".to_string(),
        safety_car_status: "FULL_SAFETY_CAR".to_string(),
        current_position: 1,
        gap_to_p2: 8.4,
        current_tyre_compound: "HARD".to_string(),
        current_tyre_age: 24,
        candidate_strategy: "BOX_FOR_SOFTS".to_string(),
        pit_loss_delta_sec: 12.5,
        reentry_position: 2,
        reentry_gap_sec: -4.1,
        tyre_grip_advantage_percent: 22.5,
        net_race_time_delta_sec: 6.8,
        recommended_action: "BOX NOW — High Probability Win via Soft Compound Pace Advantage"
            .to_string(),
        overtake_probability_percent: 88,
        is_evaluating: false,
    });

pub const MAX_RACEMIND_LAPS: u32 = 200;
pub const MAX_REPLAY_DELTA_SEC: f64 = 3_600.0;
pub const MAX_REPLAY_PLAYBACK_SPEED: f64 = 100.0;

pub fn try_evaluate_racemind_strategy(
    state: &RaceMindDemoState,
) -> Result<RaceMindDemoState, String> {
    if state.total_laps == 0 || state.total_laps > MAX_RACEMIND_LAPS {
        return Err(format!(
            "totalLaps must be between 1 and {MAX_RACEMIND_LAPS}."
        ));
    }
    if state.current_lap > state.total_laps {
        return Err("currentLap must not exceed totalLaps.".to_string());
    }
    if !state.gap_to_p2.is_finite() {
        return Err("gapToP2 must be a finite number.".to_string());
    }
    Ok(evaluate_racemind_strategy(state))
}

pub fn evaluate_racemind_strategy(state: &RaceMindDemoState) -> RaceMindDemoState {
    let bounded_total = state.total_laps.min(MAX_RACEMIND_LAPS);
    let bounded_current = state.current_lap.min(bounded_total);
    let laps_remaining_u32 = bounded_total.saturating_sub(bounded_current).max(1);
    let laps_remaining = laps_remaining_u32 as f64;
    let pit_loss = match state.safety_car_status.as_str() {
        "FULL_SAFETY_CAR" => 12.5,
        "VSC" => 16.0,
        _ => 22.0,
    };

    let compound_pace_base = |c: &str| match c {
        "SOFT" => 0.0,
        "MEDIUM" => 0.40,
        "HARD" => 0.95,
        _ => 0.0,
    };
    let compound_wear_exp = |c: &str| match c {
        "SOFT" => 1.50,
        "MEDIUM" => 1.30,
        "HARD" => 1.15,
        _ => 1.20,
    };
    let compound_wear_alpha = |c: &str| match c {
        "SOFT" => 0.030,
        "MEDIUM" => 0.020,
        "HARD" => 0.014,
        _ => 0.015,
    };

    let cur_alpha = compound_wear_alpha(&state.current_tyre_compound);
    let cur_exp = compound_wear_exp(&state.current_tyre_compound);
    let mut stay_out_deg = 0.0;
    for k in 1..=laps_remaining_u32 {
        let age = state.current_tyre_age.saturating_add(k) as f64;
        stay_out_deg += cur_alpha * age.powf(cur_exp) + 0.5;
    }

    let (candidate_compound, box_loss, tyre_adv, grip_adv_per_lap) =
        match state.candidate_strategy.as_str() {
            "STAY_OUT" => ("MEDIUM", 0.0, 0.0, 0.0),
            "BOX_FOR_SOFTS" => (
                "SOFT",
                pit_loss,
                25.0 - state.current_tyre_age as f64 * 0.3,
                1.15,
            ),
            "BOX_FOR_MEDIUMS" => (
                "MEDIUM",
                pit_loss,
                18.0 - state.current_tyre_age as f64 * 0.25,
                0.80,
            ),
            "BOX_FOR_HARDS" => (
                "HARD",
                pit_loss,
                10.0 - state.current_tyre_age as f64 * 0.15,
                0.40,
            ),
            _ => ("MEDIUM", 0.0, 0.0, 0.0),
        };

    let new_tyre_deg = if state.candidate_strategy != "STAY_OUT" {
        let t_alpha = compound_wear_alpha(candidate_compound);
        let t_exp = compound_wear_exp(candidate_compound);
        let base = compound_pace_base(candidate_compound);
        (1..=laps_remaining_u32)
            .map(|k| base + t_alpha * (k as f64).powf(t_exp))
            .sum()
    } else {
        stay_out_deg
    };

    let net_delta = (stay_out_deg - new_tyre_deg) + (grip_adv_per_lap * laps_remaining) - box_loss;
    let reentry_gap = state.gap_to_p2 - box_loss;
    let reentry_pos = if reentry_gap > 0.0 {
        state.current_position
    } else {
        state.current_position + 1
    };

    let overtake_prob = if reentry_pos > 1 {
        let pace_diff = (stay_out_deg / laps_remaining) - (new_tyre_deg / laps_remaining);
        (js_math_round(pace_diff * 28.0 + laps_remaining * 1.5) as i64).clamp(12, 96)
    } else {
        95
    };

    let rec_action = if net_delta > 2.0 && state.candidate_strategy != "STAY_OUT" {
        format!(
            "BOX NOW — Pitting for {candidate_compound} saves ~{}s by race finish",
            format_fixed(net_delta, 1)
        )
    } else if net_delta <= 0.0 && state.candidate_strategy != "STAY_OUT" {
        "STAY OUT — Pitting surrenders vital track position with insufficient tyre delta"
            .to_string()
    } else {
        "STAY OUT — Maintain Track Position".to_string()
    };

    let mut out = state.clone();
    out.pit_loss_delta_sec = round_decimals(pit_loss, 1);
    out.reentry_position = reentry_pos;
    out.reentry_gap_sec = round_decimals(reentry_gap, 1);
    out.tyre_grip_advantage_percent = round_decimals(tyre_adv, 1).clamp(0.0, 40.0);
    out.net_race_time_delta_sec = round_decimals(net_delta, 1);
    out.recommended_action = rec_action;
    out.overtake_probability_percent = overtake_prob;
    out.is_evaluating = false;
    out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveF1DriverLap {
    pub driver_id: String,
    pub position: u32,
    pub gap_to_leader: f64,
    #[serde(rename = "speedTrapKmH")]
    pub speed_trap_km_h: f64,
    pub last_event_latency_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveF1DemoState {
    pub is_playing: bool,
    pub playback_speed: f64,
    pub current_event_index: usize,
    pub total_canonical_events: usize,
    pub telemetry_stream_rate: f64,
    pub drivers: Vec<LiveF1DriverLap>,
}

pub static INITIAL_LIVE_F1_DEMO_STATE: LazyLock<LiveF1DemoState> = LazyLock::new(|| {
    let mk = |id: &str, pos: u32, gap: f64, speed: f64, lat: f64| LiveF1DriverLap {
        driver_id: id.to_string(),
        position: pos,
        gap_to_leader: gap,
        speed_trap_km_h: speed,
        last_event_latency_ms: lat,
    };
    LiveF1DemoState {
        is_playing: true,
        playback_speed: 1.0,
        current_event_index: 482_190,
        total_canonical_events: 1_067_193,
        telemetry_stream_rate: 2648.0,
        drivers: vec![
            mk("VER", 1, 0.0, 326.4, 0.08),
            mk("NOR", 2, 1.42, 328.1, 0.11),
            mk("LEC", 3, 4.85, 325.0, 0.09),
            mk("PIA", 4, 6.12, 327.8, 0.10),
            mk("RUS", 5, 12.80, 323.5, 0.12),
            mk("HAM", 6, 13.92, 324.2, 0.09),
            mk("SAI", 7, 24.15, 329.0, 0.10),
            mk("ALO", 8, 26.80, 322.8, 0.13),
        ],
    }
});

pub fn step_live_f1_replay(state: &LiveF1DemoState, delta_sec: f64, seed: u32) -> LiveF1DemoState {
    if !state.is_playing
        || !delta_sec.is_finite()
        || delta_sec < 0.0
        || delta_sec > MAX_REPLAY_DELTA_SEC
        || !state.playback_speed.is_finite()
        || state.playback_speed < 0.0
        || state.playback_speed > MAX_REPLAY_PLAYBACK_SPEED
        || !state.telemetry_stream_rate.is_finite()
        || state.telemetry_stream_rate < 0.0
    {
        return state.clone();
    }
    let raw_inc = js_math_round(state.telemetry_stream_rate * delta_sec * state.playback_speed);
    if !raw_inc.is_finite() || raw_inc < 0.0 {
        return state.clone();
    }
    let total = state.total_canonical_events.max(1);
    let inc = raw_inc.rem_euclid(total as f64) as usize;
    let total_u128 = total as u128;
    let next_idx = (((state.current_event_index % total) as u128 + (inc % total) as u128)
        % total_u128) as usize;
    let mut s = seed;
    let mut rand = || -> f64 {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s as f64) / 4294967296.0
    };
    let drivers = state
        .drivers
        .iter()
        .map(|d| {
            let jitter = (rand() - 0.5) * 0.05 * state.playback_speed;
            let new_gap = if d.position == 1 {
                0.0
            } else {
                (d.gap_to_leader + jitter).max(0.0)
            };
            LiveF1DriverLap {
                driver_id: d.driver_id.clone(),
                position: d.position,
                gap_to_leader: round_decimals(new_gap, 2),
                speed_trap_km_h: round_decimals(d.speed_trap_km_h + (rand() - 0.5) * 0.6, 1),
                last_event_latency_ms: round_decimals(0.08 + rand() * 0.04, 2),
            }
        })
        .collect();
    LiveF1DemoState {
        is_playing: state.is_playing,
        playback_speed: state.playback_speed,
        current_event_index: next_idx,
        total_canonical_events: state.total_canonical_events,
        telemetry_stream_rate: state.telemetry_stream_rate,
        drivers,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentinelIncident {
    pub id: String,
    pub control_code: String,
    pub status: String,
    pub recommended_remediation: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentinelDemoState {
    pub active_incidents: Vec<SentinelIncident>,
    pub governance_score: f64,
    pub remediation_audit_log: Vec<String>,
}

pub static INITIAL_SENTINEL_DEMO_STATE: LazyLock<SentinelDemoState> = LazyLock::new(|| {
    SentinelDemoState {
        active_incidents: vec![
            SentinelIncident {
                id: "INC-01".to_string(),
                control_code: "NIST-AI-MEASURE-2.3".to_string(),
                status: "INVESTIGATING".to_string(),
                recommended_remediation:
                    "Apply rate-limiting throttle and route queries to hardened fallback model"
                        .to_string(),
            },
            SentinelIncident {
                id: "INC-02".to_string(),
                control_code: "ISO-42001-A.9.2".to_string(),
                status: "DETECTED".to_string(),
                recommended_remediation:
                    "Immediate sandbox containment and circuit breaker disconnect".to_string(),
            },
            SentinelIncident {
                id: "INC-03".to_string(),
                control_code: "SOC2-CC6.1".to_string(),
                status: "DETECTED".to_string(),
                recommended_remediation:
                    "Automated stream redaction filter and cryptographic audit logging".to_string(),
            },
        ],
        governance_score: 94.2,
        remediation_audit_log: vec![
            "[03:10:00] Sentinel Gateway initialized with HMAC SHA-256 evidence chain verification.".to_string(),
        ],
    }
});

pub fn execute_sentinel_remediation(
    state: &SentinelDemoState,
    incident_id: &str,
    timestamp_hms: &str,
) -> SentinelDemoState {
    let mut updated_incidents = state.active_incidents.clone();
    let mut found_code = "UNKNOWN";
    let mut found_rem = "Containment applied";
    for inc in &mut updated_incidents {
        if inc.id == incident_id {
            inc.status = "REMEDIATED".to_string();
            found_code = state
                .active_incidents
                .iter()
                .find(|x| x.id == incident_id)
                .map(|x| x.control_code.as_str())
                .unwrap_or("UNKNOWN");
            found_rem = state
                .active_incidents
                .iter()
                .find(|x| x.id == incident_id)
                .map(|x| x.recommended_remediation.as_str())
                .unwrap_or("Containment applied");
        }
    }
    let log_msg = format!(
        "[{timestamp_hms}] Remediated {incident_id} ({found_code}): {found_rem}. Cryptographic evidence sealed."
    );
    let mut log = Vec::with_capacity(8);
    log.push(log_msg);
    log.extend(state.remediation_audit_log.iter().take(7).cloned());

    SentinelDemoState {
        active_incidents: updated_incidents,
        governance_score: (state.governance_score + 1.8).min(99.4),
        remediation_audit_log: log,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VyaparLedgerEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    #[serde(rename = "type")]
    pub entry_type: Option<String>,
    pub entity: Option<String>,
    pub item: Option<String>,
    pub qty: Option<f64>,
    pub rate: Option<f64>,
    pub total_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VyaparPulseDemoState {
    pub is_network_online: bool,
    pub ledger_entries: Vec<VyaparLedgerEntry>,
    pub offline_queue_count: usize,
    pub reconciled_count: usize,
}

pub static INITIAL_VYAPARPULSE_DEMO_STATE: LazyLock<VyaparPulseDemoState> =
    LazyLock::new(|| VyaparPulseDemoState {
        is_network_online: true,
        ledger_entries: vec![],
        offline_queue_count: 0,
        reconciled_count: 3,
    });

fn parse_leading_number(s: &str) -> Option<(f64, &str)> {
    let mut end = 0usize;
    let mut seen_dot = false;
    for (idx, ch) in s.char_indices() {
        if ch.is_ascii_digit() {
            end = idx + ch.len_utf8();
        } else if ch == '.' && !seen_dot && end > 0 {
            seen_dot = true;
            end = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 || s[..end].ends_with('.') {
        return None;
    }
    s[..end].parse::<f64>().ok().map(|n| (n, &s[end..]))
}

pub fn parse_natural_language_transaction(text: &str) -> VyaparLedgerEntry {
    let lower = text.to_ascii_lowercase();

    // First number optionally followed by unit word
    let mut qty = 1.0;
    for (idx, ch) in lower.char_indices() {
        if ch.is_ascii_digit()
            && let Some((n, _)) = parse_leading_number(&lower[idx..])
        {
            qty = n;
            break;
        }
    }

    // Rate after at/@/for/rs/rupees/inr
    let mut rate = 50.0;
    let tokens: Vec<&str> = lower.split_whitespace().collect();
    for i in 0..tokens.len() {
        let tok = tokens[i];
        if matches!(tok, "at" | "@" | "for" | "rs" | "rupees" | "inr")
            && let Some(next) = tokens.get(i + 1)
            && let Some((n, _)) = parse_leading_number(next)
        {
            rate = n;
            break;
        }
        if let Some(rest) = tok.strip_prefix('@')
            && let Some((n, _)) = parse_leading_number(rest)
        {
            rate = n;
            break;
        }
    }

    // Entity after to/from/for/by
    let mut entity = "Walk-in Customer".to_string();
    let orig_tokens: Vec<&str> = text.split_whitespace().collect();
    for i in 0..orig_tokens.len() {
        let lw = orig_tokens[i].to_ascii_lowercase();
        if matches!(lw.as_str(), "to" | "from" | "for" | "by") {
            let mut name_parts = Vec::new();
            for next in orig_tokens.iter().skip(i + 1).take(2) {
                let letters: String = next
                    .chars()
                    .take_while(|c| c.is_ascii_alphabetic())
                    .collect();
                if letters.is_empty() {
                    break;
                }
                let mut chars = letters.chars();
                if let Some(first) = chars.next() {
                    let cap = format!("{}{}", first.to_ascii_uppercase(), chars.as_str());
                    name_parts.push(cap);
                }
                if letters.len() < next.len() {
                    break;
                }
            }
            if !name_parts.is_empty() {
                entity = name_parts.join(" ");
                break;
            }
        }
    }

    let item = if lower.contains("sugar") {
        "Refined Sugar"
    } else if lower.contains("rice") {
        "Basmati Rice"
    } else if lower.contains("oil") {
        "Cooking Oil"
    } else if lower.contains("dal") || lower.contains("lentils") {
        "Chana Dal"
    } else if lower.contains("flour") || lower.contains("atta") {
        "Wheat Flour"
    } else {
        "Commodity Item"
    };

    let entry_type = if lower.contains("bought") || lower.contains("purchased") {
        "PURCHASE"
    } else if lower.contains("credit") || lower.contains("khata") || lower.contains("udhar") {
        "CREDIT"
    } else {
        "SALE"
    };

    VyaparLedgerEntry {
        id: None,
        timestamp: None,
        entry_type: Some(entry_type.to_string()),
        entity: Some(entity),
        item: Some(item.to_string()),
        qty: Some(qty),
        rate: Some(rate),
        total_amount: Some(round_decimals(qty * rate, 2)),
        sync_status: None,
        hash: None,
    }
}

pub fn commit_vyapar_transaction(
    state: &VyaparPulseDemoState,
    entry: &VyaparLedgerEntry,
    timestamp: &str,
    hash: &str,
) -> VyaparPulseDemoState {
    let sync_status = if state.is_network_online {
        "SYNCED_TO_CORE"
    } else {
        "QUEUED_OFFLINE"
    };
    let qty = entry.qty.unwrap_or(1.0);
    let rate = entry.rate.unwrap_or(10.0);
    let new_entry = VyaparLedgerEntry {
        id: Some(format!("TX-{}", 900 + state.ledger_entries.len() + 1)),
        timestamp: Some(timestamp.to_string()),
        entry_type: Some(
            entry
                .entry_type
                .clone()
                .unwrap_or_else(|| "SALE".to_string()),
        ),
        entity: Some(
            entry
                .entity
                .clone()
                .unwrap_or_else(|| "Customer".to_string()),
        ),
        item: Some(
            entry
                .item
                .clone()
                .unwrap_or_else(|| "Commodity".to_string()),
        ),
        qty: Some(qty),
        rate: Some(rate),
        total_amount: Some(entry.total_amount.unwrap_or(qty * rate)),
        sync_status: Some(sync_status.to_string()),
        hash: Some(hash.to_string()),
    };

    let mut entries = Vec::with_capacity(state.ledger_entries.len() + 1);
    entries.push(new_entry);
    entries.extend(state.ledger_entries.iter().cloned());

    VyaparPulseDemoState {
        is_network_online: state.is_network_online,
        ledger_entries: entries,
        offline_queue_count: if sync_status == "QUEUED_OFFLINE" {
            state.offline_queue_count + 1
        } else {
            state.offline_queue_count
        },
        reconciled_count: if sync_status == "SYNCED_TO_CORE" {
            state.reconciled_count + 1
        } else {
            state.reconciled_count
        },
    }
}

pub fn reconcile_offline_queue(state: &VyaparPulseDemoState) -> VyaparPulseDemoState {
    if state.offline_queue_count == 0 {
        return state.clone();
    }
    let reconciled_entries = state
        .ledger_entries
        .iter()
        .cloned()
        .map(|mut e| {
            e.sync_status = Some("SYNCED_TO_CORE".to_string());
            e
        })
        .collect();
    VyaparPulseDemoState {
        is_network_online: true,
        ledger_entries: reconciled_entries,
        reconciled_count: state.reconciled_count + state.offline_queue_count,
        offline_queue_count: 0,
    }
}
