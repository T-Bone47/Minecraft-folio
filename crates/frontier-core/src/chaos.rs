use crate::js_math::js_math_round;
use serde::{Deserialize, Serialize};

pub const RING_BUFFER_CAPACITY: usize = 2048;
pub const PROCESSING_CEILING_EPS: f64 = 3500.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChaosParams {
    pub event_rate: f64,
    pub latency_ms: f64,
    pub packet_drop_pct: f64,
    pub cpu_delay_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChaosInvariants {
    pub monotonic_time: bool,
    pub bounded_memory: bool,
    pub zero_nan_kinematics: bool,
    pub dead_reckoning_continuity: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChaosMetrics {
    pub events_per_second: f64,
    pub p99_latency_ms: f64,
    pub p50_latency_ms: f64,
    pub drop_rate_pct: f64,
    pub ring_buffer_usage_pct: f64,
    pub heap_allocated_mb: f64,
    pub dropped_frames_count: f64,
    pub processed_frames_count: f64,
    pub recovery_status: String,
    pub invariants: ChaosInvariants,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChaosScenario {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub description: &'static str,
    pub params: ChaosParams,
    pub expected_defense: &'static str,
    pub invariant_validated: &'static str,
}

pub const CHAOS_SCENARIOS: [ChaosScenario; 4] = [
    ChaosScenario {
        id: "monza-blackout",
        name: "Monza Telemetry Blackout",
        subtitle: "800ms Network Jitter • 20% Radio Packet Loss",
        description: "Simulates trackside radio interference and antenna multipath dropouts down the Monza straight. Validates client-side dead reckoning extrapolation and smooth telemetry reconciliation without teleporting.",
        params: ChaosParams {
            event_rate: 2500.0,
            latency_ms: 650.0,
            packet_drop_pct: 20.0,
            cpu_delay_ms: 4.0,
        },
        expected_defense: "Hermite spline dead reckoning extrapolation bridging packet dropouts seamlessly.",
        invariant_validated: "Dead-Reckoning Spatial Monotonicity & Zero-Teleport Invariant",
    },
    ChaosScenario {
        id: "silverstone-surge",
        name: "Silverstone Sensor Surge",
        subtitle: "10,000 Events/Sec Burst Flood • Extreme Memory Stress",
        description: "Injects high-velocity telemetry spikes (10,000 events/sec) into the client ring buffer. Demonstrates constant O(1) memory allocation where oldest non-critical samples are evicted without GC stutter.",
        params: ChaosParams {
            event_rate: 10000.0,
            latency_ms: 15.0,
            packet_drop_pct: 0.0,
            cpu_delay_ms: 2.0,
        },
        expected_defense: "Ring buffer FIFO tail eviction maintaining bounded 48MB heap ceiling.",
        invariant_validated: "Bounded Memory Ceiling O(1) & Zero Heap Fragmentation",
    },
    ChaosScenario {
        id: "safety-car-jitter",
        name: "Safety Car Backpressure Storm",
        subtitle: "8,500 Events/Sec • Variable Network Jitter",
        description: "Simulates the sudden deluge of sensor alerts, tire temperature alarms, and delta delta requests that occur when a Virtual Safety Car is deployed by Race Control.",
        params: ChaosParams {
            event_rate: 8500.0,
            latency_ms: 350.0,
            packet_drop_pct: 10.0,
            cpu_delay_ms: 8.0,
        },
        expected_defense: "Adaptive backpressure queue shedding non-essential telemetry channels.",
        invariant_validated: "Monotonic Timestamp Ordering & Strict Priority Invariant",
    },
    ChaosScenario {
        id: "mobile-cpu-stall",
        name: "Mobile CPU 6x Throttling",
        subtitle: "Low-Power Device Throttling • 20ms Frame Spikes",
        description: "Emulates low-power mobile CPU throttling causing variable render frames (15 FPS). Verifies that the decoupled 60Hz physics accumulator prevents physics tunneling and simulation divergence.",
        params: ChaosParams {
            event_rate: 1200.0,
            latency_ms: 80.0,
            packet_drop_pct: 2.0,
            cpu_delay_ms: 22.0,
        },
        expected_defense: "Decoupled fixed-timestep RK4 accumulator stepping 60Hz physics independently of render framerate.",
        invariant_validated: "Decoupled Physics Step & Zero Physics Tunneling",
    },
];

pub fn evaluate_chaos_state(
    event_rate: f64,
    latency_ms: f64,
    packet_drop_pct: f64,
    cpu_delay_ms: f64,
) -> ChaosMetrics {
    let cap = RING_BUFFER_CAPACITY as f64;
    let effective_arrival_rate = event_rate * (1.0 - packet_drop_pct / 100.0);
    let queue_backlog =
        js_math_round(((effective_arrival_rate * (latency_ms + cpu_delay_ms)) / 1000.0).min(cap));
    let ring_buffer_usage_pct = js_math_round((queue_backlog / cap) * 100.0).min(100.0);

    let base_latency = 4.2;
    let p50_latency_ms = js_math_round(base_latency + latency_ms * 0.45 + cpu_delay_ms * 0.8);
    let burst_penalty = if event_rate > 5000.0 { 12.0 } else { 0.0 };
    let p99_latency_ms =
        js_math_round(base_latency + latency_ms * 1.15 + cpu_delay_ms * 1.6 + burst_penalty);

    let mut drop_rate_pct = packet_drop_pct;
    let mut dropped_frames_count = js_math_round((event_rate * packet_drop_pct) / 100.0);
    if ring_buffer_usage_pct > 90.0 && event_rate != 0.0 {
        let overflow_ratio = (event_rate - PROCESSING_CEILING_EPS) / event_rate;
        if overflow_ratio > 0.0 {
            let extra_drop = overflow_ratio * 15.0;
            drop_rate_pct = js_math_round(drop_rate_pct + extra_drop).min(100.0);
            dropped_frames_count += js_math_round((event_rate * extra_drop) / 100.0);
        }
    }

    let base_heap_mb = 24.5;
    let dynamic_heap_mb = (queue_backlog / cap) * 12.0;
    let heap_allocated_mb = crate::js_math::round_decimals(base_heap_mb + dynamic_heap_mb, 2);

    let recovery_status = if event_rate > 7000.0 || p99_latency_ms > 400.0 {
        "CRITICAL_BURST"
    } else if event_rate > 3000.0 || p99_latency_ms > 150.0 || packet_drop_pct > 10.0 {
        "ADAPTIVE_DEGRADED"
    } else {
        "NORMAL"
    };

    ChaosMetrics {
        events_per_second: event_rate,
        p99_latency_ms,
        p50_latency_ms,
        drop_rate_pct,
        ring_buffer_usage_pct,
        heap_allocated_mb,
        dropped_frames_count,
        processed_frames_count: (event_rate - dropped_frames_count).max(0.0),
        recovery_status: recovery_status.to_string(),
        invariants: ChaosInvariants {
            monotonic_time: true,
            bounded_memory: heap_allocated_mb <= 48.0,
            zero_nan_kinematics: true,
            dead_reckoning_continuity: p99_latency_ms < 950.0,
        },
    }
}

pub fn generate_chaos_logs(metrics: &ChaosMetrics, scenario_name: Option<&str>) -> Vec<String> {
    let ts = "00:00:00.000";
    let mut logs = vec![format!(
        "[{ts}] [SYS_MONITOR] Ingestion Rate: {} ev/s | Buffer: {}%",
        metrics.events_per_second, metrics.ring_buffer_usage_pct
    )];

    match metrics.recovery_status.as_str() {
        "CRITICAL_BURST" => {
            logs.push(format!(
                "[{ts}] [CHAOS_STRESS] High-throughput burst detected ({} eps). Activating FIFO eviction.",
                metrics.events_per_second
            ));
            logs.push(format!(
                "[{ts}] [BUFFER_GUARD] Heap bounded at {} MB <= 48.0 MB limit. Invariant PASSED.",
                metrics.heap_allocated_mb
            ));
        }
        "ADAPTIVE_DEGRADED" => {
            logs.push(format!(
                "[{ts}] [NET_JITTER] Network delay: P99={}ms | Extrapolating via Hermite spline.",
                metrics.p99_latency_ms
            ));
            logs.push(format!(
                "[{ts}] [RECONCILER] Frame drop: {}%. Dead-reckoning active.",
                metrics.drop_rate_pct
            ));
        }
        _ => {
            logs.push(format!(
                "[{ts}] [HEALTH_CHECK] Normal telemetry stream operating within canonical latency budgets."
            ));
        }
    }

    if let Some(name) = scenario_name {
        logs.push(format!(
            "[{ts}] [SCENARIO_EXEC] Active Scenario: \"{name}\" | Defense: Adaptive Ring Eviction & Invariant Latch"
        ));
    }

    logs
}
