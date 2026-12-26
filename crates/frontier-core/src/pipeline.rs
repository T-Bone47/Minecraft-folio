use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

pub const PIPELINE_STAGES: [&str; 10] = [
    "Data source",
    "Ingestion adapter",
    "Parsing",
    "Normalisation",
    "Validation",
    "Processing",
    "Storage",
    "API",
    "WebSocket delivery",
    "Visualisation",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FaultId {
    Malformed,
    Duplicates,
    OutOfOrder,
    Delayed,
    Backlog,
    Schema,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RepairId {
    None,
    Quarantine,
    Deduplicate,
    Reorder,
    Wait,
    Scale,
    Adapter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentMeta {
    pub title: &'static str,
    pub stage: usize,
    pub hint: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireEvent {
    pub arrival: i64,
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanonicalEvent {
    pub id: String,
    pub timestamp: f64,
    pub speed: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineResult {
    pub processed: usize,
    pub rejected: usize,
    pub validation_failures: usize,
    pub backlog: usize,
    pub latency: f64,
    pub throughput: f64,
    pub recovered: bool,
    pub output: Vec<CanonicalEvent>,
    pub trace: Vec<String>,
    pub stage_counts: Vec<usize>,
    pub duration: i64,
    pub undelivered: usize,
}

pub fn incident_meta(id: FaultId) -> IncidentMeta {
    match id {
        FaultId::Malformed => IncidentMeta {
            title: "Incident A / parser halt",
            stage: 2,
            hint: "Processing stops at event 12. Compare the raw payload with its neighbours.",
        },
        FaultId::Duplicates => IncidentMeta {
            title: "Incident B / inflated counts",
            stage: 4,
            hint: "Storage contains more records than the source sequence. Inspect event identities.",
        },
        FaultId::OutOfOrder => IncidentMeta {
            title: "Incident C / time moves backwards",
            stage: 3,
            hint: "All payloads are valid, but the consumer sees decreasing timestamps.",
        },
        FaultId::Delayed => IncidentMeta {
            title: "Incident D / late arrivals",
            stage: 1,
            hint: "The source emits 60 events; the delivery deadline expires before all reach ingestion.",
        },
        FaultId::Backlog => IncidentMeta {
            title: "Incident E / queue pressure",
            stage: 5,
            hint: "Input cadence exceeds processing capacity. Increasing validation strictness will not drain a queue.",
        },
        FaultId::Schema => IncidentMeta {
            title: "Incident F / provider change",
            stage: 1,
            hint: "Version 2 sends velocity rather than speed. Inspect provider data before changing consumers.",
        },
        FaultId::Missing => IncidentMeta {
            title: "Incident G / incomplete sample",
            stage: 4,
            hint: "One payload is valid JSON but lacks a required numeric channel.",
        },
    }
}

pub fn repair_description(id: RepairId) -> &'static str {
    match id {
        RepairId::None => "Observe without changes",
        RepairId::Quarantine => "Quarantine invalid records and continue",
        RepairId::Deduplicate => "Deduplicate by stable event ID",
        RepairId::Reorder => "Buffer and order by event timestamp",
        RepairId::Wait => "Extend the bounded arrival deadline",
        RepairId::Scale => "Increase processing capacity",
        RepairId::Adapter => "Map provider v2 into canonical v1",
    }
}

pub fn make_incident(id: FaultId) -> Vec<WireEvent> {
    let mut events: Vec<WireEvent> = (0..60)
        .map(|i| WireEvent {
            arrival: i * 10,
            payload: serde_json::to_string(&json!({
                "version": 1,
                "id": format!("evt-{i}"),
                "timestamp": i * 10,
                "speed": 20 + i % 12,
            }))
            .expect("static JSON serializes"),
        })
        .collect();

    match id {
        FaultId::Malformed => events.insert(
            12,
            WireEvent {
                arrival: 120,
                payload: "{\"id\": broken-json".to_string(),
            },
        ),
        FaultId::Missing => events.insert(
            12,
            WireEvent {
                arrival: 120,
                payload: serde_json::to_string(&json!({
                    "version": 1,
                    "id": "incomplete",
                    "timestamp": 120,
                }))
                .expect("static JSON serializes"),
            },
        ),
        FaultId::Duplicates => {
            let mut dup = events[11].clone();
            dup.arrival = 120;
            events.insert(12, dup);
        }
        FaultId::OutOfOrder => {
            let tmp = events[12].payload.clone();
            events[12].payload = events[30].payload.clone();
            events[30].payload = tmp;
        }
        FaultId::Delayed => {
            for e in events.iter_mut().skip(40) {
                e.arrival += 4000;
            }
        }
        FaultId::Schema => {
            for e in &mut events {
                if let Ok(v) = serde_json::from_str::<Value>(&e.payload) {
                    e.payload = serde_json::to_string(&json!({
                        "version": 2,
                        "id": v["id"],
                        "timestamp": v["timestamp"],
                        "velocity": v["speed"],
                    }))
                    .expect("static JSON serializes");
                }
            }
        }
        FaultId::Backlog => {}
    }

    events
}

pub fn run_pipeline(fault: FaultId, repair: RepairId) -> PipelineResult {
    let wire = make_incident(fault);
    let deadline: i64 = if repair == RepairId::Wait { 7000 } else { 2000 };
    let service: i64 = if fault == FaultId::Backlog && repair != RepairId::Scale {
        100
    } else {
        20
    };

    let mut trace: Vec<String> = Vec::new();
    let mut output: Vec<CanonicalEvent> = Vec::new();
    let mut queue: Vec<(CanonicalEvent, i64)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut rejected = 0usize;
    let mut validation_failures = 0usize;
    let mut halted = false;

    for item in &wire {
        if item.arrival > deadline {
            continue;
        }
        let Ok(mut raw) = serde_json::from_str::<Value>(&item.payload) else {
            validation_failures += 1;
            trace.push(format!(
                "Parsing: malformed payload at arrival {} ms",
                item.arrival
            ));
            if repair == RepairId::Quarantine {
                rejected += 1;
                continue;
            }
            halted = true;
            break;
        };

        if repair == RepairId::Adapter
            && raw.get("version").and_then(Value::as_f64) == Some(2.0)
            && let Some(obj) = raw.as_object_mut()
        {
            let velocity = obj.get("velocity").cloned().unwrap_or(Value::Null);
            obj.insert("version".to_string(), json!(1));
            obj.insert("speed".to_string(), velocity);
        }

        let valid_version = raw.get("version").and_then(Value::as_f64) == Some(1.0);
        let id_opt = raw.get("id").and_then(Value::as_str);
        let ts_opt = raw
            .get("timestamp")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());
        let sp_opt = raw
            .get("speed")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());

        let (Some(id), Some(timestamp), Some(speed)) = (id_opt, ts_opt, sp_opt) else {
            validation_failures += 1;
            let raw_id = raw
                .get("id")
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_else(|| "undefined".to_string());
            trace.push(format!("Validation: schema mismatch for {raw_id}"));
            if repair == RepairId::Quarantine {
                rejected += 1;
                continue;
            }
            halted = true;
            break;
        };
        if !valid_version {
            validation_failures += 1;
            trace.push(format!("Validation: schema mismatch for {id}"));
            if repair == RepairId::Quarantine {
                rejected += 1;
                continue;
            }
            halted = true;
            break;
        }

        if repair == RepairId::Deduplicate && seen.contains(id) {
            rejected += 1;
            trace.push(format!("Validation: duplicate {id} rejected"));
            continue;
        }
        seen.insert(id.to_string());
        queue.push((
            CanonicalEvent {
                id: id.to_string(),
                timestamp,
                speed,
            },
            item.arrival,
        ));
    }

    if repair == RepairId::Reorder {
        queue.sort_by(|a, b| a.0.timestamp.total_cmp(&b.0.timestamp));
    }
    let mut clock: i64 = if repair == RepairId::Reorder {
        queue.iter().map(|(_, a)| *a).fold(0, i64::max)
    } else {
        0
    };
    let mut total_latency = 0i64;
    for (event, arrival) in &queue {
        clock = clock.max(*arrival) + service;
        if clock > deadline {
            break;
        }
        output.push(event.clone());
        total_latency += clock - arrival;
    }

    let backlog = queue.len() - output.len();
    let unique: HashSet<&str> = output.iter().map(|e| e.id.as_str()).collect();
    let ordered = output
        .windows(2)
        .all(|pair| pair[1].timestamp >= pair[0].timestamp);
    let undelivered = wire.iter().filter(|e| e.arrival > deadline).count();
    let recovered = !halted
        && unique.len() == 60
        && output.len() == 60
        && ordered
        && backlog == 0
        && undelivered == 0;

    trace.push(format!(
        "Storage: {} records / {} unique IDs",
        output.len(),
        unique.len()
    ));
    trace.push(format!(
        "Consumer timestamps: {}",
        if ordered { "monotonic" } else { "out of order" }
    ));
    trace.push(format!("Queue: {backlog}; late arrivals: {undelivered}"));
    trace.push(format!(
        "Invariant: exactly 60 unique, ordered source events {}",
        if recovered { "PASS" } else { "FAIL" }
    ));

    let latency = if output.is_empty() {
        0.0
    } else {
        (total_latency as f64) / (output.len() as f64)
    };
    let throughput = (output.len() as f64) / ((deadline as f64) / 1000.0);
    let delivered = wire.len() - undelivered;
    let qlen = queue.len();
    let outlen = output.len();

    PipelineResult {
        processed: outlen,
        rejected,
        validation_failures,
        backlog,
        latency,
        throughput,
        recovered,
        output,
        trace,
        stage_counts: vec![
            wire.len(),
            delivered,
            qlen,
            qlen,
            qlen,
            outlen,
            outlen,
            outlen,
            outlen,
            outlen,
        ],
        duration: deadline,
        undelivered,
    }
}
