use crate::js_math::{format_fixed, round_decimals};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};
use std::sync::LazyLock;

pub const MAX_BLUEPRINT_JSON_BYTES: usize = 262_144;
pub const MAX_BLUEPRINT_NODES: usize = 128;
pub const MAX_BLUEPRINT_EDGES: usize = 512;
pub const MAX_FIXTURE_PACKETS: usize = 5_000;
pub const LRU_CACHE_CAPACITY: usize = 200;
pub const MAX_STEP_LOGS: usize = 40;

const BLOCKS_JSON: &str = include_str!("../data/forge_blocks.json");
const PRESETS_JSON: &str = include_str!("../data/forge_presets.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgePort {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub port_type: String,
    pub direction: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgeBlockDefinition {
    #[serde(rename = "type")]
    pub block_type: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub input_ports: Vec<ForgePort>,
    pub output_ports: Vec<ForgePort>,
    pub color: String,
    #[serde(default)]
    pub required_for_valid_pipeline: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgeNode {
    pub id: String,
    pub block_type: String,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub config: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgeEdge {
    pub id: String,
    pub source_node_id: String,
    pub source_port_id: String,
    pub target_node_id: String,
    pub target_port_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgeBlueprint {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub recommended_role: Option<String>,
    pub nodes: Vec<ForgeNode>,
    pub edges: Vec<ForgeEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationIssue {
    pub severity: String,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphValidationResult {
    pub valid: bool,
    pub issues: Vec<ValidationIssue>,
    pub topological_order: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvariantResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionLogEntry {
    pub step: usize,
    pub node_id: String,
    pub node_name: String,
    pub event_type: String,
    pub status: String,
    pub message: String,
    pub timestamp_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionTrace {
    pub success: bool,
    pub total_events_processed: usize,
    pub dropped_events: usize,
    pub corrupted_events_handled: usize,
    pub duplicate_events_detected: usize,
    pub invariants_passed: bool,
    pub invariants: Vec<InvariantResult>,
    pub p50_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub step_logs: Vec<ExecutionLogEntry>,
    pub debrief_summary: String,
    pub executed_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryPacketFixture {
    pub id: String,
    pub driver_id: String,
    pub session_time_ms: i64,
    pub speed_kph: f64,
    pub throttle_pct: f64,
    pub gear: i32,
    pub lap_number: i32,
    #[serde(default)]
    pub is_duplicate: Option<bool>,
    #[serde(default)]
    pub is_corrupt: Option<bool>,
    #[serde(default)]
    pub corrupt_reason: Option<String>,
}

static BLOCKS_CACHE: LazyLock<IndexMap<String, ForgeBlockDefinition>> =
    LazyLock::new(|| serde_json::from_str(BLOCKS_JSON).expect("valid embedded forge_blocks.json"));

static PRESETS_CACHE: LazyLock<IndexMap<String, ForgeBlueprint>> = LazyLock::new(|| {
    serde_json::from_str(PRESETS_JSON).expect("valid embedded forge_presets.json")
});

pub fn forge_blocks() -> &'static IndexMap<String, ForgeBlockDefinition> {
    &BLOCKS_CACHE
}

pub fn preset_blueprints() -> &'static IndexMap<String, ForgeBlueprint> {
    &PRESETS_CACHE
}

pub fn generate_telemetry_fixtures(count: usize) -> Vec<TelemetryPacketFixture> {
    let bounded = count.min(MAX_FIXTURE_PACKETS);
    let mut fixtures = Vec::with_capacity(bounded + 10);
    let base_time: i64 = 1_714_000_000_000;

    for i in 0..bounded {
        let lap_num = (i / 30) as i32 + 1;
        let speed = 180.0 + (i as f64 / 5.0).sin() * 110.0;
        let throttle = if speed > 200.0 { 1.0 } else { 0.6 };
        fixtures.push(TelemetryPacketFixture {
            id: format!("pkt-{}", i + 1),
            driver_id: "VER".to_string(),
            session_time_ms: base_time + (i as i64) * 16,
            speed_kph: round_decimals(speed, 1),
            throttle_pct: throttle,
            gear: ((speed / 40.0).floor() as i32 + 1).clamp(1, 8),
            lap_number: lap_num,
            is_duplicate: None,
            is_corrupt: None,
            corrupt_reason: None,
        });
    }

    let duplicate_indices = [12usize, 25, 38, 45, 59, 68, 77, 84, 91, 95];
    for idx in duplicate_indices {
        if let Some(existing) = fixtures.get(idx).cloned() {
            let dup = TelemetryPacketFixture {
                id: format!("{}-DUP", existing.id),
                is_duplicate: Some(true),
                ..existing
            };
            fixtures.insert(idx + 1, dup);
        }
    }

    let corrupt_indices = [18usize, 32, 54, 71, 88, 102];
    for idx in corrupt_indices {
        if let Some(slot) = fixtures.get_mut(idx) {
            slot.speed_kph = if idx.is_multiple_of(2) { 840.5 } else { -12.0 };
            slot.is_corrupt = Some(true);
            slot.corrupt_reason = Some(
                if idx.is_multiple_of(2) {
                    "SPEED_EXCEEDS_MAX_380"
                } else {
                    "NEGATIVE_SPEED"
                }
                .to_string(),
            );
        }
    }

    fixtures
}

pub fn validate_forge_blueprint(blueprint: &ForgeBlueprint) -> GraphValidationResult {
    let blocks = forge_blocks();
    let mut issues: Vec<ValidationIssue> = Vec::new();
    let mut node_map: IndexMap<&str, &ForgeNode> = IndexMap::new();

    if blueprint.nodes.len() > MAX_BLUEPRINT_NODES {
        issues.push(ValidationIssue {
            severity: "error".to_string(),
            code: "MAX_NODES_EXCEEDED".to_string(),
            message: format!("Blueprint exceeds maximum of {MAX_BLUEPRINT_NODES} nodes."),
            node_id: None,
            edge_id: None,
        });
    }
    if blueprint.edges.len() > MAX_BLUEPRINT_EDGES {
        issues.push(ValidationIssue {
            severity: "error".to_string(),
            code: "MAX_EDGES_EXCEEDED".to_string(),
            message: format!("Blueprint exceeds maximum of {MAX_BLUEPRINT_EDGES} edges."),
            node_id: None,
            edge_id: None,
        });
    }

    if !issues.is_empty() {
        return GraphValidationResult {
            valid: false,
            issues,
            topological_order: Vec::new(),
        };
    }

    for node in &blueprint.nodes {
        if node_map.contains_key(node.id.as_str()) {
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "DUPLICATE_NODE_ID".to_string(),
                message: format!("Duplicate node id {}", node.id),
                node_id: Some(node.id.clone()),
                edge_id: None,
            });
        } else {
            node_map.insert(node.id.as_str(), node);
        }
        if !blocks.contains_key(&node.block_type) {
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "UNKNOWN_BLOCK_TYPE".to_string(),
                message: format!(
                    "Node {} uses unknown block type {}",
                    node.id, node.block_type
                ),
                node_id: Some(node.id.clone()),
                edge_id: None,
            });
        }
    }

    // 1. Edge validity & port type matching
    for edge in &blueprint.edges {
        let Some(src_node) = node_map.get(edge.source_node_id.as_str()).copied() else {
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "INVALID_SOURCE_NODE".to_string(),
                message: format!(
                    "Edge {} references non-existent source node {}",
                    edge.id, edge.source_node_id
                ),
                node_id: None,
                edge_id: Some(edge.id.clone()),
            });
            continue;
        };

        let Some(tgt_node) = node_map.get(edge.target_node_id.as_str()).copied() else {
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "INVALID_TARGET_NODE".to_string(),
                message: format!(
                    "Edge {} references non-existent target node {}",
                    edge.id, edge.target_node_id
                ),
                node_id: None,
                edge_id: Some(edge.id.clone()),
            });
            continue;
        };

        let src_block = blocks.get(&src_node.block_type);
        let tgt_block = blocks.get(&tgt_node.block_type);

        let src_port =
            src_block.and_then(|b| b.output_ports.iter().find(|p| p.id == edge.source_port_id));
        let tgt_port =
            tgt_block.and_then(|b| b.input_ports.iter().find(|p| p.id == edge.target_port_id));

        let Some(src_port) = src_port else {
            let label = src_block
                .map(|b| b.name.as_str())
                .unwrap_or(&src_node.block_type);
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "INVALID_SOURCE_PORT".to_string(),
                message: format!("Block {label} has no output port {}", edge.source_port_id),
                node_id: Some(src_node.id.clone()),
                edge_id: Some(edge.id.clone()),
            });
            continue;
        };

        let Some(tgt_port) = tgt_port else {
            let label = tgt_block
                .map(|b| b.name.as_str())
                .unwrap_or(&tgt_node.block_type);
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "INVALID_TARGET_PORT".to_string(),
                message: format!("Block {label} has no input port {}", edge.target_port_id),
                node_id: Some(tgt_node.id.clone()),
                edge_id: Some(edge.id.clone()),
            });
            continue;
        };

        if src_port.port_type != tgt_port.port_type {
            let src_name = src_block
                .map(|b| b.name.as_str())
                .unwrap_or(&src_node.block_type);
            let tgt_name = tgt_block
                .map(|b| b.name.as_str())
                .unwrap_or(&tgt_node.block_type);
            issues.push(ValidationIssue {
                severity: "error".to_string(),
                code: "PORT_TYPE_MISMATCH".to_string(),
                message: format!(
                    "Type mismatch: {} cannot connect to {} (Between {src_name} and {tgt_name})",
                    src_port.port_type, tgt_port.port_type
                ),
                node_id: None,
                edge_id: Some(edge.id.clone()),
            });
        }
    }

    // 2. Kahn's topological sort for cycle detection (insertion-ordered)
    let mut adjacency: IndexMap<&str, Vec<&str>> = IndexMap::new();
    let mut in_degree: IndexMap<&str, usize> = IndexMap::new();

    for &node_id in node_map.keys() {
        adjacency.insert(node_id, Vec::new());
        in_degree.insert(node_id, 0);
    }

    for edge in &blueprint.edges {
        if adjacency.contains_key(edge.source_node_id.as_str())
            && in_degree.contains_key(edge.target_node_id.as_str())
        {
            if let Some(list) = adjacency.get_mut(edge.source_node_id.as_str()) {
                list.push(edge.target_node_id.as_str());
            }
            if let Some(deg) = in_degree.get_mut(edge.target_node_id.as_str()) {
                *deg += 1;
            }
        }
    }

    let mut queue: VecDeque<&str> = in_degree
        .iter()
        .filter_map(|(&id, &deg)| (deg == 0).then_some(id))
        .collect();

    let mut topological_order: Vec<String> = Vec::new();
    while let Some(curr) = queue.pop_front() {
        topological_order.push(curr.to_string());
        if let Some(neighbors) = adjacency.get(curr) {
            for &nbr in neighbors {
                if let Some(deg) = in_degree.get_mut(nbr) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        queue.push_back(nbr);
                    }
                }
            }
        }
    }

    if topological_order.len() < in_degree.len() {
        issues.push(ValidationIssue {
            severity: "error".to_string(),
            code: "CYCLE_DETECTED".to_string(),
            message: "Pipeline contains a feedback loop or cycle. Streams must be strictly directed acyclic graphs.".to_string(),
            node_id: None,
            edge_id: None,
        });
    }

    // 3. Completeness warnings
    let has_source = blueprint.nodes.iter().any(|n| {
        blocks
            .get(&n.block_type)
            .is_some_and(|b| b.category == "source")
    });
    let has_sink = blueprint.nodes.iter().any(|n| {
        blocks
            .get(&n.block_type)
            .is_some_and(|b| b.category == "storage" || b.category == "monitor")
    });
    let has_validator = blueprint
        .nodes
        .iter()
        .any(|n| n.block_type == "validator_schema");

    if !has_source {
        issues.push(ValidationIssue {
            severity: "warning".to_string(),
            code: "MISSING_SOURCE".to_string(),
            message: "Pipeline lacks an input source node (e.g. F1 UDP Ingestion).".to_string(),
            node_id: None,
            edge_id: None,
        });
    }
    if !has_sink {
        issues.push(ValidationIssue {
            severity: "warning".to_string(),
            code: "MISSING_SINK".to_string(),
            message: "Pipeline lacks a persistence or monitor sink (e.g. TimescaleDB).".to_string(),
            node_id: None,
            edge_id: None,
        });
    }
    if !has_validator {
        issues.push(ValidationIssue {
            severity: "warning".to_string(),
            code: "MISSING_VALIDATOR".to_string(),
            message: "No schema validator present. Corrupt raw frames will not be sanitized."
                .to_string(),
            node_id: None,
            edge_id: None,
        });
    }

    let valid = !issues.iter().any(|i| i.severity == "error");
    GraphValidationResult {
        valid,
        issues,
        topological_order,
    }
}

pub fn execute_forge_pipeline(
    blueprint: &ForgeBlueprint,
    fixture_packets: Option<&[TelemetryPacketFixture]>,
) -> ExecutionTrace {
    let validation = validate_forge_blueprint(blueprint);
    if !validation.valid {
        let error_issues: Vec<&ValidationIssue> = validation
            .issues
            .iter()
            .filter(|i| i.severity == "error")
            .collect();
        let joined = error_issues
            .iter()
            .map(|e| e.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let first_msg = error_issues
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Graph validation failed".to_string());
        return ExecutionTrace {
            success: false,
            total_events_processed: 0,
            dropped_events: 0,
            corrupted_events_handled: 0,
            duplicate_events_detected: 0,
            invariants_passed: false,
            invariants: vec![InvariantResult {
                name: "GRAPH_TOPOLOGY_VALID".to_string(),
                passed: false,
                message: joined,
            }],
            p50_latency_ms: 0.0,
            p99_latency_ms: 0.0,
            step_logs: vec![ExecutionLogEntry {
                step: 1,
                node_id: "validator".to_string(),
                node_name: "Topology Validator".to_string(),
                event_type: "GRAPH_ERROR".to_string(),
                status: "ERROR".to_string(),
                message: first_msg,
                timestamp_ms: 0,
            }],
            debrief_summary: format!(
                "Pipeline execution halted: Graph validation encountered {} fatal structural errors.",
                error_issues.len()
            ),
            executed_at: "2026-12-25T00:00:00.000Z".to_string(),
        };
    }

    let generated;
    let packets = match fixture_packets {
        Some(slice) => {
            if slice.len() > MAX_FIXTURE_PACKETS {
                &slice[..MAX_FIXTURE_PACKETS]
            } else {
                slice
            }
        }
        None => {
            generated = generate_telemetry_fixtures(100);
            &generated
        }
    };

    let has_validator = blueprint
        .nodes
        .iter()
        .any(|n| n.block_type == "validator_schema");
    let has_deduplicator = blueprint
        .nodes
        .iter()
        .any(|n| n.block_type == "deduplicator_lru");
    let has_transformer = blueprint
        .nodes
        .iter()
        .any(|n| n.block_type == "transformer_canonical");
    let has_storage = blueprint
        .nodes
        .iter()
        .any(|n| n.block_type == "storage_timescaledb");

    let mut logs: Vec<ExecutionLogEntry> = Vec::new();
    let mut step_counter = 1usize;
    let mut corrupt_handled = 0usize;
    let mut corrupt_leaked = 0usize;
    let mut duplicates_detected = 0usize;
    let mut duplicates_leaked = 0usize;
    let mut total_processed = 0usize;
    let mut lru_cache: IndexSet<String> = IndexSet::new();

    for pkt in packets {
        let mut dropped = false;
        let is_corrupt = pkt.is_corrupt.unwrap_or(false)
            || !pkt.speed_kph.is_finite()
            || pkt.speed_kph > 380.0
            || pkt.speed_kph < 0.0;
        let is_dup_flag = pkt.is_duplicate.unwrap_or(false);

        if logs.len() < MAX_STEP_LOGS {
            logs.push(ExecutionLogEntry {
                step: step_counter,
                node_id: "source".to_string(),
                node_name: "Telemetry Ingestion".to_string(),
                event_type: "RAW_FRAME".to_string(),
                status: "OK".to_string(),
                message: format!("Ingested packet {} [{} kph]", pkt.id, pkt.speed_kph),
                timestamp_ms: pkt.session_time_ms,
            });
        }
        step_counter += 1;

        if has_validator {
            if is_corrupt {
                corrupt_handled += 1;
                dropped = true;
                if logs.len() < MAX_STEP_LOGS {
                    logs.push(ExecutionLogEntry {
                        step: step_counter,
                        node_id: "validator".to_string(),
                        node_name: "Schema & Boundary Guard".to_string(),
                        event_type: "CORRUPT_QUARANTINE".to_string(),
                        status: "WARN".to_string(),
                        message: format!(
                            "Quarantined corrupted packet {}: speed {} kph out of bounds",
                            pkt.id, pkt.speed_kph
                        ),
                        timestamp_ms: pkt.session_time_ms,
                    });
                }
                step_counter += 1;
            }
        } else if is_corrupt {
            corrupt_leaked += 1;
            if logs.len() < MAX_STEP_LOGS {
                logs.push(ExecutionLogEntry {
                    step: step_counter,
                    node_id: "validator_missing".to_string(),
                    node_name: "Unchecked Boundary".to_string(),
                    event_type: "CORRUPT_LEAK".to_string(),
                    status: "ERROR".to_string(),
                    message: format!(
                        "Corrupted packet {} leaked into pipeline without validation!",
                        pkt.id
                    ),
                    timestamp_ms: pkt.session_time_ms,
                });
            }
            step_counter += 1;
        }

        if !dropped {
            if has_deduplicator {
                let clean_id = pkt.id.replacen("-DUP", "", 1);
                if is_dup_flag || lru_cache.contains(&clean_id) {
                    duplicates_detected += 1;
                    dropped = true;
                    if logs.len() < MAX_STEP_LOGS {
                        logs.push(ExecutionLogEntry {
                            step: step_counter,
                            node_id: "dedup".to_string(),
                            node_name: "LRU Deduplicator".to_string(),
                            event_type: "DUPLICATE_DROP".to_string(),
                            status: "OK".to_string(),
                            message: format!("Dropped retransmitted duplicate packet {}", pkt.id),
                            timestamp_ms: pkt.session_time_ms,
                        });
                    }
                    step_counter += 1;
                } else {
                    lru_cache.insert(clean_id);
                    if lru_cache.len() > LRU_CACHE_CAPACITY {
                        lru_cache.shift_remove_index(0);
                    }
                }
            } else if is_dup_flag {
                duplicates_leaked += 1;
                if logs.len() < MAX_STEP_LOGS {
                    logs.push(ExecutionLogEntry {
                        step: step_counter,
                        node_id: "dedup_missing".to_string(),
                        node_name: "Passthrough".to_string(),
                        event_type: "DUPLICATE_LEAK".to_string(),
                        status: "WARN".to_string(),
                        message: format!(
                            "Duplicate packet {} admitted without deduplication!",
                            pkt.id
                        ),
                        timestamp_ms: pkt.session_time_ms,
                    });
                }
                step_counter += 1;
            }
        }

        if !dropped {
            if has_transformer
                && !has_validator
                && (pkt.is_corrupt.unwrap_or(false) || pkt.speed_kph > 380.0)
            {
                if logs.len() < MAX_STEP_LOGS {
                    logs.push(ExecutionLogEntry {
                        step: step_counter,
                        node_id: "transformer".to_string(),
                        node_name: "Canonical Normalizer".to_string(),
                        event_type: "TRANSFORMER_EXCEPTION".to_string(),
                        status: "ERROR".to_string(),
                        message: format!(
                            "Transformer schema exception on packet {}: Value {} violated Field(le=380.0)",
                            pkt.id, pkt.speed_kph
                        ),
                        timestamp_ms: pkt.session_time_ms,
                    });
                }
                step_counter += 1;
            } else {
                total_processed += 1;
            }
        }
    }

    let p50 = 0.04;
    let p99 = 0.12;

    let invariants = vec![
        InvariantResult {
            name: "ZERO_CORRUPT_LEAKS".to_string(),
            passed: corrupt_leaked == 0,
            message: if corrupt_leaked == 0 {
                format!("All {corrupt_handled} corrupted packets safely quarantined.")
            } else {
                format!("CRITICAL: {corrupt_leaked} corrupted frames breached boundary!")
            },
        },
        InvariantResult {
            name: "DEDUPLICATION_INTEGRITY".to_string(),
            passed: duplicates_leaked == 0,
            message: if duplicates_leaked == 0 {
                format!("All {duplicates_detected} duplicate packets intercepted.")
            } else {
                format!("WARNING: {duplicates_leaked} duplicate packets stored.")
            },
        },
        InvariantResult {
            name: "LATENCY_BUDGET".to_string(),
            passed: p99 < 2.0,
            message: format!(
                "P50 latency: {} ms, P99: {} ms (Budget: < 2.0 ms)",
                format_fixed(p50, 2),
                format_fixed(p99, 2)
            ),
        },
        InvariantResult {
            name: "PERSISTENCE_INTEGRITY".to_string(),
            passed: has_storage && total_processed > 0,
            message: if has_storage {
                format!("Successfully committed {total_processed} events to TimescaleDB.")
            } else {
                "Missing storage sink; events processed in memory only.".to_string()
            },
        },
    ];

    let all_passed = invariants.iter().all(|i| i.passed);
    ExecutionTrace {
        success: all_passed,
        total_events_processed: total_processed,
        dropped_events: corrupt_handled + duplicates_detected,
        corrupted_events_handled: corrupt_handled,
        duplicate_events_detected: duplicates_detected,
        invariants_passed: all_passed,
        invariants,
        p50_latency_ms: p50,
        p99_latency_ms: p99,
        step_logs: logs,
        debrief_summary: if all_passed {
            format!(
                "Pipeline passed all engineering invariants. Successfully processed {total_processed} events at P50 {} ms with zero schema corruptions or duplicate leaks.",
                format_fixed(p50, 2)
            )
        } else {
            format!(
                "Pipeline failed 1 or more engineering invariants. Corrupt leaks: {corrupt_leaked}, Duplicate leaks: {duplicates_leaked}. Review debrief to repair architecture."
            )
        },
        executed_at: "2026-12-25T00:00:00.000Z".to_string(),
    }
}

pub fn serialize_blueprint(blueprint: &ForgeBlueprint) -> Result<String, String> {
    if blueprint.nodes.len() > MAX_BLUEPRINT_NODES {
        return Err(format!(
            "Blueprint exceeds maximum of {MAX_BLUEPRINT_NODES} nodes."
        ));
    }
    if blueprint.edges.len() > MAX_BLUEPRINT_EDGES {
        return Err(format!(
            "Blueprint exceeds maximum of {MAX_BLUEPRINT_EDGES} edges."
        ));
    }
    serde_json::to_string_pretty(blueprint).map_err(|e| e.to_string())
}

pub fn parse_blueprint(json_str: &str) -> Result<ForgeBlueprint, String> {
    if json_str.len() > MAX_BLUEPRINT_JSON_BYTES {
        return Err(format!(
            "Blueprint JSON exceeds {MAX_BLUEPRINT_JSON_BYTES} byte limit."
        ));
    }
    let val: Value = serde_json::from_str(json_str).map_err(|e| e.to_string())?;
    let Some(obj) = val.as_object() else {
        return Err("Blueprint JSON must be an object.".to_string());
    };
    if !obj.get("nodes").is_some_and(Value::is_array)
        || !obj.get("edges").is_some_and(Value::is_array)
    {
        return Err("Blueprint JSON must contain nodes and edges arrays.".to_string());
    }
    let blueprint: ForgeBlueprint = serde_json::from_value(val).map_err(|e| e.to_string())?;
    if blueprint.nodes.len() > MAX_BLUEPRINT_NODES {
        return Err(format!(
            "Blueprint exceeds maximum of {MAX_BLUEPRINT_NODES} nodes."
        ));
    }
    if blueprint.edges.len() > MAX_BLUEPRINT_EDGES {
        return Err(format!(
            "Blueprint exceeds maximum of {MAX_BLUEPRINT_EDGES} edges."
        ));
    }
    Ok(blueprint)
}
