use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LogicGateType {
    And,
    Or,
    Not,
    Nand,
    Nor,
    Xor,
    Comparator,
    Latch,
    FullAdder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SiliconGateKind {
    And,
    Or,
    Not,
    Nand,
    Nor,
    Xor,
    Comparator,
    Latch,
    FullAdder,
    Wire,
    Input,
    Output,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RedstoneNodeType {
    Dust,
    Torch,
    Repeater,
    Comparator,
    Lever,
    Lamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CircuitDomain {
    Motorsport,
    Telemetry,
    CompArch,
    SafetyCritical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitPin {
    pub id: String,
    pub name: String,
    pub label: String,
    pub description: String,
    pub default_value: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TruthTableRow {
    pub inputs: BTreeMap<String, bool>,
    pub outputs: BTreeMap<String, bool>,
    pub condition_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedstoneBlockNode {
    pub id: String,
    pub name: String,
    pub node_type: RedstoneNodeType,
    pub label: String,
    pub redstone_equivalent: String,
    pub silicon_gate: SiliconGateKind,
    pub signal_strength: u8,
    pub is_powered: bool,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitEvaluation {
    pub outputs: BTreeMap<String, bool>,
    pub internal_signals: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiliconCircuit {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub domain: CircuitDomain,
    pub description: String,
    pub inputs: Vec<CircuitPin>,
    pub outputs: Vec<CircuitPin>,
    pub truth_table: Vec<TruthTableRow>,
    pub redstone_components: Vec<RedstoneBlockNode>,
    pub boolean_formula: String,
    pub ecu_firmware_cpp: String,
    pub physical_equation: String,
    pub latency_budget_microseconds: u32,
}

fn s(v: &str) -> String {
    v.to_string()
}

fn pin(id: &str, name: &str, label: &str, description: &str, default_value: bool) -> CircuitPin {
    CircuitPin {
        id: s(id),
        name: s(name),
        label: s(label),
        description: s(description),
        default_value,
    }
}

fn bool_map(entries: &[(&str, bool)]) -> BTreeMap<String, bool> {
    entries.iter().map(|(k, v)| (s(k), *v)).collect()
}

fn row(inputs: &[(&str, bool)], outputs: &[(&str, bool)], condition_label: &str) -> TruthTableRow {
    TruthTableRow {
        inputs: bool_map(inputs),
        outputs: bool_map(outputs),
        condition_label: Some(s(condition_label)),
    }
}

#[allow(clippy::too_many_arguments)]
fn node(
    id: &str,
    name: &str,
    node_type: RedstoneNodeType,
    label: &str,
    redstone_equivalent: &str,
    silicon_gate: SiliconGateKind,
    signal_strength: u8,
    is_powered: bool,
    role: &str,
) -> RedstoneBlockNode {
    RedstoneBlockNode {
        id: s(id),
        name: s(name),
        node_type,
        label: s(label),
        redstone_equivalent: s(redstone_equivalent),
        silicon_gate,
        signal_strength,
        is_powered,
        role: s(role),
    }
}

pub static CANONICAL_CIRCUITS: LazyLock<Vec<SiliconCircuit>> = LazyLock::new(|| {
    vec![
        SiliconCircuit {
            id: s("abs-interlock"),
            name: s("ABS Dynamic Slip Modulation Interlock"),
            subtitle: s("Automotive Active Safety • Rapid Solenoid Pulse Modulation"),
            domain: CircuitDomain::SafetyCritical,
            description: s(
                "Prevents physical wheel lockup during violent threshold braking. The logic monitors wheel slip ratio relative to vehicle ground speed and triggers rapid hydraulic dump valves (20Hz) only when slip and vehicle velocity exceed critical kinematic thresholds.",
            ),
            inputs: vec![
                pin(
                    "wheelSlip",
                    "Wheel Slip Threshold Exceeded",
                    "SLIP (> 0.15)",
                    "True when wheel angular velocity lags ground speed by > 15% (traction limit).",
                    true,
                ),
                pin(
                    "brakeDepressed",
                    "Brake Hydraulic Pressure Active",
                    "BRAKE (> 5 bar)",
                    "True when driver is applying mechanical force to the brake pedal.",
                    true,
                ),
                pin(
                    "vehicleSpeed",
                    "Vehicle Ground Velocity Permissive",
                    "SPEED (> 5 km/h)",
                    "Inhibits ABS activation below 5 km/h to allow complete parking stop.",
                    true,
                ),
            ],
            outputs: vec![
                pin(
                    "absPumpActive",
                    "ABS Solenoid Pump Modulation",
                    "PUMP PWM",
                    "Enables 20Hz pulse-width-modulated hydraulic pressure relief.",
                    true,
                ),
                pin(
                    "cockpitAlertLamp",
                    "Cockpit ABS Active Indicator",
                    "ABS LAMP",
                    "Illuminates amber dashboard status LED to notify driver.",
                    true,
                ),
            ],
            truth_table: vec![
                row(
                    &[
                        ("wheelSlip", false),
                        ("brakeDepressed", false),
                        ("vehicleSpeed", false),
                    ],
                    &[("absPumpActive", false), ("cockpitAlertLamp", false)],
                    "Coasting (Idle)",
                ),
                row(
                    &[
                        ("wheelSlip", false),
                        ("brakeDepressed", true),
                        ("vehicleSpeed", true),
                    ],
                    &[("absPumpActive", false), ("cockpitAlertLamp", false)],
                    "Linear Threshold Braking (Grip Intact)",
                ),
                row(
                    &[
                        ("wheelSlip", true),
                        ("brakeDepressed", false),
                        ("vehicleSpeed", true),
                    ],
                    &[("absPumpActive", false), ("cockpitAlertLamp", false)],
                    "Wheel Spin on Throttle (ABS Inhibited)",
                ),
                row(
                    &[
                        ("wheelSlip", true),
                        ("brakeDepressed", true),
                        ("vehicleSpeed", false),
                    ],
                    &[("absPumpActive", false), ("cockpitAlertLamp", false)],
                    "Low Speed Parking Stop (ABS Inhibited)",
                ),
                row(
                    &[
                        ("wheelSlip", true),
                        ("brakeDepressed", true),
                        ("vehicleSpeed", true),
                    ],
                    &[("absPumpActive", true), ("cockpitAlertLamp", true)],
                    "WHEEL LOCKUP IMMINENT — ABS MODULATING",
                ),
            ],
            redstone_components: vec![
                node(
                    "lever-slip",
                    "Wheel Slip Lever",
                    RedstoneNodeType::Lever,
                    "SLIP DETECTOR",
                    "Observer + Daylight Sensor (Threshold)",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Sensor Input",
                ),
                node(
                    "lever-brake",
                    "Brake Lever",
                    RedstoneNodeType::Lever,
                    "PEDAL SWITCH",
                    "Tripwire Hook / Pressure Plate",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Driver Control",
                ),
                node(
                    "lever-speed",
                    "Speed Permissive",
                    RedstoneNodeType::Lever,
                    "SPEED INTERLOCK",
                    "Redstone Comparator in Compare Mode",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Safety Invariant",
                ),
                node(
                    "gate-and-1",
                    "3-Input Redstone AND",
                    RedstoneNodeType::Torch,
                    "LOGIC AND GATE",
                    "Dual Redstone Torches on Inverted Wire",
                    SiliconGateKind::And,
                    15,
                    true,
                    "Permissive Solver",
                ),
                node(
                    "clock-mod",
                    "20Hz Redstone Clock",
                    RedstoneNodeType::Repeater,
                    "PWM OSCILLATOR",
                    "2-Tick Repeater Pulse Clock (20Hz)",
                    SiliconGateKind::Latch,
                    15,
                    true,
                    "Hydraulic Pulsing",
                ),
                node(
                    "lamp-abs",
                    "Solenoid Lamp",
                    RedstoneNodeType::Lamp,
                    "SOLENOID RELIEF",
                    "Redstone Lamp (PWM Driven)",
                    SiliconGateKind::Output,
                    15,
                    true,
                    "Actuator Output",
                ),
            ],
            boolean_formula: s(
                "Y_{\\text{ABS}} = (\\text{Slip} \\land \\text{Brake} \\land \\text{Speed}) \\cdot \\text{Clk}_{20\\text{Hz}}",
            ),
            ecu_firmware_cpp: s(
                "// AutoSAR / ECU Microcontroller C++ ABS Fast-Loop (1 kHz)\ninline void evaluate_abs_actuation(const WheelSpeed& ws, const BrakeSensor& bs, ActuatorState& act) {\n    const bool slip_exceeded  = (ws.slip_ratio > 0.15f);\n    const bool brake_applied  = (bs.line_pressure_bar > 5.0f);\n    const bool speed_adequate = (ws.vehicle_velocity_kmh > 5.0f);\n\n    // Silicon Bitwise Evaluation: (A & B & C)\n    const uint8_t abs_permissive = (slip_exceeded & brake_applied & speed_adequate);\n\n    if (abs_permissive) {\n        act.solenoid_duty_cycle = 0.50f; // 20Hz 50% modulation\n        act.dashboard_lamp      = true;\n    } else {\n        act.solenoid_duty_cycle = 0.00f; // Closed (Direct hydraulic line)\n        act.dashboard_lamp      = false;\n    }\n}",
            ),
            physical_equation: s(
                "\\sigma = \\frac{R\\,\\omega - v_x}{\\max(v_x, \\epsilon)}, \\quad F_x(\\sigma) = \\mu(\\sigma) \\cdot F_z",
            ),
            latency_budget_microseconds: 50,
        },
        SiliconCircuit {
            id: s("f1-drs-gate"),
            name: s("Formula 1 DRS Hydraulic Permissive Gate"),
            subtitle: s("FIA Technical Regulations Art 3.10 • Aerodynamic Flap Actuation"),
            domain: CircuitDomain::Motorsport,
            description: s(
                "Regulates the Drag Reduction System (DRS) rear wing hydraulic actuator. The flap reduces aerodynamic drag by ~20% on straights, but can ONLY be opened if the optical gap sensor measures < 1.0s to the preceding car, the car is inside an authorized detection zone, and race control has not flagged wet track conditions.",
            ),
            inputs: vec![
                pin(
                    "gapSensor",
                    "Detection Point Time Gap < 1.000s",
                    "GAP (< 1.0s)",
                    "True when timing transponder measures gap to car ahead < 1.000s at detection point.",
                    true,
                ),
                pin(
                    "drsZoneActive",
                    "In Designated DRS Zone",
                    "DRS ZONE",
                    "Optical trackside beacon confirms car is past activation line and before braking zone.",
                    true,
                ),
                pin(
                    "driverButton",
                    "Steering Wheel DRS Paddle",
                    "DRS PADDLE",
                    "Driver thumb button on steering wheel requesting wing flap actuation.",
                    true,
                ),
                pin(
                    "wetTrackFlag",
                    "Wet Track / Safety Car Invalidation",
                    "WET / SC FLAG",
                    "True when track is wet or Safety Car / Virtual Safety Car is deployed by Race Control.",
                    false,
                ),
            ],
            outputs: vec![
                pin(
                    "drsActuatorActive",
                    "Rear Wing Hydraulic Flap Open",
                    "FLAP OPEN",
                    "Energizes hydraulic actuator to rotate upper wing element 85mm open.",
                    true,
                ),
                pin(
                    "audioChime",
                    "Cockpit Audible Beep",
                    "BEEP TONE",
                    "Beep sent to driver earpiece signalling DRS is active.",
                    true,
                ),
            ],
            truth_table: vec![
                row(
                    &[
                        ("gapSensor", false),
                        ("drsZoneActive", true),
                        ("driverButton", true),
                        ("wetTrackFlag", false),
                    ],
                    &[("drsActuatorActive", false), ("audioChime", false)],
                    "Gap > 1.0s (DRS Disallowed)",
                ),
                row(
                    &[
                        ("gapSensor", true),
                        ("drsZoneActive", false),
                        ("driverButton", true),
                        ("wetTrackFlag", false),
                    ],
                    &[("drsActuatorActive", false), ("audioChime", false)],
                    "Outside DRS Straight (In Corner)",
                ),
                row(
                    &[
                        ("gapSensor", true),
                        ("drsZoneActive", true),
                        ("driverButton", false),
                        ("wetTrackFlag", false),
                    ],
                    &[("drsActuatorActive", false), ("audioChime", true)],
                    "Permissive Beep (Driver Has Not Pressed Button)",
                ),
                row(
                    &[
                        ("gapSensor", true),
                        ("drsZoneActive", true),
                        ("driverButton", true),
                        ("wetTrackFlag", true),
                    ],
                    &[("drsActuatorActive", false), ("audioChime", false)],
                    "Wet Track Invalidation (Safety Override)",
                ),
                row(
                    &[
                        ("gapSensor", true),
                        ("drsZoneActive", true),
                        ("driverButton", true),
                        ("wetTrackFlag", false),
                    ],
                    &[("drsActuatorActive", true), ("audioChime", true)],
                    "DRS DEPLOYED — WING FLAP ROTATED 85mm",
                ),
            ],
            redstone_components: vec![
                node(
                    "lever-gap",
                    "Gap Transponder",
                    RedstoneNodeType::Lever,
                    "GAP < 1.0s",
                    "Calibrated Redstone Comparator (Signal >= 14)",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Transponder Input",
                ),
                node(
                    "lever-zone",
                    "Trackside Beacon",
                    RedstoneNodeType::Lever,
                    "ZONE BEACON",
                    "Redstone Repeater Track Gate",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Track Geometry",
                ),
                node(
                    "lever-btn",
                    "Driver Paddle",
                    RedstoneNodeType::Lever,
                    "STEERING BTN",
                    "Stone Button Pulse Latch",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Driver Intent",
                ),
                node(
                    "lever-wet",
                    "Wet Track Flag",
                    RedstoneNodeType::Lever,
                    "WET / SC OVERRIDE",
                    "Redstone Torch Inverter (Active Low)",
                    SiliconGateKind::Not,
                    0,
                    false,
                    "Safety Invalidation",
                ),
                node(
                    "gate-and-3",
                    "FIA Permissive AND",
                    RedstoneNodeType::Torch,
                    "TRIPLE AND GATE",
                    "3-Wire Redstone Torch Array",
                    SiliconGateKind::And,
                    15,
                    true,
                    "Permissive Core",
                ),
                node(
                    "lamp-drs",
                    "Wing Hydraulic Solenoid",
                    RedstoneNodeType::Lamp,
                    "FLAP HYDRAULIC",
                    "Piston Extender (85mm Wing Opening)",
                    SiliconGateKind::Output,
                    15,
                    true,
                    "Mechanical Actuator",
                ),
            ],
            boolean_formula: s(
                "Y_{\\text{DRS}} = (\\text{Gap} \\land \\text{Zone} \\land \\neg \\text{Wet}) \\land \\text{Button}",
            ),
            ecu_firmware_cpp: s(
                "// Formula 1 SECU (Standard Electronic Control Unit) DRS Gate\nbool f1_evaluate_drs_permissive(const TelemetryFrame& frame, const DriverControls& ctrl) {\n    const bool gap_valid   = (frame.detection_gap_ms <= 1000);\n    const bool in_drs_zone = (frame.track_sector_flags & DRS_ZONE_MASK);\n    const bool wet_override= (frame.race_control_flags & (FLAG_WET | FLAG_SAFETY_CAR));\n\n    // Silicon Hardware Safety Interlock\n    const bool fia_permissive = gap_valid && in_drs_zone && !wet_override;\n\n    if (!fia_permissive) {\n        secu_lock_drs_hydraulic();\n        return false;\n    }\n\n    // Actuate hydraulic valve on steering button depress\n    if (ctrl.drs_paddle_pressed) {\n        secu_energize_drs_solenoid(85 /* mm opening */);\n        return true;\n    }\n    return false;\n}",
            ),
            physical_equation: s(
                "F_{\\text{drag}} = \\frac{1}{2} \\rho \\, C_d(\\text{DRS}) \\, A \\, v^2, \\quad C_d(\\text{open}) \\approx 0.80 \\cdot C_d(\\text{closed})",
            ),
            latency_budget_microseconds: 25,
        },
        SiliconCircuit {
            id: s("ring-buffer-eviction"),
            name: s("Telemetry Ring-Buffer Invariant Eviction Gate"),
            subtitle: s("High-Throughput Telemetry • Bounded GC Memory • Invariant Preservation"),
            domain: CircuitDomain::Telemetry,
            description: s(
                "Solves the high-consequence dilemma in real-time UDP telemetry streaming (10,000 events/sec): When memory ceiling is reached, stale frames must be discarded, but ANY frame containing an invariant failure or safety alarm must be locked into non-volatile storage.",
            ),
            inputs: vec![
                pin(
                    "bufferFull",
                    "Buffer Capacity Limit Reached",
                    "BUF FULL (N >= B_max)",
                    "True when allocated circular buffer reaches maximum capacity ceiling.",
                    true,
                ),
                pin(
                    "invariantViolation",
                    "Integrity Violation Flag Detected",
                    "VIOLATION FLAG",
                    "True when frame fails checksum, monotonic time, or range bounds.",
                    false,
                ),
                pin(
                    "frameArrival",
                    "New UDP Frame Arrived",
                    "FRAME RX",
                    "Hardware network interrupt pulse indicating wire packet receipt.",
                    true,
                ),
            ],
            outputs: vec![
                pin(
                    "evictOldest",
                    "Evict Oldest Normal Frame",
                    "EVICT TAIL",
                    "Advances head pointer, discarding stale non-critical frame.",
                    true,
                ),
                pin(
                    "emergencyFreeze",
                    "Lock Frame to Non-Volatile Flash",
                    "LOCK & ALERT",
                    "Freezes circular buffer and streams alert to Defense Arena.",
                    false,
                ),
            ],
            truth_table: vec![
                row(
                    &[
                        ("bufferFull", false),
                        ("invariantViolation", false),
                        ("frameArrival", true),
                    ],
                    &[("evictOldest", false), ("emergencyFreeze", false)],
                    "Normal Ingestion (Capacity Available)",
                ),
                row(
                    &[
                        ("bufferFull", true),
                        ("invariantViolation", false),
                        ("frameArrival", true),
                    ],
                    &[("evictOldest", true), ("emergencyFreeze", false)],
                    "Steady Ring Buffer Eviction (Constant Memory)",
                ),
                row(
                    &[
                        ("bufferFull", false),
                        ("invariantViolation", true),
                        ("frameArrival", true),
                    ],
                    &[("evictOldest", false), ("emergencyFreeze", true)],
                    "INTEGRITY ANOMALY DETECTED — BUFFER LOCKED",
                ),
                row(
                    &[
                        ("bufferFull", true),
                        ("invariantViolation", true),
                        ("frameArrival", true),
                    ],
                    &[("evictOldest", false), ("emergencyFreeze", true)],
                    "FULL BUFFER ANOMALY — EVICTION HALTED & LOGGED",
                ),
            ],
            redstone_components: vec![
                node(
                    "lever-full",
                    "Buffer Capacity Lever",
                    RedstoneNodeType::Lever,
                    "CAPACITY FULL",
                    "Chest Comparator Fullness Sensor (Level 15)",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Memory Monitor",
                ),
                node(
                    "lever-err",
                    "Violation Tripwire",
                    RedstoneNodeType::Lever,
                    "ALARM BIT",
                    "Redstone Torch Inverter Alarm",
                    SiliconGateKind::Input,
                    0,
                    false,
                    "Integrity Monitor",
                ),
                node(
                    "lever-rx",
                    "Frame Clock",
                    RedstoneNodeType::Lever,
                    "RX PULSE",
                    "Observer Network Wire Pulse",
                    SiliconGateKind::Input,
                    15,
                    true,
                    "Clock Trigger",
                ),
                node(
                    "gate-nor",
                    "Priority Lockout NOR",
                    RedstoneNodeType::Torch,
                    "PRIORITY LATCH",
                    "RS-NOR Latch with Override",
                    SiliconGateKind::Nor,
                    15,
                    true,
                    "Eviction Gate",
                ),
                node(
                    "lamp-evict",
                    "Evict Tail Lamp",
                    RedstoneNodeType::Lamp,
                    "TAIL DROP",
                    "Dispenser Eviction Dropper",
                    SiliconGateKind::Output,
                    15,
                    true,
                    "Pointer Advance",
                ),
                node(
                    "lamp-flash",
                    "Flash Lock Lamp",
                    RedstoneNodeType::Lamp,
                    "NV-FLASH LOCK",
                    "Redstone Lamp + Noteblock Siren",
                    SiliconGateKind::Output,
                    0,
                    false,
                    "Incident Lock",
                ),
            ],
            boolean_formula: s(
                "\\text{Evict} = B_{\\text{full}} \\land T_{\\text{rx}} \\land \\neg V, \\quad \\text{Lock} = T_{\\text{rx}} \\land V",
            ),
            ecu_firmware_cpp: s(
                "// High-Frequency Ring Buffer Ingestion Kernel (RingBuffer.cpp)\nbool RingBuffer::ingest_frame(const TelemetryWirePacket& packet) {\n    const bool is_full       = (count_ >= CAPACITY);\n    const bool has_violation = (packet.flags & FLAG_INVARIANT_VIOLATION);\n\n    // Silicon Invariant: Never evict when an audit anomaly is detected\n    if (has_violation) {\n        lock_to_non_volatile_storage(packet);\n        trigger_defense_incident(packet);\n        return false; // Halted eviction\n    }\n\n    if (is_full) {\n        // Discard oldest normal frame; advance read pointer\n        tail_ = (tail_ + 1) % CAPACITY;\n        count_--;\n    }\n\n    buffer_[head_] = packet;\n    head_ = (head_ + 1) % CAPACITY;\n    count_++;\n    return true;\n}",
            ),
            physical_equation: s(
                "\\lim_{t \\to \\infty} \\text{HeapAllocated}(t) \\le B_{\\max} \\cdot \\text{sizeof}(\\text{TelemetryFrame}) = \\mathcal{O}(1)",
            ),
            latency_budget_microseconds: 15,
        },
        SiliconCircuit {
            id: s("voxel-4bit-alu"),
            name: s("4-Bit Voxel Arithmetic Logic Unit (ALU)"),
            subtitle: s("Computer Architecture • Delta Calculations & Bitwise Masking"),
            domain: CircuitDomain::CompArch,
            description: s(
                "A complete 4-bit Arithmetic Logic Unit engineered with voxel redstone full-adders and logic gates. Powers spatial delta time calculations (SUB), cumulative distance integration (ADD), telemetry channel masking (AND), and speed threshold clamps (CMP).",
            ),
            inputs: vec![
                pin("a3", "Operand A Bit 3 (MSB)", "A[3]", "Value 8 bit", true),
                pin("a2", "Operand A Bit 2", "A[2]", "Value 4 bit", false),
                pin("a1", "Operand A Bit 1", "A[1]", "Value 2 bit", true),
                pin("a0", "Operand A Bit 0 (LSB)", "A[0]", "Value 1 bit", false),
                pin("b3", "Operand B Bit 3 (MSB)", "B[3]", "Value 8 bit", false),
                pin("b2", "Operand B Bit 2", "B[2]", "Value 4 bit", false),
                pin("b1", "Operand B Bit 1", "B[1]", "Value 2 bit", true),
                pin("b0", "Operand B Bit 0 (LSB)", "B[0]", "Value 1 bit", true),
                pin(
                    "opSub",
                    "Operation Selector (0=ADD, 1=SUB)",
                    "SUBTRACT",
                    "Inverts B and adds carry-in for 2's complement subtraction",
                    false,
                ),
            ],
            outputs: vec![
                pin("r3", "Result Bit 3 (MSB)", "R[3]", "Output bit 3", true),
                pin("r2", "Result Bit 2", "R[2]", "Output bit 2", true),
                pin("r1", "Result Bit 1", "R[1]", "Output bit 1", false),
                pin("r0", "Result Bit 0 (LSB)", "R[0]", "Output bit 0", true),
                pin(
                    "zeroFlag",
                    "Zero Flag (Z)",
                    "ZERO (Z)",
                    "True when result equals 0000",
                    false,
                ),
                pin(
                    "carryFlag",
                    "Carry / Borrow Flag (C)",
                    "CARRY (C)",
                    "Carry out from MSB",
                    false,
                ),
            ],
            truth_table: vec![
                row(
                    &[
                        ("a3", true),
                        ("a2", false),
                        ("a1", true),
                        ("a0", false),
                        ("b3", false),
                        ("b2", false),
                        ("b1", true),
                        ("b0", true),
                        ("opSub", false),
                    ],
                    &[
                        ("r3", true),
                        ("r2", true),
                        ("r1", false),
                        ("r0", true),
                        ("zeroFlag", false),
                        ("carryFlag", false),
                    ],
                    "ADD: 10 + 3 = 13 (1101_2)",
                ),
                row(
                    &[
                        ("a3", true),
                        ("a2", false),
                        ("a1", true),
                        ("a0", false),
                        ("b3", false),
                        ("b2", false),
                        ("b1", true),
                        ("b0", true),
                        ("opSub", true),
                    ],
                    &[
                        ("r3", false),
                        ("r2", true),
                        ("r1", true),
                        ("r0", true),
                        ("zeroFlag", false),
                        ("carryFlag", true),
                    ],
                    "SUB: 10 - 3 = 7 (0111_2) [Carry=1]",
                ),
                row(
                    &[
                        ("a3", false),
                        ("a2", true),
                        ("a1", false),
                        ("a0", false),
                        ("b3", false),
                        ("b2", true),
                        ("b1", false),
                        ("b0", false),
                        ("opSub", true),
                    ],
                    &[
                        ("r3", false),
                        ("r2", false),
                        ("r1", false),
                        ("r0", false),
                        ("zeroFlag", true),
                        ("carryFlag", true),
                    ],
                    "SUB: 4 - 4 = 0 (ZERO FLAG SET)",
                ),
                row(
                    &[
                        ("a3", true),
                        ("a2", true),
                        ("a1", true),
                        ("a0", true),
                        ("b3", false),
                        ("b2", false),
                        ("b1", false),
                        ("b0", true),
                        ("opSub", false),
                    ],
                    &[
                        ("r3", false),
                        ("r2", false),
                        ("r1", false),
                        ("r0", false),
                        ("zeroFlag", true),
                        ("carryFlag", true),
                    ],
                    "ADD: 15 + 1 = 16 (OVERFLOW CARRY OUT)",
                ),
            ],
            redstone_components: vec![
                node(
                    "fa-0",
                    "Bit 0 Full Adder",
                    RedstoneNodeType::Repeater,
                    "FA[0]",
                    "Dual XOR Redstone Array + AND Carry Conduit",
                    SiliconGateKind::FullAdder,
                    15,
                    true,
                    "LSB Adder",
                ),
                node(
                    "fa-1",
                    "Bit 1 Full Adder",
                    RedstoneNodeType::Repeater,
                    "FA[1]",
                    "Dual XOR Redstone Array + AND Carry Conduit",
                    SiliconGateKind::FullAdder,
                    15,
                    true,
                    "Bit 1 Adder",
                ),
                node(
                    "fa-2",
                    "Bit 2 Full Adder",
                    RedstoneNodeType::Repeater,
                    "FA[2]",
                    "Dual XOR Redstone Array + AND Carry Conduit",
                    SiliconGateKind::FullAdder,
                    15,
                    true,
                    "Bit 2 Adder",
                ),
                node(
                    "fa-3",
                    "Bit 3 Full Adder",
                    RedstoneNodeType::Repeater,
                    "FA[3]",
                    "Dual XOR Redstone Array + AND Carry Conduit",
                    SiliconGateKind::FullAdder,
                    15,
                    true,
                    "MSB Adder",
                ),
                node(
                    "nor-zero",
                    "Zero Detector NOR",
                    RedstoneNodeType::Torch,
                    "4-INPUT NOR",
                    "4-Wire Inverted Torch Bus",
                    SiliconGateKind::Nor,
                    0,
                    false,
                    "Zero Flag Detector",
                ),
                node(
                    "lamp-res",
                    "Result Display Lamps",
                    RedstoneNodeType::Lamp,
                    "4-BIT BUS",
                    "Bank of 4 Redstone Lamps with Signs",
                    SiliconGateKind::Output,
                    15,
                    true,
                    "ALU Output",
                ),
            ],
            boolean_formula: s(
                "S_i = A_i \\oplus B_i \\oplus C_i, \\quad C_{i+1} = (A_i \\land B_i) \\lor (C_i \\land (A_i \\oplus B_i))",
            ),
            ecu_firmware_cpp: s(
                "// Automotive Microcontroller ALU Assembly / Fast Bitwise C++\ninline uint8_t alu_compute_delta(uint8_t a, uint8_t b, bool is_sub, bool& zero, bool& carry) {\n    uint8_t result;\n    if (is_sub) {\n        carry  = (a >= b);\n        result = (a - b) & 0x0F; // 4-bit mask\n    } else {\n        uint16_t full_sum = (uint16_t)a + (uint16_t)b;\n        carry  = (full_sum > 15);\n        result = full_sum & 0x0F;\n    }\n    zero = (result == 0);\n    return result;\n}",
            ),
            physical_equation: s(
                "\\Delta t_i = \\sum_{k=0}^{i} \\left(\\frac{\\Delta s_k}{v_{1,k}} - \\frac{\\Delta s_k}{v_{2,k}}\\right)",
            ),
            latency_budget_microseconds: 5,
        },
    ]
});

pub fn get_silicon_circuit(id: &str) -> Option<&'static SiliconCircuit> {
    CANONICAL_CIRCUITS.iter().find(|c| c.id == id)
}

pub fn evaluate_circuit(id: &str, inputs: &BTreeMap<String, bool>) -> Option<CircuitEvaluation> {
    let get = |key: &str| inputs.get(key).copied().unwrap_or(false);
    match id {
        "abs-interlock" => {
            let wheel_slip = get("wheelSlip");
            let brake_depressed = get("brakeDepressed");
            let vehicle_speed = get("vehicleSpeed");
            let condition = wheel_slip && brake_depressed && vehicle_speed;
            Some(CircuitEvaluation {
                outputs: bool_map(&[
                    ("absPumpActive", condition),
                    ("cockpitAlertLamp", condition),
                ]),
                internal_signals: bool_map(&[
                    ("slipBrakeAnd", wheel_slip && brake_depressed),
                    ("speedPermissive", vehicle_speed),
                    ("pulseModulator", condition),
                ]),
            })
        }
        "f1-drs-gate" => {
            let gap_sensor = get("gapSensor");
            let drs_zone = get("drsZoneActive");
            let driver_button = get("driverButton");
            let wet_track = get("wetTrackFlag");
            let permissive = gap_sensor && drs_zone && !wet_track;
            let actuator = permissive && driver_button;
            Some(CircuitEvaluation {
                outputs: bool_map(&[("drsActuatorActive", actuator), ("audioChime", permissive)]),
                internal_signals: bool_map(&[
                    ("detectionAndZone", gap_sensor && drs_zone),
                    ("dryTrackPermissive", !wet_track),
                    ("hydraulicSolenoid", actuator),
                ]),
            })
        }
        "ring-buffer-eviction" => {
            let buffer_full = get("bufferFull");
            let invariant_violation = get("invariantViolation");
            let frame_arrival = get("frameArrival");
            let evict = buffer_full && frame_arrival && !invariant_violation;
            let freeze = frame_arrival && invariant_violation;
            Some(CircuitEvaluation {
                outputs: bool_map(&[("evictOldest", evict), ("emergencyFreeze", freeze)]),
                internal_signals: bool_map(&[
                    ("bufferWritePermitted", frame_arrival),
                    ("safeEvictionLine", !invariant_violation),
                    ("alarmTripWire", freeze),
                ]),
            })
        }
        "voxel-4bit-alu" => {
            let a = (if get("a3") { 8 } else { 0 })
                + (if get("a2") { 4 } else { 0 })
                + (if get("a1") { 2 } else { 0 })
                + (if get("a0") { 1 } else { 0 });
            let b = (if get("b3") { 8 } else { 0 })
                + (if get("b2") { 4 } else { 0 })
                + (if get("b1") { 2 } else { 0 })
                + (if get("b0") { 1 } else { 0 });
            let is_sub = get("opSub");

            let (res, carry) = if is_sub {
                let c = a >= b;
                let r = if a >= b { a - b } else { a + 16 - b };
                (r, c)
            } else {
                let sum = a + b;
                (sum % 16, sum > 15)
            };

            Some(CircuitEvaluation {
                outputs: bool_map(&[
                    ("r3", (res & 8) != 0),
                    ("r2", (res & 4) != 0),
                    ("r1", (res & 2) != 0),
                    ("r0", (res & 1) != 0),
                    ("zeroFlag", res == 0),
                    ("carryFlag", carry),
                ]),
                internal_signals: bool_map(&[
                    ("valA", a > 0),
                    ("valB", b > 0),
                    ("rawSum", res > 0),
                ]),
            })
        }
        _ => None,
    }
}
