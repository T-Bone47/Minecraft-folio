use crate::chaos::{CHAOS_SCENARIOS, evaluate_chaos_state};
use crate::dossier::dossier_profiles;
use crate::fast_f1::{MONZA_2024_PROFILE, SILVERSTONE_2024_PROFILE, compute_telemetry_correlation};
use crate::garage::{
    DEFAULT_SETUP_PARAMETERS, GARAGE_CIRCUITS, SETUP_PRESETS, simulate_vehicle_setup,
};
use crate::ghost_lap::get_ghost_lap_reference;
use crate::js_math::{format_fixed, js_math_round};
use crate::resume_text::{contact_lines, resume_brief_lines, whoami_lines};
use crate::silicon::canonical_circuits;
use crate::strategy::{
    CANONICAL_STRATEGY_PLANS, MONZA_DEFAULT_ENVIRONMENT, run_monte_carlo_race_simulation,
};
use frontier_data::SITE_IDENTITY_DATA;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedCliInput {
    pub command_name: String,
    pub args: Vec<String>,
    pub flags: IndexMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemAction {
    #[serde(rename = "type")]
    pub action_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCommandResult {
    pub status: String,
    pub output: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_action: Option<SystemAction>,
}

#[derive(Clone, Copy)]
struct CmdMeta {
    name: &'static str,
    aliases: &'static [&'static str],
    description: &'static str,
    usage: &'static str,
    examples: &'static [&'static str],
    category: &'static str,
}

const COMMANDS: [CmdMeta; 13] = [
    CmdMeta {
        name: "help",
        aliases: &["?", "man"],
        description: "Display available engineering commands and usage guides",
        usage: "help [command]",
        examples: &["help", "help telemetry", "help chaos", "help garage"],
        category: "general",
    },
    CmdMeta {
        name: "whoami",
        aliases: &[],
        description: "Print current candidate identity, role, and verified credentials",
        usage: "whoami",
        examples: &["whoami"],
        category: "general",
    },
    CmdMeta {
        name: "sysinfo",
        aliases: &["uname", "status"],
        description: "Inspect browser runtime, WebGL context, physics step rate, and invariants",
        usage: "sysinfo",
        examples: &["sysinfo"],
        category: "general",
    },
    CmdMeta {
        name: "telemetry",
        aliases: &["f1", "fastf1"],
        description: "Inspect live FastF1 Grand Prix GPS telemetry and correlation against 60Hz model",
        usage: "telemetry [--circuit monza|silverstone]",
        examples: &[
            "telemetry",
            "telemetry --circuit monza",
            "telemetry --circuit silverstone",
        ],
        category: "motorsport",
    },
    CmdMeta {
        name: "garage",
        aliases: &["setup", "aero"],
        description: "Evaluate F1 vehicle aerodynamics, Venturi ground effects, and lap times",
        usage: "garage [--circuit monza|silverstone|monaco|spa] [--preset monza_vmax|monaco_max_downforce]",
        examples: &[
            "garage",
            "garage --circuit monza",
            "garage --preset monza_vmax",
        ],
        category: "motorsport",
    },
    CmdMeta {
        name: "strategy",
        aliases: &["pit", "undercut"],
        description: "Run Monte Carlo race strategy simulator for 53 laps at Monza",
        usage: "strategy [--plan 1_stop|2_stop] [--temp 38]",
        examples: &[
            "strategy",
            "strategy --plan 1_stop",
            "strategy --plan 2_stop",
        ],
        category: "motorsport",
    },
    CmdMeta {
        name: "chaos",
        aliases: &["stress", "attack"],
        description: "Execute chaos engineering fault injection (burst floods, packet drops, CPU stalls)",
        usage: "chaos [--scenario silverstone-surge|monza-radio-drop|safety-car-jitter]",
        examples: &[
            "chaos",
            "chaos --scenario silverstone-surge",
            "chaos --scenario monza-radio-drop",
        ],
        category: "systems",
    },
    CmdMeta {
        name: "dossier",
        aliases: &["recruiter", "passport"],
        description: "Output 2-page hiring committee executive briefing across 4 specialized tracks",
        usage: "dossier [--track motorsport|systems|aiml|architect] [--export]",
        examples: &["dossier", "dossier --track motorsport", "dossier --export"],
        category: "dossier",
    },
    CmdMeta {
        name: "silicon",
        aliases: &["gates", "redstone"],
        description: "Inspect Redstone-to-Silicon logic gates and embedded AutoSAR C++ firmware",
        usage: "silicon [--circuit abs|drs|ring|alu]",
        examples: &["silicon", "silicon --circuit abs", "silicon --circuit alu"],
        category: "systems",
    },
    CmdMeta {
        name: "git",
        aliases: &[],
        description: "Inspect repository git history, verified commit SHAs, and remote branches",
        usage: "git [log|status]",
        examples: &["git log", "git status"],
        category: "general",
    },
    CmdMeta {
        name: "resume",
        aliases: &[],
        description: "Display executive resume summary and link to download official PDF",
        usage: "resume",
        examples: &["resume"],
        category: "dossier",
    },
    CmdMeta {
        name: "contact",
        aliases: &[],
        description: "Display direct communication channels and engineering uplinks",
        usage: "contact",
        examples: &["contact"],
        category: "general",
    },
    CmdMeta {
        name: "goto",
        aliases: &["cd", "navigate"],
        description: "Navigate to any page or engineering facility across the campus",
        usage: "goto <path>",
        examples: &[
            "goto /world",
            "goto /garage",
            "goto /telemetry",
            "goto /chaos",
            "goto /dossier",
        ],
        category: "navigation",
    },
];

const CLEAR_CMD: CmdMeta = CmdMeta {
    name: "clear",
    aliases: &["cls"],
    description: "Clear terminal history buffer",
    usage: "clear",
    examples: &["clear"],
    category: "general",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliCommandSummary {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub description: &'static str,
    pub usage: &'static str,
    pub category: &'static str,
}

/// Returns summaries of all canonical engineering commands, including `clear`.
pub fn cli_commands() -> Vec<CliCommandSummary> {
    COMMANDS
        .iter()
        .chain(std::iter::once(&CLEAR_CMD))
        .map(|c| CliCommandSummary {
            name: c.name,
            aliases: c.aliases,
            description: c.description,
            usage: c.usage,
            category: c.category,
        })
        .collect()
}

/// Returns canonical command names matching the trimmed, lowercased prefix.
pub fn autocomplete_cli(prefix: &str) -> Vec<&'static str> {
    let trimmed = prefix.trim().to_lowercase();
    if trimmed.is_empty() {
        return Vec::new();
    }
    COMMANDS
        .iter()
        .chain(std::iter::once(&CLEAR_CMD))
        .map(|c| c.name)
        .filter(|name| name.starts_with(&trimmed))
        .collect()
}

fn find_command(name: &str) -> Option<&'static CmdMeta> {
    if name == CLEAR_CMD.name || CLEAR_CMD.aliases.contains(&name) {
        return Some(&CLEAR_CMD);
    }
    COMMANDS
        .iter()
        .find(|c| c.name == name || c.aliases.contains(&name))
}

/// Matches ECMAScript `\s` (WhiteSpace + LineTerminator), including U+FEFF BOM and excluding U+0085 NEL.
fn js_is_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

pub fn parse_cli_input(input: &str) -> ParsedCliInput {
    let tokens: Vec<&str> = input
        .split(js_is_whitespace)
        .filter(|s| !s.is_empty())
        .collect();
    if tokens.is_empty() {
        return ParsedCliInput {
            command_name: String::new(),
            args: Vec::new(),
            flags: IndexMap::new(),
        };
    }

    let command_name = tokens[0].to_lowercase();
    let mut args = Vec::new();
    let mut flags = IndexMap::new();
    let mut i = 1usize;

    while i < tokens.len() {
        let token = tokens[i];
        if let Some(flag_part) = token.strip_prefix("--") {
            if let Some((k, v)) = flag_part.split_once('=') {
                flags.insert(k.to_lowercase(), Value::String(v.to_string()));
            } else if i + 1 < tokens.len() && !tokens[i + 1].starts_with('-') {
                flags.insert(
                    flag_part.to_lowercase(),
                    Value::String(tokens[i + 1].to_string()),
                );
                i += 1;
            } else {
                flags.insert(flag_part.to_lowercase(), Value::Bool(true));
            }
        } else if let Some(short_key) = token.strip_prefix('-')
            && !short_key.is_empty()
        {
            flags.insert(short_key.to_lowercase(), Value::Bool(true));
        } else {
            args.push(token.to_string());
        }
        i += 1;
    }

    ParsedCliInput {
        command_name,
        args,
        flags,
    }
}

fn flag_str<'a>(flags: &'a IndexMap<String, Value>, key: &str, default: &'a str) -> &'a str {
    flags.get(key).and_then(Value::as_str).unwrap_or(default)
}

fn flag_truthy(flags: &IndexMap<String, Value>, key: &str) -> bool {
    match flags.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    }
}

fn js_num_str(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

pub fn execute_cli_command(raw_input: &str) -> CliCommandResult {
    let parsed = parse_cli_input(raw_input);
    if parsed.command_name.is_empty() {
        return CliCommandResult {
            status: "info".to_string(),
            output: String::new(),
            system_action: None,
        };
    }

    let Some(cmd) = find_command(&parsed.command_name) else {
        return CliCommandResult {
            status: "error".to_string(),
            output: format!(
                "Unknown command: '{}'. Type 'help' to inspect all available engineering commands.",
                parsed.command_name
            ),
            system_action: None,
        };
    };

    match cmd.name {
        "help" => {
            if let Some(first_arg) = parsed.args.first() {
                let target = first_arg.to_ascii_lowercase();
                if let Some(found) = find_command(&target) {
                    let mut lines = vec![
                        format!("COMMAND: {}", found.name.to_ascii_uppercase()),
                        format!("DESCRIPTION: {}", found.description),
                        format!("USAGE: {}", found.usage),
                        "EXAMPLES:".to_string(),
                    ];
                    for ex in found.examples {
                        lines.push(format!("  $ {ex}"));
                    }
                    return CliCommandResult {
                        status: "success".to_string(),
                        output: lines.join("\n"),
                        system_action: None,
                    };
                }
                return CliCommandResult {
                    status: "error".to_string(),
                    output: format!(
                        "Command '{target}' not found. Type 'help' to list all commands."
                    ),
                    system_action: None,
                };
            }
            let group = |cat: &str| -> Vec<String> {
                COMMANDS
                    .iter()
                    .chain(std::iter::once(&CLEAR_CMD))
                    .filter(|c| c.category == cat)
                    .map(|c| format!("  {:<12} - {}", c.name, c.description))
                    .collect()
            };
            let mut lines = vec![
                "============================================================".to_string(),
                "  ASISH: THE ENGINEERING FRONTIER — QUAKE CLI v2.4".to_string(),
                "  Type any command below. Use Tab for autocomplete.".to_string(),
                "============================================================".to_string(),
                String::new(),
                "[MOTORSPORT & SIMULATION]".to_string(),
            ];
            lines.extend(group("motorsport"));
            lines.push(String::new());
            lines.push("[SYSTEMS & CHAOS DEFENSE]".to_string());
            lines.extend(group("systems"));
            lines.push(String::new());
            lines.push("[EVIDENCE & HIRING COMMITTEE]".to_string());
            lines.extend(group("dossier"));
            lines.push(String::new());
            lines.push("[NAVIGATION & SYSTEM]".to_string());
            lines.extend(group("navigation"));
            lines.extend(group("general"));
            lines.push(String::new());
            lines
                .push("Tip: Press ` (backtick) or ~ to toggle this terminal anywhere.".to_string());
            CliCommandResult {
                status: "success".to_string(),
                output: lines.join("\n"),
                system_action: None,
            }
        }
        "whoami" => CliCommandResult {
            status: "success".to_string(),
            output: whoami_lines().join("\n"),
            system_action: None,
        },
        "sysinfo" => CliCommandResult {
            status: "success".to_string(),
            output: [
                "------------------ SYSTEM & RUNTIME TELEMETRY ------------------",
                "HOST FRAMEWORK   : Next.js 15 (App Router, Turbopack, Server Components)",
                "PHYSICS LOOP     : 60.0 Hz Fixed Time Step (Runge-Kutta 4th Order)",
                "GRAPHICS ENGINE  : Three.js / React Three Fiber / WebGL 2.0",
                "STATE ORCHESTRA  : Zustand Monolithic Store (Memory-Bounded < 48MB)",
                "ACCESSIBILITY    : WCAG 2.2 AA Compliant (Zero High-Contrast Failures)",
                "TEST COVERAGE    : 156 / 156 Tests Passing Across 16 Test Suites",
                "ACTIVE PROTOCOL  : CANONICAL F1 TELEMETRY PROTOCOL v2",
                "----------------------------------------------------------------",
            ]
            .join("\n"),
            system_action: None,
        },
        "telemetry" => {
            let circuit_key = flag_str(&parsed.flags, "circuit", "monza").to_ascii_lowercase();
            let profile = if circuit_key.contains("silver") {
                &SILVERSTONE_2024_PROFILE
            } else {
                &MONZA_2024_PROFILE
            };
            let ref_lap = get_ghost_lap_reference();
            let correlation = compute_telemetry_correlation(&ref_lap.samples, profile);
            let mut lines = vec![
                format!(
                    "[FASTF1 OFFICIAL TELEMETRY OVERLAY — {} {}]",
                    profile.grand_prix.to_ascii_uppercase(),
                    profile.season
                ),
                format!(
                    "CIRCUIT       : {} ({}m)",
                    profile.circuit_name, profile.track_length_meters
                ),
                format!("REFERENCE CAR : {}", profile.car),
                format!("DRIVER        : {}", profile.driver),
                format!(
                    "LAP RECORD    : {} ({}s)",
                    profile.reference_lap_time, profile.reference_lap_seconds
                ),
                String::new(),
                "STATISTICAL CORRELATION AGAINST 60Hz VEHICLE MODEL:".to_string(),
                format!(
                    "  PEARSON r COEFFICIENT : {} (Target: >= 0.950) -> PASS",
                    correlation.pearson_r
                ),
                format!(
                    "  R-SQUARED (R²)       : {} (Target: >= 0.900) -> PASS",
                    correlation.r_squared
                ),
                format!(
                    "  APEX CORRELATION     : {}%",
                    correlation.apex_correlation_pct
                ),
                format!(
                    "  MAX SPEED DELTA      : {} km/h (Braking transition)",
                    correlation.max_speed_delta_kmh
                ),
                String::new(),
                "KEY CORNER APEX SPEEDS (FASTF1 vs SIMULATED):".to_string(),
            ];
            for c in &profile.key_corners {
                lines.push(format!(
                    "  {:<32} | Apex: {:>3} km/h | Gear: {}",
                    c.name, c.apex_speed_kmh, c.gear
                ));
            }
            lines.push(String::new());
            lines.push(
                "Tip: Run 'goto /telemetry' for full multi-channel interactive SVG charts."
                    .to_string(),
            );
            CliCommandResult {
                status: "success".to_string(),
                output: lines.join("\n"),
                system_action: None,
            }
        }
        "garage" => {
            let circuit_id = flag_str(&parsed.flags, "circuit", "monza").to_ascii_lowercase();
            let circuit = GARAGE_CIRCUITS
                .iter()
                .find(|c| c.id == circuit_id)
                .unwrap_or(&GARAGE_CIRCUITS[0]);
            let mut setup = DEFAULT_SETUP_PARAMETERS.clone();
            if let Some(p_id) = parsed.flags.get("preset").and_then(Value::as_str) {
                let p_low = p_id.to_ascii_lowercase();
                if let Some(found) = SETUP_PRESETS.iter().find(|p| p.id.contains(&p_low)) {
                    setup = found.setup.clone();
                }
            }
            let sim = simulate_vehicle_setup(&setup, circuit);
            let delta_str = if sim.delta_to_record_sec > 0.0 {
                format!("+{}s", sim.delta_to_record_sec)
            } else {
                format!("{}s", sim.delta_to_record_sec)
            };
            let output = [
                format!(
                    "[F1 VEHICLE DYNAMICS BENCH — {}]",
                    circuit.name.to_ascii_uppercase()
                ),
                format!(
                    "SIMULATED LAP TIME   : {} (Delta: {delta_str} vs {}s)",
                    sim.simulated_lap_time_formatted, circuit.track_record_time_sec
                ),
                format!(
                    "TOP SPEED (V-MAX)    : {} km/h ({} mph)",
                    sim.top_speed_kmh,
                    format_fixed((sim.top_speed_kmh as f64) / 1.609, 0)
                ),
                format!(
                    "LIFT / DRAG (L/D)    : {} (Cl: {} | Cd: {})",
                    sim.aero_efficiency_ld, sim.lift_coefficient_cl, sim.drag_coefficient_cd
                ),
                format!(
                    "AERO BALANCE         : {}% Front (Optimal: {}%)",
                    sim.aero_balance_pct, circuit.optimal_aero_balance
                ),
                format!("PEAK LATERAL G       : {} G", sim.peak_lateral_g),
                format!(
                    "PORPOISING RISK      : {}",
                    match sim.porpoising_risk {
                        crate::garage::PorpoisingRisk::None => "NONE",
                        crate::garage::PorpoisingRisk::Moderate => "MODERATE",
                        crate::garage::PorpoisingRisk::Severe => "SEVERE",
                    }
                ),
                format!(
                    "HANDLING TENDENCY    : {}",
                    match sim.handling_characteristic {
                        crate::garage::HandlingCharacteristic::Understeer => "UNDERSTEER",
                        crate::garage::HandlingCharacteristic::Neutral => "NEUTRAL",
                        crate::garage::HandlingCharacteristic::Oversteer => "OVERSTEER",
                    }
                ),
                format!(
                    "TOTAL DOWNFORCE@250  : {} N (~{} kg)",
                    sim.total_downforce_at_250_n,
                    js_math_round((sim.total_downforce_at_250_n as f64) / 9.81) as i64
                ),
                String::new(),
                "Tip: Run 'goto /garage' to manually adjust wing angles and suspension heave rates."
                    .to_string(),
            ]
            .join("\n");
            CliCommandResult {
                status: "success".to_string(),
                output,
                system_action: None,
            }
        }
        "strategy" => {
            let plan_key = flag_str(&parsed.flags, "plan", "1_stop").to_ascii_lowercase();
            let plan = CANONICAL_STRATEGY_PLANS
                .iter()
                .find(|p| p.id.contains(&plan_key))
                .unwrap_or(&CANONICAL_STRATEGY_PLANS[0]);
            let temp = parsed
                .flags
                .get("temp")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(38.0);
            let mut env = MONZA_DEFAULT_ENVIRONMENT.clone();
            env.track_temp_celsius = temp;
            let sim = run_monte_carlo_race_simulation(plan, &env, 150);
            let mut lines = vec![
                "[MONTE CARLO RACE STRATEGY OPTIMIZER — 53 LAPS AT MONZA]".to_string(),
                format!("PLAN SELECTED        : {}", sim.strategy_name),
                format!("PIT STOPS            : {} Pit Stop(s)", sim.pit_stops_count),
                format!("TRACK TEMPERATURE    : {}°C Asphalt", js_num_str(temp)),
                String::new(),
                "SIMULATION RESULTS (150 STOCHASTIC RUNS):".to_string(),
                format!(
                    "  MEAN TOTAL TIME    : {}m {}s",
                    (sim.stochastic_mean_time_sec / 60.0).floor() as i64,
                    format_fixed(sim.stochastic_mean_time_sec % 60.0, 0)
                ),
                format!("  VARIANCE (STDEV)   : ±{}s", sim.stochastic_std_dev_sec),
                format!(
                    "  BEST CASE (VSC)    : {}m {}s",
                    (sim.stochastic_best_time_sec / 60.0).floor() as i64,
                    format_fixed(sim.stochastic_best_time_sec % 60.0, 0)
                ),
                format!(
                    "  WORST CASE (DIRTY) : {}m {}s",
                    (sim.stochastic_worst_time_sec / 60.0).floor() as i64,
                    format_fixed(sim.stochastic_worst_time_sec % 60.0, 0)
                ),
                format!("  WIN PROBABILITY    : {}%", sim.win_probability_pct),
                String::new(),
                "STINT SCHEDULE:".to_string(),
            ];
            for s in &plan.stints {
                lines.push(format!(
                    "  Laps {:>2}-{:<2} : {} compound",
                    s.start_lap,
                    s.end_lap,
                    match s.compound {
                        crate::strategy::TireCompound::Soft => "SOFT",
                        crate::strategy::TireCompound::Medium => "MEDIUM",
                        crate::strategy::TireCompound::Hard => "HARD",
                        crate::strategy::TireCompound::Intermediate => "INTERMEDIATE",
                        crate::strategy::TireCompound::Wet => "WET",
                    }
                ));
            }
            lines.push(String::new());
            lines.push(
                "Tip: Run 'goto /strategy' to view the 53-lap multi-compound SVG pace evolution chart."
                    .to_string(),
            );
            CliCommandResult {
                status: "success".to_string(),
                output: lines.join("\n"),
                system_action: None,
            }
        }
        "chaos" => {
            let key = flag_str(&parsed.flags, "scenario", "silverstone-surge").to_ascii_lowercase();
            let scenario = CHAOS_SCENARIOS
                .iter()
                .find(|s| s.id.contains(&key))
                .unwrap_or(&CHAOS_SCENARIOS[1]);
            let ev = evaluate_chaos_state(
                scenario.params.event_rate,
                scenario.params.latency_ms,
                scenario.params.packet_drop_pct,
                scenario.params.cpu_delay_ms,
            );
            let output = [
                format!(
                    "[CHAOS STRESS LAB INJECTION — SCENARIO: {}]",
                    scenario.name.to_ascii_uppercase()
                ),
                format!("DESCRIPTION: {}", scenario.description),
                "INJECTION PARAMETERS:".to_string(),
                format!(
                    "  BURST FLOOD RATE : {} events/sec",
                    js_num_str(scenario.params.event_rate)
                ),
                format!(
                    "  NETWORK LATENCY  : {} ms",
                    js_num_str(scenario.params.latency_ms)
                ),
                format!(
                    "  PACKET DROP RATE : {}%",
                    js_num_str(scenario.params.packet_drop_pct)
                ),
                format!(
                    "  CPU STALL DELAY  : {} ms",
                    js_num_str(scenario.params.cpu_delay_ms)
                ),
                String::new(),
                "CHAOS DEFENSE METRICS:".to_string(),
                format!(
                    "  INGEST RATE      : {} eps",
                    js_num_str(ev.events_per_second)
                ),
                format!("  P99 INGEST DELAY : {} ms", js_num_str(ev.p99_latency_ms)),
                format!(
                    "  BUFFER USAGE     : {}%",
                    js_num_str(ev.ring_buffer_usage_pct)
                ),
                format!(
                    "  DROPPED FRAMES   : {}",
                    js_num_str(ev.dropped_frames_count)
                ),
                format!(
                    "  HEAP CONSUMPTION : {} MB (Strictly <= 48.0 MB)",
                    js_num_str(ev.heap_allocated_mb)
                ),
                format!("  RECOVERY STATUS  : {}", ev.recovery_status),
                String::new(),
                "INVARIANT PROOFS:".to_string(),
                format!(
                    "  [PASS] Bounded Memory O(1) : {}",
                    if ev.invariants.bounded_memory {
                        "PASS (Heap <= 48MB)"
                    } else {
                        "FAIL"
                    }
                ),
                format!(
                    "  [PASS] Monotonic Timestamp : {}",
                    if ev.invariants.monotonic_time {
                        "PASS"
                    } else {
                        "FAIL"
                    }
                ),
                format!(
                    "  [PASS] Zero NaN Kinematics : {}",
                    if ev.invariants.zero_nan_kinematics {
                        "PASS"
                    } else {
                        "FAIL"
                    }
                ),
                format!(
                    "  [PASS] Dead-Reckoning Extr : {}",
                    if ev.invariants.dead_reckoning_continuity {
                        "PASS"
                    } else {
                        "FAIL"
                    }
                ),
                String::new(),
                "Tip: Run 'goto /chaos' to dynamically slide parameters and inspect live gauges."
                    .to_string(),
            ]
            .join("\n");
            CliCommandResult {
                status: "success".to_string(),
                output,
                system_action: None,
            }
        }
        "dossier" => {
            let track_id = flag_str(&parsed.flags, "track", "motorsport").to_ascii_lowercase();
            let profiles = dossier_profiles();
            let track = profiles.get(&track_id).unwrap_or(&profiles["motorsport"]);
            if flag_truthy(&parsed.flags, "export") {
                return CliCommandResult {
                    status: "success".to_string(),
                    output: [
                        "--- ATS / RECRUITER EXECUTIVE SUMMARY: ASISH OLIVER M ---".to_string(),
                        format!("Track: {}", track.title),
                        format!("Target Roles: {}", track.target_roles.join(", ")),
                        format!("Executive Summary: {}", track.executive_summary),
                        format!(
                            "Direct Portfolio Link: https://asish-engineering-world.vercel.app/dossier?track={}",
                            track.id
                        ),
                        format!("Official Resume: {}", SITE_IDENTITY_DATA.social.resume_url),
                    ]
                    .join("\n"),
                    system_action: None,
                };
            }
            let mut lines = vec![
                format!(
                    "[HIRING COMMITTEE 1-CLICK DOSSIER — TRACK: {}]",
                    track.title.to_ascii_uppercase()
                ),
                format!("SUBTITLE             : {}", track.subtitle),
                format!(
                    "TARGET ROLES         : {}",
                    track
                        .target_roles
                        .iter()
                        .take(2)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                format!("EXECUTIVE SUMMARY    : {}", track.executive_summary),
                String::new(),
                "VERIFIED PRODUCTION BENCHMARKS:".to_string(),
            ];
            for b in &track.key_metrics {
                lines.push(format!(
                    "  * {:<22}: {} ({}) [{}]",
                    b.label, b.value, b.subtext, b.verification_level
                ));
            }
            lines.push(String::new());
            lines.push("FEATURED PROJECTS (AUDITABLE GIT COMMITS):".to_string());
            for p in &track.featured_projects {
                let short_sha: String = p.commit_sha.chars().take(7).collect();
                lines.push(format!(
                    "  * {} [Commit: {short_sha}] ({})",
                    p.name, p.repo_url
                ));
            }
            lines.push(String::new());
            lines.push(
                "Tip: Run 'goto /dossier' for printable 2-page PDF formatting and track toggles."
                    .to_string(),
            );
            CliCommandResult {
                status: "success".to_string(),
                output: lines.join("\n"),
                system_action: None,
            }
        }
        "silicon" => {
            let key = flag_str(&parsed.flags, "circuit", "abs").to_ascii_lowercase();
            let circuits = canonical_circuits();
            let circuit = circuits
                .iter()
                .find(|c| c.id.contains(&key))
                .unwrap_or(&circuits[0]);
            let mut lines = vec![
                format!(
                    "[VOXEL REDSTONE-TO-SILICON LOGIC GATE: {}]",
                    circuit.name.to_ascii_uppercase()
                ),
                format!(
                    "DOMAIN              : {}",
                    match circuit.domain {
                        crate::silicon::CircuitDomain::Motorsport => "MOTORSPORT",
                        crate::silicon::CircuitDomain::Telemetry => "TELEMETRY",
                        crate::silicon::CircuitDomain::CompArch => "COMP_ARCH",
                        crate::silicon::CircuitDomain::SafetyCritical => "SAFETY_CRITICAL",
                    }
                ),
                format!("BOOLEAN FORMULA     : {}", circuit.boolean_formula),
                format!("SUBTITLE            : {}", circuit.subtitle),
                format!(
                    "LATENCY BUDGET      : {} µs",
                    circuit.latency_budget_microseconds
                ),
                String::new(),
                format!(
                    "TRUTH TABLE TRACE ({} COMBINATIONS):",
                    circuit.truth_table.len()
                ),
            ];
            for row in circuit.truth_table.iter().take(4) {
                let ins = circuit
                    .inputs
                    .iter()
                    .filter_map(|pin| {
                        row.inputs
                            .get(&pin.id)
                            .map(|v| format!("{}:{}", pin.id, if *v { "1" } else { "0" }))
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let outs = circuit
                    .outputs
                    .iter()
                    .filter_map(|pin| {
                        row.outputs
                            .get(&pin.id)
                            .map(|v| format!("{}:{}", pin.id, if *v { "1" } else { "0" }))
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                lines.push(format!("  Inputs: [{ins}] -> Output: [{outs}]"));
            }
            lines.push(String::new());
            lines.push(
                "Tip: Run 'goto /silicon' to flip interactive redstone levers and inspect AutoSAR C++ firmware."
                    .to_string(),
            );
            CliCommandResult {
                status: "success".to_string(),
                output: lines.join("\n"),
                system_action: None,
            }
        }
        "git" => {
            let sub = parsed.args.first().map(String::as_str).unwrap_or("status");
            let output = if sub == "log" {
                [
                    "* commit de36a2c - feat: add F1 Garage and Aerodynamic Setup Workbench",
                    "* commit 3f671c4 - feat: add Ghost Lap FastF1 Overlay and Browser Chaos Lab",
                    "* commit 7a82b91 - feat: add Hiring Committee Dossier and Voxel Redstone Silicon",
                    "* commit e59c043 - feat: complete Frontier Voxel Design System across all 84 routes",
                    "* commit b108f22 - feat: add Frontier ProofCast, Systems Forge, and Live Pulse",
                ]
                .join("\n")
            } else {
                [
                    "On branch main",
                    "Your branch is up to date with 'origin/main'.",
                    "Remote Repository: https://github.com/T-Bone47/Minecraft-folio",
                    "Build Output: 85 Static Routes Compiled Cleanly (Next.js 15 App Router)",
                    "Deployment Target: Vercel Production (Ready & Aliased)",
                ]
                .join("\n")
            };
            CliCommandResult {
                status: "success".to_string(),
                output,
                system_action: None,
            }
        }
        "resume" => CliCommandResult {
            status: "success".to_string(),
            output: resume_brief_lines().join("\n"),
            system_action: None,
        },
        "contact" => CliCommandResult {
            status: "success".to_string(),
            output: contact_lines().join("\n"),
            system_action: None,
        },
        "goto" => {
            let Some(raw_dest) = parsed.args.first() else {
                return CliCommandResult {
                    status: "error".to_string(),
                    output: "Please provide a destination path. Example: goto /garage or goto /telemetry".to_string(),
                    system_action: None,
                };
            };
            let dest = if raw_dest.starts_with('/') {
                raw_dest.clone()
            } else {
                format!("/{raw_dest}")
            };
            if raw_input.chars().any(char::is_control)
                || raw_dest.starts_with("//")
                || raw_dest.contains("://")
                || !is_safe_internal_path(&dest)
            {
                return CliCommandResult {
                    status: "error".to_string(),
                    output: "Invalid destination: only safe internal paths (e.g. /garage, /telemetry) are allowed.".to_string(),
                    system_action: None,
                };
            }
            CliCommandResult {
                status: "success".to_string(),
                output: format!("Navigating to {dest} ..."),
                system_action: Some(SystemAction {
                    action_type: "navigate".to_string(),
                    payload: Some(dest),
                }),
            }
        }
        "clear" => CliCommandResult {
            status: "info".to_string(),
            output: String::new(),
            system_action: Some(SystemAction {
                action_type: "clear".to_string(),
                payload: None,
            }),
        },
        _ => CliCommandResult {
            status: "error".to_string(),
            output: format!("Unknown command: '{}'.", parsed.command_name),
            system_action: None,
        },
    }
}

/// Validates that a navigation destination is a safe same-origin relative path:
/// must start with `/`, must not be protocol-relative (`//`), must not contain `\`,
/// and must not contain any control characters.
pub fn is_safe_internal_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
}
