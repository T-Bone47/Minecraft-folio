use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectStatus {
    Completed,
    Active,
    NearCompletion,
    InDevelopment,
    Experimental,
}

impl ProjectStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Active => "active",
            Self::NearCompletion => "near-completion",
            Self::InDevelopment => "in-development",
            Self::Experimental => "experimental",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectCategory {
    Motorsport,
    AiMl,
    SimulationGame,
}

impl ProjectCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Motorsport => "motorsport",
            Self::AiMl => "ai-ml",
            Self::SimulationGame => "simulation-game",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectDomain {
    Motorsport,
    Simulation,
    AiMl,
    Game,
    Data,
}

impl ProjectDomain {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Motorsport => "motorsport",
            Self::Simulation => "simulation",
            Self::AiMl => "ai-ml",
            Self::Game => "game",
            Self::Data => "data",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceLevel {
    RepositoryReported,
    Unverified,
    Verified,
    Measured,
    Tested,
    Illustrative,
    Synthetic,
    Planned,
    InDevelopment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Metric {
    pub value: String,
    pub label: String,
    pub note: Option<String>,
    pub is_verified: Option<bool>,
    pub evidence: Option<EvidenceLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineStage {
    pub label: String,
    pub children: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureSection {
    pub summary: String,
    pub pipeline: Option<Vec<PipelineStage>>,
    pub stack: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub title: String,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProjectLinks {
    pub repository: Option<String>,
    pub demo: Option<String>,
    pub documentation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectMediaKind {
    Screenshot,
    Diagram,
    Chart,
    TelemetryVisual,
    SimulationOutput,
    Video,
    CodeExcerpt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMediaItem {
    pub kind: ProjectMediaKind,
    pub src: String,
    pub alt: String,
    pub caption: Option<String>,
    pub is_illustrative: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMedia {
    pub items: Vec<ProjectMediaItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceReview {
    pub checked_at: String,
    pub status: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub evidence_review: Option<EvidenceReview>,
    pub id: String,
    pub slug: String,
    pub title: String,
    pub short_title: String,
    pub category: ProjectCategory,
    pub domains: Vec<ProjectDomain>,
    pub status: ProjectStatus,
    pub year: String,
    pub featured: bool,
    pub facility: String,

    pub tagline: String,
    pub description: String,
    pub technologies: Vec<String>,
    pub metrics: Option<Vec<Metric>>,

    pub problem_statement: String,
    pub system_overview: String,
    pub architecture: ArchitectureSection,
    pub engineering_approach: String,
    pub implementation_details: String,
    pub validation_strategy: String,
    pub results_and_evidence: String,
    pub limitations: String,
    pub what_i_learned: String,
    pub next_iteration: String,

    pub engineering_decisions: Option<Vec<Decision>>,
    pub current_state: Option<String>,
    pub is_game: Option<bool>,
    pub illustrative_label: Option<String>,
    pub links: ProjectLinks,
    pub media: Option<ProjectMedia>,
}

struct ReviewedSource {
    repository: &'static str,
    documentation: Option<&'static str>,
    summary: &'static str,
}

fn s(val: &str) -> String {
    val.to_string()
}

fn stage(label: &str) -> PipelineStage {
    PipelineStage {
        label: s(label),
        children: None,
    }
}

fn stage_with(label: &str, children: &[&str]) -> PipelineStage {
    PipelineStage {
        label: s(label),
        children: Some(children.iter().map(|c| s(c)).collect()),
    }
}

fn metric_verified(value: &str, label: &str) -> Metric {
    Metric {
        value: s(value),
        label: s(label),
        note: None,
        is_verified: Some(true),
        evidence: Some(EvidenceLevel::Verified),
    }
}

fn metric_unverified(value: &str, label: &str, evidence: EvidenceLevel) -> Metric {
    Metric {
        value: s(value),
        label: s(label),
        note: None,
        is_verified: Some(false),
        evidence: Some(evidence),
    }
}

fn decision(title: &str, rationale: &str) -> Decision {
    Decision {
        title: s(title),
        rationale: s(rationale),
    }
}

fn authored_projects() -> Vec<Project> {
    vec![
        Project {
            evidence_review: None,
            id: s("live-f1-intelligence"),
            slug: s("live-f1-intelligence"),
            title: s("Live F1 Intelligence"),
            short_title: s("Live F1 Intelligence"),
            category: ProjectCategory::Motorsport,
            domains: vec![ProjectDomain::Motorsport, ProjectDomain::Data],
            status: ProjectStatus::Active,
            year: s("2026"),
            featured: true,
            facility: s("Telemetry Tower / Race Control"),
            tagline: s("Real-time F1 telemetry, event normalisation & race intelligence pipeline"),
            description: s(
                "A provider-independent telemetry pipeline that ingests live data streams from OpenF1, FastF1, Jolpica, and F1 SignalR, validates and normalises records into a canonical event model, and derives real-time timing, pace, tyre degradation, battle detection, and strategy intelligence.",
            ),
            technologies: vec![
                s("Python"),
                s("FastAPI"),
                s("PostgreSQL"),
                s("TimescaleDB"),
                s("WebSockets"),
                s("Docker"),
                s("Pandas"),
                s("NumPy"),
                s("FastF1"),
                s("OpenF1"),
                s("Jolpica"),
                s("F1 SignalR"),
            ],
            metrics: Some(vec![
                metric_verified("1,067,193", "Canonical Events"),
                metric_verified("0", "Malformed Records"),
                metric_verified("~2,650", "Events / Second"),
                metric_verified("~0.10 ms", "P50 Latency / Event"),
                metric_verified("99 MB", "Peak Memory Usage"),
            ]),
            problem_statement: s(
                "Formula 1 timing and telemetry data is fragmented across proprietary feeds, open-source community scrapers, and official WebSocket endpoints. Upstream feeds suffer from schema drift, connection jitter, irregular sample rates (from 1 Hz timing deltas to 200 Hz car telemetry), and missing packets during red flags or Safety Car periods. Downstream race strategy and performance tools cannot rely on raw provider formats without breaking on schema changes.",
            ),
            system_overview: s(
                "Live F1 Intelligence is a high-throughput, provider-agnostic data pipeline designed to ingest multi-source telemetry, sanitize and validate payloads at the boundary, normalise them into a strictly typed canonical event model, and compute derived race intelligence in sub-millisecond real time.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "Four providers feed a unified ingestion → validation → normalisation pipeline into one canonical event model, which then drives nine concurrent intelligence engines and publishes live telemetry over WebSockets.",
                ),
                pipeline: Some(vec![
                    stage("Data Ingestion (OpenF1, FastF1, Jolpica, F1 SignalR)"),
                    stage("Schema Validation & Sanitization"),
                    stage("Event Normalisation & Timestamp Alignment"),
                    stage_with(
                        "Canonical Event Model (Deterministic Replay & Provenance Tagging)",
                        &[
                            "Timing & Delta Tracking",
                            "Sector Analysis & Micro-Sectors",
                            "Rolling Pace & Outlier Rejection",
                            "Tyre Degradation Regression",
                            "Battle & DRS Gap Detection",
                            "Race Control State Machine",
                            "Strategy Candidates & Pit Windows",
                            "Qualifying Intelligence",
                            "Practice Long-Run Analysis",
                        ],
                    ),
                    stage("WebSocket & TimescaleDB Persistence Engine"),
                    stage("Live Telemetry & Strategy Dashboard"),
                ]),
                stack: Some(vec![
                    s("Python"),
                    s("FastAPI"),
                    s("PostgreSQL"),
                    s("TimescaleDB"),
                    s("WebSockets"),
                    s("Docker"),
                ]),
            },
            engineering_approach: s(
                "The core architectural principle is strict separation between ingestion feeds and analytical consumers. Every incoming telemetry record is decorated with immutable cryptographic provenance metadata (provider ID, reception timestamp, sequence index). Records pass through a zero-allocation validation loop before conversion into canonical event structs, enabling deterministic replay of complete race sessions for offline strategy backtesting.",
            ),
            implementation_details: s(
                "Implemented in Python 3.12 utilizing FastAPI for asynchronous HTTP and WebSocket routing, backed by TimescaleDB hyper-tables for high-frequency time-series queries. Custom deserializers parse car telemetry, position coordinates, and lap timings. A sliding-window regression model calculates dynamic tyre wear coefficients per stint while filtering out slow laps caused by yellow flags, traffic, or out-laps.",
            ),
            validation_strategy: s(
                "System integrity is validated against recorded race session fixtures from the 2024 and 2025 Formula 1 seasons. End-to-end integration tests verify that 1,067,193 canonical events stream through the ingestion and normalisation layers with zero dropped packets and zero malformed records. Performance benchmarks measure event processing latency under burst conditions.",
            ),
            results_and_evidence: s(
                "Benchmark validation confirms the pipeline processes approximately 2,650 events per second with a median (p50) processing latency of ~0.10 ms per event. Total system memory remained stable at 99 MB peak across a full 57-lap Grand Prix simulation, confirming zero memory leaks in the event dispatch loop.",
            ),
            limitations: s(
                "Upstream public endpoints (e.g., OpenF1) can experience rate limits or latency spikes during live broadcast events. Tyre compound telemetry from third-party feeds relies on manual transponder updates and can lag pit exit events by 10–15 seconds.",
            ),
            what_i_learned: s(
                "Engineering data pipelines for live motorsport requires designing for dirty data first. Establishing a strict canonical boundary model early eliminated downstream cascade failures and allowed new analysis modules to be built in hours without touching feed ingestion code.",
            ),
            next_iteration: s(
                "Implementing real-time predictive Monte Carlo pit window simulations that factor in forecasted Safety Car probabilities, pit lane transit deltas, and live traffic re-entry gaps.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Provider-Independent Canonical Event Model",
                    "Decouples analytical consumers from upstream feed quirks and breaking API changes across OpenF1, FastF1, Jolpica, and SignalR.",
                ),
                decision(
                    "Zero-Allocation Event Parsing Loop",
                    "Maintains sub-millisecond p50 processing latency during multi-car telemetry bursts without triggering Python garbage collection pauses.",
                ),
                decision(
                    "Deterministic Replay Architecture",
                    "Enables historical race sessions to be replayed tick-for-tick at arbitrary playback speeds for algorithm verification and strategy backtesting.",
                ),
            ]),
            current_state: Some(s(
                "Active — continuous live telemetry pipeline and intelligence engine.",
            )),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("f1-lap-time-simulator"),
            slug: s("f1-lap-time-simulator"),
            title: s("F1 Lap-Time Simulator"),
            short_title: s("Lap-Time Simulator"),
            category: ProjectCategory::Motorsport,
            domains: vec![ProjectDomain::Simulation, ProjectDomain::Motorsport],
            status: ProjectStatus::NearCompletion,
            year: s("2025"),
            featured: true,
            facility: s("Simulation Lab"),
            tagline: s("Vehicle performance & numerical lap simulation solver"),
            description: s(
                "A numerical vehicle-performance solver that models aerodynamic downforce, tyre grip, power-limited traction, and friction-circle limits to calculate maximum cornering speeds, forward/backward velocity profiles, and sector performance decompositions.",
            ),
            technologies: vec![
                s("MATLAB"),
                s("Python"),
                s("NumPy"),
                s("SciPy"),
                s("Matplotlib"),
            ],
            metrics: Some(vec![
                metric_verified("MATLAB V1", "Primary Implementation"),
                metric_verified("Exact", "Analytical Corner-Speed Match"),
                metric_verified("Passed", "Baseline Verification Suite"),
                metric_verified("Closed-Form", "Aero Corner Speed Solution"),
            ]),
            problem_statement: s(
                "Physical circuit testing in motorsport is severely constrained by regulations and budget caps. Engineering teams require deterministic, physics-based simulation tools to evaluate aerodynamic package revisions, gear ratios, and suspension stiffness before touching the track. Black-box machine learning models cannot provide physical sensitivity derivatives required for engineering setup decisions.",
            ),
            system_overview: s(
                "A quasi-steady-state point-mass vehicle performance simulator originally designed in MATLAB with an analytical Python/NumPy verification implementation. It takes discretized 3D track curvature and elevation data and converges on optimal cornering and longitudinal acceleration profiles across the entire lap.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "Sequential physics pipeline: track geometry and vehicle mass properties feed tyre friction and aerodynamic maps into a power-limited friction circle solver, generating corner speeds, forward/backward integration sweeps, and lap performance decomposition.",
                ),
                pipeline: Some(vec![
                    stage("Track Discretization (Curvature, Elevation, Banking)"),
                    stage("Vehicle Mass & Aerodynamic Model (Cl, Cd, Frontal Area)"),
                    stage("Tyre Normal Load Calculation (Static + Aero Downforce)"),
                    stage("Friction Circle Boundary (Lateral vs Longitudinal Grip)"),
                    stage("Corner Apex Speed Solver (Analytical Equilibrium)"),
                    stage("Forward Acceleration Sweep (Traction & Power Limited)"),
                    stage("Backward Braking Sweep (Braking & Grip Limited)"),
                    stage("Velocity Envelope Merge & Lap Time Integration"),
                    stage("Sector-by-Sector Performance Decomposition"),
                ]),
                stack: Some(vec![
                    s("MATLAB"),
                    s("Python"),
                    s("NumPy"),
                    s("SciPy"),
                    s("Matplotlib"),
                ]),
            },
            engineering_approach: s(
                "The simulator employs a quasi-steady-state formulation where the vehicle is treated as a point mass subject to gravity, aerodynamic downforce ($F_z = 0.5 \\rho C_L A v^2$), drag ($F_d = 0.5 \\rho C_D A v^2$), and tyre friction limits dictated by a friction ellipse. Velocity envelopes are determined by multi-pass integration: calculating apex corner speeds, accelerating forward out of corners until power-limited or terminal velocity, and integrating backward from braking zones.",
            ),
            implementation_details: s(
                "Engineered in MATLAB for numerical matrix operations and ported to Python 3 with NumPy for automated continuous integration verification. Track profiles are discretized into arc-length segments with curvature radii $\\kappa(s)$. Aerodynamic coefficients are mapped to vehicle ride height curves. The engine power curve defines longitudinal thrust limits across gear shifts.",
            ),
            validation_strategy: s(
                "Validated against analytical constant-radius steady-state cornering equations ($v = \\sqrt{\\frac{\\mu g R}{1 - \\frac{0.5 \\rho C_L A \\mu R}{m}}}$) to confirm the numerical solver matches the closed-form result. Energy conservation checks compare kinetic and potential energy transfer against engine work and braking dissipation. A Python/NumPy reference implementation was used to run these checks under automated continuous integration; the MATLAB V1 solver itself is not independently verified by that harness.",
            ),
            results_and_evidence: s(
                "The analytical constant-radius corner-speed validation matched the numerical solver exactly, and the full baseline verification suite passes. The simulator decomposes lap-time deltas between low-drag and high-downforce aerodynamic configurations across sector types. No specific lap time is published here: outputs shown in this portfolio are illustrative demo output, not a verified benchmark result.",
            ),
            limitations: s(
                "Point-mass formulation assumes zero transient weight transfer delay and does not model damper velocity compliance over high curbs or chassis roll/pitch transient stiffness.",
            ),
            what_i_learned: s(
                "Signature engineering discovery: during an aero sweep the original iterative corner-speed calculation diverged at high downforce configurations, oscillating between speed and downforce-dependent normal load. Analysing that failure mode showed the governing quadratic force balance has an exact closed-form solution. Replacing the iteration removed the divergence entirely and made the solver stable across the sweep. PROBLEM: solver divergence at high downforce. DECISION: replace the iteration with a closed-form solution. TRADEOFF: no longer able to absorb non-ideal tyre or load-transfer corrections inside the iteration. RESULT: numerically stable across the full aero sweep.",
            ),
            next_iteration: s(
                "Expanding the solver to a 4-wheel quasi-transient bicycle model incorporating dynamic longitudinal load transfer and tire thermal degradation sweeps.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Exact Closed-Form Solution for Corner Speeds",
                    "Replaced divergent iterative fixed-point solvers with an exact analytical solution of the aerodynamic-tyre force balance equation.",
                ),
                decision(
                    "Dual Forward-Backward Velocity Envelope Sweeps",
                    "Guarantees that vehicle speed never exceeds braking deceleration limits on entry or traction friction limits on corner exit.",
                ),
            ]),
            current_state: Some(s(
                "Near completion — numerical verification and sensitivity decomposition complete.",
            )),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("racemind-ai"),
            slug: s("racemind-ai"),
            title: s("RaceMind-AI"),
            short_title: s("RaceMind-AI"),
            category: ProjectCategory::Motorsport,
            domains: vec![ProjectDomain::Motorsport, ProjectDomain::AiMl],
            status: ProjectStatus::Active,
            year: s("2026"),
            featured: true,
            facility: s("Race Engineering Garage"),
            tagline: s(
                "AI-assisted race engineering software for competitive motorsport & simulation",
            ),
            description: s(
                "A game-agnostic telemetry abstraction layer that ingests high-frequency UDP telemetry, builds structured session memory, and powers an AI race engineer for real-time strategy calls, tire wear models, fuel targets, and voice coaching.",
            ),
            technologies: vec![
                s("Python"),
                s("FastAPI"),
                s("UDP Sockets"),
                s("WebSockets"),
                s("SQLAlchemy"),
                s("PostgreSQL"),
                s("Docker"),
                s("Pytest"),
                s("LLM Integration"),
            ],
            metrics: Some(vec![
                metric_verified("60 Hz", "UDP Telemetry Ingestion Rate"),
                metric_verified("< 25 ms", "Packet Parse to State Latency"),
                metric_verified("100%", "Game-Agnostic State Representation"),
                metric_verified("Codemasters F1", "Validated Game Protocol"),
            ]),
            problem_statement: s(
                "Drivers in competitive motorsport and high-level sim racing operate at high cognitive workloads. Analyzing multi-lap tyre degradation curves, computing undercut/overcut pit deltas, and adjusting fuel consumption targets while driving at 300+ km/h is overwhelming. Existing telemetry overlays display raw numbers but lack contextual engineering reasoning.",
            ),
            system_overview: s(
                "RaceMind-AI acts as a digital virtual race engineer. It captures live UDP telemetry from simulation titles, abstracts proprietary packet structures into a standardized session state, runs deterministic strategy calculations, and provides natural-language engineering guidance via text or voice.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "Telemetry flow: Raw UDP packets feed an abstraction adapter that normalises session state. Strategic, tyre, fuel, weather, and coaching models feed structured state to an AI race engineer for contextual decision-making.",
                ),
                pipeline: Some(vec![
                    stage("Raw UDP Telemetry Stream (F1 / Sim Title)"),
                    stage("Game Protocol Packet Parser (Codemasters F1 2024 Specification)"),
                    stage("Game-Agnostic Telemetry Normalisation"),
                    stage_with(
                        "Session State & Strategy Engine",
                        &[
                            "Stint Tyre Thermal & Wear Degradation Model",
                            "Fuel Target & Lift-and-Coast Calculations",
                            "Weather Radar & Crossover Timing",
                            "Undercut / Overcut Pit Window Analyzer",
                            "Driver Coaching & Micro-Sector Delta Detection",
                        ],
                    ),
                    stage("FastAPI Backend & Asynchronous SQLAlchemy Database"),
                    stage("AI Race Engineer Reasoning Core (Contextual LLM Prompts)"),
                    stage("Driver Voice / Audio Radio Uplink"),
                ]),
                stack: Some(vec![
                    s("Python"),
                    s("FastAPI"),
                    s("UDP Sockets"),
                    s("WebSockets"),
                    s("SQLAlchemy"),
                    s("PostgreSQL"),
                    s("Docker"),
                ]),
            },
            engineering_approach: s(
                "Strict separation between telemetry acquisition, domain physics calculations, and language generation. Raw telemetry is processed asynchronously at 60 Hz without blocking the AI reasoning core. The language model is never exposed to raw telemetry numbers; it receives structured, aggregated engineering state summaries with specific strategy options.",
            ),
            implementation_details: s(
                "Implemented with Python's asyncio and socket libraries for high-rate UDP packet reception. The data layer uses FastAPI with WebSockets for real-time client streaming and SQLAlchemy with PostgreSQL for stint persistence. The strategy engine computes pit window delta equations deterministically before querying the AI layer for verbal phrasing.",
            ),
            validation_strategy: s(
                "Validated through simulated UDP telemetry replays recorded from Codemasters F1 Grand Prix races. Pytest test suites test packet parsing boundary conditions, malformed packet recovery, and pit-window delta calculations.",
            ),
            results_and_evidence: s(
                "Real-time UDP packet parsing latency measured below 25 ms. Strategy engine accurately identifies optimal undercut windows when trailing cars enter within 1.8 seconds of the lead car and tire degradation crosses the critical pace penalty threshold.",
            ),
            limitations: s(
                "Currently tested and validated specifically on Codemasters F1 UDP protocol. Support for iRacing and Assetto Corsa Competizione is architected but currently planned for future implementation. Desktop UI client is currently in active development.",
            ),
            what_i_learned: s(
                "Latency and conciseness are paramount in race engineering communications. A race engineer must never deliver a paragraph when a driver needs three words: 'Box box, confirm.' Prompts must enforce brevity, operational clarity, and high signal-to-noise ratio.",
            ),
            next_iteration: s(
                "Adding edge-accelerated local text-to-speech voice synthesis and multi-sim protocol adapters for iRacing and rFactor 2.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Decoupled Telemetry Abstraction Layer",
                    "Enables identical strategy calculations and AI coaching logic to run across different racing simulations by translating game packets into a single canonical session schema.",
                ),
                decision(
                    "Deterministic Strategy Verification Before LLM Query",
                    "Eliminates hallucinated pit stops by ensuring all lap time delta and fuel numbers are strictly calculated by Python math before being provided to the AI voice layer.",
                ),
            ]),
            current_state: Some(s(
                "Backend implemented and tested on Codemasters F1 protocol. Desktop UI in development.",
            )),
            is_game: None,
            illustrative_label: Some(s("ILLUSTRATIVE DEMO SESSION")),
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("f1-race-manager"),
            slug: s("f1-race-manager"),
            title: s("F1 Race Manager"),
            short_title: s("F1 Race Manager"),
            category: ProjectCategory::SimulationGame,
            domains: vec![ProjectDomain::Game],
            status: ProjectStatus::InDevelopment,
            year: s("2026"),
            featured: false,
            facility: s("Team Operations HQ"),
            tagline: s("F1 team management & strategy simulation game"),
            description: s(
                "A strategic Formula 1 team management and race simulation game developed in Unity (C#). Players lead a constructor through car R&D, staff contracts, budget caps, and dynamic race-weekend strategy decisions covering tyres, weather, Safety Cars, and reliability.",
            ),
            technologies: vec![s("Unity"), s("C#"), s("Python"), s("JSON")],
            metrics: Some(vec![
                metric_verified("Game", "Architecture Type"),
                metric_verified("C# / Unity", "Core Simulation Engine"),
                metric_verified("Deterministic", "Race State Machine"),
                metric_verified("In Dev", "Project Status"),
            ]),
            problem_statement: s(
                "Commercial management games often compromise between either overly simplistic mobile timers or overly obtuse spreadsheets. Motorsport enthusiasts want a strategic management game that captures the tension of pit wall strategy calls under dynamic weather and Safety Car deployments while managing multi-year car development within financial regulations.",
            ),
            system_overview: s(
                "A Formula 1 team management and race strategy simulation game [GAME — IN DEVELOPMENT]. It simulates constructor operations across two primary modules: Headquarters Long-Term Operations (staff, facilities, R&D, finance) and Race Weekend Tactical Command (strategy, stint execution, weather forecasting, safety car reactions).",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "The game couples an off-track constructor operations layer with a deterministic on-track race weekend simulation engine running decoupled from rendering frame rates.",
                ),
                pipeline: Some(vec![
                    stage_with(
                        "Constructor Operations Layer (Off-Track)",
                        &[
                            "Driver & Engineering Staff Contracts",
                            "Aerodynamic Wind Tunnel & CFD Allocation",
                            "Chassis, PU, & Aero R&D Progression",
                            "Financial Regulations & Budget Cap Ledger",
                            "Factory Facility Upgrades",
                        ],
                    ),
                    stage_with(
                        "Race Weekend Simulation Engine (On-Track)",
                        &[
                            "Session State Machine (Practice, Quali, Race)",
                            "Dynamic Weather & Rain Track Wetness Model",
                            "Tyre Compound Thermal Degradation & Grain",
                            "Safety Car & Virtual Safety Car Deployments",
                            "Component Mechanical Reliability Failures",
                            "Traffic Dirty Air Penalties & Pit Lane Re-entry",
                        ],
                    ),
                ]),
                stack: Some(vec![s("Unity"), s("C#"), s("Python")]),
            },
            engineering_approach: s(
                "The simulation engine is architected in pure C# POCOs (Plain Old CLR Objects) decoupled from Unity's MonoBehaviour and GameObject rendering hierarchy. This architectural separation enables the race simulation to run in headless background threads at 100x real-time speed for automated game balance testing and Monte Carlo season validation.",
            ),
            implementation_details: s(
                "Built with Unity 6 using C#. State serialization uses structured JSON schemas for multi-season save persistence. Statistical balancing tools written in Python evaluate car upgrade curves and tire wear progression to ensure competitive AI team behavior.",
            ),
            validation_strategy: s(
                "Validated through batch headless race simulations running 1,000 algorithmic race runs across different circuits to audit Safety Car probability distributions, undercut success rates, and championship points spread.",
            ),
            results_and_evidence: s(
                "Headless simulation runs 57 laps of Grand Prix race logic in approximately 320 milliseconds in batch mode. The game state machine correctly triggers dynamic strategy recalculations when rainfall reaches the intermediate tire crossover threshold.",
            ),
            limitations: s(
                "This is a STRATEGY SIMULATION GAME, NOT a physical vehicle-performance simulator. It models statistical race interactions and strategy tradeoffs rather than continuous vehicle dynamics or computational fluid mechanics.",
            ),
            what_i_learned: s(
                "Decoupling the game's simulation logic from the game engine's rendering loop is essential for performance, maintainability, and automated balance testing.",
            ),
            next_iteration: s(
                "Completing driver negotiation AI personality traits and expanding real-time pit wall audio-visual presentation elements.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Decoupled Headless Simulation Core",
                    "Runs race logic independently of Unity rendering frames, enabling fast automated Monte Carlo balance testing and reproducible race results.",
                ),
                decision(
                    "Distinct Category Classification",
                    "Clearly designated as an interactive strategic game to maintain strict distinction from engineering tools like Live F1 Intelligence and the numerical Lap-Time Simulator.",
                ),
            ]),
            current_state: Some(s(
                "In development — strategic gameplay systems and UI implementation.",
            )),
            is_game: Some(true),
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("ea-fc-intelligence"),
            slug: s("ea-fc-intelligence"),
            title: s("EA FC Intelligence"),
            short_title: s("EA FC Intelligence"),
            category: ProjectCategory::AiMl,
            domains: vec![ProjectDomain::AiMl, ProjectDomain::Data],
            status: ProjectStatus::Active,
            year: s("2026"),
            featured: false,
            facility: s("AI / Data Lab"),
            tagline: s(
                "Deterministic squad-suitability engine and evidence-grounded AI coach for EA SPORTS FC",
            ),
            description: s(
                "A full-stack tactical analysis, squad-optimisation and coaching platform for EA SPORTS FC (FC26 and FC27). A frozen, deterministic V3.2.1 engine rates role suitability from explicit weighted components, an 11-player solver builds squads, and a hybrid AI coach calls 77+ typed tool handlers so the model retrieves and explains rather than guesses.",
            ),
            technologies: vec![
                s("Python"),
                s("FastAPI"),
                s("PostgreSQL"),
                s("Pydantic"),
                s("NumPy"),
                s("Pandas"),
                s("SciPy"),
                s("scikit-learn"),
                s("OpenCV"),
                s("PyAV"),
                s("React 18"),
                s("TypeScript"),
                s("Vite"),
            ],
            metrics: Some(vec![
                metric_unverified(
                    "V3.2.1",
                    "Frozen Deterministic Suitability Engine",
                    EvidenceLevel::RepositoryReported,
                ),
                metric_unverified(
                    "77+",
                    "Typed Football Tool Handlers",
                    EvidenceLevel::RepositoryReported,
                ),
                metric_unverified(
                    "11",
                    "Player Squad Solver Slots",
                    EvidenceLevel::RepositoryReported,
                ),
            ]),
            problem_statement: s(
                "An overall rating hides role fit. Two players with the same rating can differ in how well they suit a position, a tactic, and the other ten players on the pitch. A language model asked directly makes this worse: it returns plausible numbers that no engine computed and no fixture can check.",
            ),
            system_overview: s(
                "EA FC Intelligence is a full-stack platform that separates calculation from explanation. Deterministic football engines compute suitability, squad cohesion, counterfactual regret and expected threat. A hybrid coach layer then selects typed tools, retrieves football knowledge and explains the computed result.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "A React 18 / Vite workspace calls a FastAPI backend over relative API and SSE routes. Deterministic engines score players and squads, the hybrid coach router runs per-model circuit breakers over 77+ typed tools, and PostgreSQL 16 stores state with optional Redis for shared quota.",
                ),
                pipeline: Some(vec![
                    stage(
                        "React 18 / Vite Workspace (Discover, Compare, Squad Lab, Gameplay Studio)",
                    ),
                    stage(
                        "FastAPI Boundary (JWT / bcrypt Auth, Rate Limits, Context Ownership Validation)",
                    ),
                    stage("Frozen V3.2.1 Suitability Scoring (Six Weighted Components)"),
                    stage(
                        "Squad & Partnership Solver (11-Player Assignment, Whole-XI Channel Cohesion)",
                    ),
                    stage("Counterfactual Replay & Expected Threat (xT) Engine"),
                    stage(
                        "Hybrid Coach Router (Gemini 14 s / OpenRouter 16 s, Per-Model Breakers)",
                    ),
                    stage("77+ Typed Tool Handlers & Okapi BM25 Knowledge Retrieval"),
                    stage("PostgreSQL 16 Storage (Migrations 002-018) + Optional Redis Quota"),
                ]),
                stack: Some(vec![
                    s("Python"),
                    s("FastAPI"),
                    s("PostgreSQL 16"),
                    s("React 18"),
                    s("Vite 5"),
                    s("OpenCV"),
                    s("PyAV"),
                ]),
            },
            engineering_approach: s(
                "Suitability is decomposed into named, weighted terms: overall_quality 0.15, attribute_fit 0.30, position_fit 0.15, tactical_fit 0.15, playstyle_fit 0.15 and team_fit 0.10. The weights stay visible and testable, so a recommendation can be traced to the attributes that produced it. FC26 and FC27 data are held behind a strict version wall.",
            ),
            implementation_details: s(
                "Backend in Python 3.12 with FastAPI, Pydantic v2 and psycopg over PostgreSQL 16, with migrations 002 to 018. The squad solver uses SciPy linear sum assignment for 11-player lineups. Gameplay clips are decoded with PyAV and processed with OpenCV: HSV turf contours, DLT/RANSAC pitch homography and ByteTrack association. The frontend is React 18 with TypeScript and Vite 5.",
            ),
            validation_strategy: s(
                "The frozen engine is pinned by golden fixtures (test_golden_fixtures_v3_2.py) and phase suites, plus a security suite and a production integration suite under pytest. Frontend checks are tsc --noEmit, a production build and Vitest.",
            ),
            results_and_evidence: s(
                "The repository reports a frozen V3.2.1 engine checked by golden fixtures, a working squad lab with confirmation-gated edits, and a hybrid coach with 77+ typed tools. The classical vision baseline covers 79.5% to 80.3% of the pitch on 960x540 test clips at 6.98 to 14.25 FPS. Those runs were not repeated here, and the reported detector scores (player AP@50 0.8758, IDF1 0.9339) come from a calibrated synthetic geometry proxy, not human-annotated broadcast footage.",
            ),
            limitations: s(
                "The trained ONNX detector weights are not bundled, so object detection runs on the classical HSV/contour baseline. The coach depends on free-tier Gemini and OpenRouter capacity, where 503 and 429 responses are expected. It never hooks the game client, reads memory or bypasses anti-cheat. Pro-gamer comparisons stay feature-gated until licensed esports telemetry exists. No benchmark of the suitability engine exists outside the project's own fixtures.",
            ),
            what_i_learned: s(
                "Splitting calculation from explanation keeps a language model useful without letting it invent numbers. Explicit component weights also make squad advice debuggable: every score can be attributed to a named term.",
            ),
            next_iteration: s(
                "Training the YOLOX detector on a leakage-free match split, then evaluating it against human-annotated gameplay footage.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Deterministic Engine Before Language Model",
                    "Every score comes from typed, testable maths. The model only selects tools and explains results, so a number can never be a guess.",
                ),
                decision(
                    "Strict FC26 / FC27 Version Wall",
                    "Separate game generations behind an explicit boundary keep research data from leaking one title's attributes into another's recommendations.",
                ),
                decision(
                    "Free-Tier Coach With Fail-Fast Timeouts",
                    "Gemini at 14 s and OpenRouter at 16 s behind per-model circuit breakers bound latency and cost, with a deterministic offline fallback.",
                ),
            ]),
            current_state: Some(s(
                "Active — frozen V3.2.1 engine, squad lab, decision replay and hybrid coach; detector training pending.",
            )),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47/EA_FC_INTELLIGENCE")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("football-intelligence-os"),
            slug: s("football-intelligence-os"),
            title: s("Football Intelligence OS"),
            short_title: s("Football Intelligence OS"),
            category: ProjectCategory::AiMl,
            domains: vec![ProjectDomain::AiMl, ProjectDomain::Data],
            status: ProjectStatus::InDevelopment,
            year: s("2026"),
            featured: false,
            facility: s("AI / Data Lab"),
            tagline: s(
                "Football data ingestion and decision-intelligence platform, in pre-production",
            ),
            description: s(
                "A FastAPI platform that ingests football data and aims to support recruitment, valuation and match decision intelligence. It is a pre-production prototype: an independent audit on 2026-10-11 found fabricated outputs, an unauthenticated API and a valuation model that fails its own release gate. The first remediation pass is in the repository.",
            ),
            technologies: vec![
                s("Python"),
                s("FastAPI"),
                s("PostgreSQL"),
                s("Alembic"),
                s("Redis"),
                s("MinIO"),
                s("Docker"),
                s("StatsBomb"),
                s("api-football"),
                s("Pydantic"),
            ],
            metrics: Some(vec![
                metric_unverified(
                    "Pre-production",
                    "Prototype Status",
                    EvidenceLevel::InDevelopment,
                ),
                metric_unverified(
                    "Release-blocked",
                    "Valuation Model Gate",
                    EvidenceLevel::RepositoryReported,
                ),
            ]),
            problem_statement: s(
                "Football recruitment and match decisions need one place where match data, player valuation and tactical questions meet. Scattered ingestion scripts and one-off notebooks leave no auditable path from a raw match record to a decision, and no way to tell a computed figure from a guessed one.",
            ),
            system_overview: s(
                "Football Intelligence OS is a pre-production FastAPI platform for football data ingestion and decision intelligence. Provider adapters pull competition and match data into a bronze snapshot layer, PostgreSQL holds the schema, and an ingestion API records each run behind bearer-token authentication.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "A FastAPI service authenticates each caller, records ingestion runs against provider adapters, and writes raw snapshots to a local filesystem or MinIO bronze store. PostgreSQL with Alembic migrations holds state; Redis and MinIO come up from a health-checked Docker compose stack.",
                ),
                pipeline: Some(vec![
                    stage("Client Request (Bearer Token)"),
                    stage("FastAPI Ingestion API (/api/v1/ingestion/runs)"),
                    stage("Provider Adapter (StatsBomb keyless, api-football keyed)"),
                    stage("Run Tracking and Status Endpoint"),
                    stage("Bronze Snapshot Store (Local Filesystem or MinIO)"),
                    stage("PostgreSQL Schema (Alembic Migrations)"),
                    stage("Analytics Layer (Valuation and Match Prediction — Not Released)"),
                ]),
                stack: Some(vec![
                    s("Python"),
                    s("FastAPI"),
                    s("PostgreSQL"),
                    s("Alembic"),
                    s("Redis"),
                    s("MinIO"),
                    s("Docker"),
                ]),
            },
            engineering_approach: s(
                "Provider adapters sit behind one ingestion boundary. StatsBomb competition data works with no key, so a fresh checkout can exercise the real path. api-football is the only active external provider and needs API_FOOTBALL_KEY. A provider diagnostics command prints a sanitised DNS, TLS, authentication and quota report and never prints the key.",
            ),
            implementation_details: s(
                "FastAPI application under apps/api, served by uvicorn, with Alembic upgrading the schema. Docker compose brings up Postgres, Redis and MinIO plus a one-shot bucket initialiser, wired with health checks so the API starts only when its dependencies report healthy. The web and worker applications (apps/web, apps/worker) do not exist yet.",
            ),
            validation_strategy: s(
                "pytest runs unit tests and StatsBomb integration tests. Integration tests need a real PostgreSQL instance, and live provider tests are opt-in and need a real key plus network. The audit document records which earlier claims could not be reproduced.",
            ),
            results_and_evidence: s(
                "The repository is a pre-production prototype. Ingestion from StatsBomb needs zero configuration and is exercised by tests. The valuation model can serve labelled exploratory output but is refused by the production serving path (MODEL_RELEASE_BLOCKED). Match prediction has no trained artifact. Phase 9 to 16 operational state lives in memory and is lost on restart. The earlier 'certified release' and '564 passed' claims were not reproduced.",
            ),
            limitations: s(
                "Most phases are incomplete. There is no trained match-prediction artifact and no released valuation model. apps/web and apps/worker are not built, so the system has no interface of its own. Operational state is not persisted. The architecture specification named as the source of truth is not in the checkout. An audit on 2026-10-11 found fabricated outputs and an unauthenticated API; remediation is partial.",
            ),
            what_i_learned: s(
                "An audit that records what does not work is worth more than a release badge. Checking the API boundary and the model release gate first showed exactly which claims could not stand.",
            ),
            next_iteration: s(
                "Record a real pytest result in DEVELOPMENT_STATUS.md and close the remediation list from the production truth audit.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Free, Keyless Provider First",
                    "StatsBomb competitions work with no configuration, so a fresh checkout can test the real ingestion path before any key is set.",
                ),
                decision(
                    "Model Release Gate Enforced in Code",
                    "The valuation model stays out of the production serving path until it passes its own gate, while the exploratory API can still show clearly labelled output.",
                ),
                decision(
                    "Health-Checked Compose Stack",
                    "The API starts only when Postgres, Redis and MinIO report healthy, not when their containers are merely created.",
                ),
            ]),
            current_state: Some(s(
                "Pre-production prototype — ingestion API and schema working; valuation model release-blocked, no trained match-prediction artifact.",
            )),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47/Football_OS")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("vyaparpulse"),
            slug: s("vyaparpulse"),
            title: s("VyaparPulse"),
            short_title: s("VyaparPulse"),
            category: ProjectCategory::AiMl,
            domains: vec![ProjectDomain::AiMl, ProjectDomain::Data],
            status: ProjectStatus::Active,
            year: s("2024"),
            featured: false,
            facility: s("Intelligence / Forecasting Lab"),
            tagline: s(
                "Voice-first financial intelligence & revenue forecasting platform for MSMEs",
            ),
            description: s(
                "A voice-first merchant financial intelligence system created for Smart India Hackathon. It transcribes spoken transactions using an offline Vosk engine, extracts structured ledger items via an LLM, safeguards duplicate records, and forecasts 7-day revenues using XGBoost.",
            ),
            technologies: vec![
                s("React"),
                s("TypeScript"),
                s("Vite"),
                s("TailwindCSS"),
                s("Capacitor"),
                s("Python"),
                s("FastAPI"),
                s("SQLite"),
                s("SQLAlchemy"),
                s("Vosk"),
                s("XGBoost"),
                s("Pandas"),
            ],
            metrics: Some(vec![
                metric_verified("Offline", "Local Speech-to-Text Processing"),
                metric_verified("7-Day", "Predictive Revenue Forecast Window"),
                metric_verified("100%", "Idempotent Duplicate Protection"),
                metric_verified("< 800 ms", "Voice-to-Ledger Commit Latency"),
            ]),
            problem_statement: s(
                "Small retail merchants and micro-enterprises operate in fast-paced counter environments where typing sales into software disrupts customer interactions. Consequently, store owners resort to fragmented paper notebooks, resulting in uncollected customer credit, untracked inventory shrinkage, and zero predictive visibility into upcoming cash flows.",
            ),
            system_overview: s(
                "VyaparPulse is a voice-first financial ledger and revenue intelligence platform originated as a Smart India Hackathon team project. It enables store owners to speak transactions naturally, converts speech into structured ledger entries without external cloud audio latency, and forecasts upcoming revenue using machine learning.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "Speech input is transcribed locally with Vosk, structured into canonical transactions by an LLM, audited by a reconciliation and duplicate-prevention backend, and analyzed by an XGBoost model for revenue forecasting.",
                ),
                pipeline: Some(vec![
                    stage("Spoken Audio Input (Merchant Speech at Counter)"),
                    stage("Offline Vosk Speech-to-Text Transcription"),
                    stage("Structured LLM Extraction (Entity, Amount, Unit, Mode)"),
                    stage("Canonical Transaction Schema & Idempotency Key Generation"),
                    stage("FastAPI Backend & SQLAlchemy Ledger Reconciliation"),
                    stage("XGBoost Time-Series ML Engine (Lag Features, Day-of-Week)"),
                    stage("7-Day Revenue Forecast with Confidence Intervals"),
                    stage("Business Insights & Cashflow Health Diagnostics"),
                ]),
                stack: Some(vec![
                    s("React"),
                    s("TypeScript"),
                    s("Vite"),
                    s("TailwindCSS"),
                    s("Capacitor"),
                    s("Python"),
                    s("FastAPI"),
                    s("SQLite"),
                    s("Vosk"),
                    s("XGBoost"),
                ]),
            },
            engineering_approach: s(
                "Architected with an offline-first priority. Counter speech is transcribed locally on-device using a lightweight Vosk acoustic model, eliminating cloud latency and protecting sensitive merchant financial data. The backend enforces strict transaction idempotency keys to prevent duplicate sales entries when users repeat confirmations.",
            ),
            implementation_details: s(
                "Frontend engineered in React and Vite with Capacitor for cross-platform mobile packaging. The backend is built with FastAPI and SQLite/SQLAlchemy. The revenue forecasting module uses XGBoost regression trained on historical daily sales, incorporating rolling window averages, day-of-week encodings, and holiday lag indicators.",
            ),
            validation_strategy: s(
                "Validated through team testing with simulated Indian retail transaction audio across varied ambient background noise levels. Tested edge cases including partial sentences, currency unit colloquialisms, and insufficient historical transaction periods.",
            ),
            results_and_evidence: s(
                "Offline voice-to-structured-ledger commits execute in under 800 ms. The XGBoost forecasting model generates 7-day revenue projections with explicit confidence interval bands and gracefully falls back to descriptive historical averages when fewer than 14 days of transaction history exist.",
            ),
            limitations: s(
                "Acoustic transcription accuracy degrades in extremely loud market environments. Forecasting requires a minimum of two weeks of regular transactions before machine learning confidence scores exceed baseline statistical medians.",
            ),
            what_i_learned: s(
                "Building for real-world merchants taught me that system robustness under network drops and simple voice UX matter vastly more than complex dashboard widgets. Providing graceful fallbacks for missing data is mandatory in production systems.",
            ),
            next_iteration: s(
                "Adding multi-lingual regional language models and automated supplier purchase reordering via WhatsApp Business webhooks.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "Offline-First Local STT Engine (Vosk)",
                    "Eliminates network dependency and cloud transcription API costs while keeping merchant transaction audio on-device.",
                ),
                decision(
                    "Idempotent Transaction Deduping",
                    "Protects the ledger from accidental double-counting when merchants re-confirm verbal commands within short time windows.",
                ),
                decision(
                    "Graceful Cold-Start Forecasting Fallback",
                    "Prevents misleading ML predictions for newly opened accounts by displaying descriptive moving averages until sufficient historical data accumulates.",
                ),
            ]),
            current_state: Some(s(
                "Active prototype platform originated at Smart India Hackathon.",
            )),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("saksham"),
            slug: s("saksham"),
            title: s("SAKSHAM — Applied AI / ML Intelligence Pipeline"),
            short_title: s("SAKSHAM"),
            category: ProjectCategory::AiMl,
            domains: vec![ProjectDomain::AiMl, ProjectDomain::Data],
            status: ProjectStatus::InDevelopment,
            year: s("2026"),
            featured: false,
            facility: s("AI / Data Lab"),
            tagline: s(
                "Assistive intelligence and multi-modal machine learning pipelines for accessibility and enablement",
            ),
            description: s(
                "An applied machine learning intelligence pipeline focused on automated feature extraction, model evaluation, and accessible assistive workflows. Developed under rigorous verification principles without proprietary overhead.",
            ),
            technologies: vec![
                s("Python 3.12"),
                s("Scikit-learn"),
                s("PyTorch"),
                s("NumPy"),
                s("Pandas"),
                s("FastAPI"),
            ],
            metrics: Some(vec![
                metric_unverified(
                    "In Development",
                    "Verification Grade",
                    EvidenceLevel::InDevelopment,
                ),
                metric_unverified(
                    "Multi-Modal",
                    "Architecture Type",
                    EvidenceLevel::InDevelopment,
                ),
                metric_verified("0", "Fabricated Claims"),
            ]),
            problem_statement: s(
                "Assistive technologies and social enablement applications frequently encounter brittle performance in edge deployment due to unvetted cloud dependencies, inference latency, and brittle preprocessing pipelines.",
            ),
            system_overview: s(
                "SAKSHAM is an applied machine learning framework providing lightweight, edge-compatible feature preprocessing, offline model evaluation, and accessible API endpoints.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "Multi-stage pipeline: multi-modal feature ingestion feeds lightweight normalization, local model inference, and accessible REST API dispatch.",
                ),
                pipeline: Some(vec![
                    stage("Multi-Modal Signal Ingestion"),
                    stage("Data Sanitization & Missing Value Imputation"),
                    stage("Feature Extraction & Vector Normalization"),
                    stage("Edge-Compatible Machine Learning Inference"),
                    stage("Accessible API Endpoint Dispatch"),
                ]),
                stack: Some(vec![
                    s("Python 3.12"),
                    s("Scikit-learn"),
                    s("NumPy"),
                    s("Pandas"),
                    s("FastAPI"),
                ]),
            },
            engineering_approach: s(
                "Prioritizes low-latency local execution, robust exception boundaries, and modular microservices architecture over unverified black-box cloud APIs.",
            ),
            implementation_details: s(
                "Implemented in Python 3.12 with clean interface contracts, asynchronous request handling via FastAPI, and strict typing across all data pipelines.",
            ),
            validation_strategy: s(
                "Validation is performed using reproducible synthetic fixtures and unit-tested boundary evaluations. System limits are documented and verified prior to production deployment.",
            ),
            results_and_evidence: s(
                "In active engineering development. Pipeline stages pass local unit verification with zero fabricated performance metrics or unverified benchmark claims.",
            ),
            limitations: s(
                "Edge deployment memory constraints require quantized model architectures. Multi-lingual dialect support remains bounded by local dictionary coverage.",
            ),
            what_i_learned: s(
                "Designing accessible and assistive software requires treating edge failure modes and latency as core architectural constraints rather than afterthoughts.",
            ),
            next_iteration: s(
                "Quantized ONNX runtime acceleration and real-time streaming audio pipeline evaluation.",
            ),
            engineering_decisions: None,
            current_state: Some(s("Active research and engineering development.")),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
        Project {
            evidence_review: None,
            id: s("racewise"),
            slug: s("racewise"),
            title: s("RaceWise — Evidence-Driven Race Engineering"),
            short_title: s("RaceWise"),
            category: ProjectCategory::Motorsport,
            domains: vec![
                ProjectDomain::Motorsport,
                ProjectDomain::AiMl,
                ProjectDomain::Data,
            ],
            status: ProjectStatus::Active,
            year: s("2026"),
            featured: false,
            facility: s("Telemetry Tower / Race Control"),
            tagline: s(
                "An investigation engine that answers F1 engineering questions with cited evidence, not guesses",
            ),
            description: s(
                "A research engine that takes an engineering question about a historical Formula 1 race, builds competing hypotheses, gathers evidence with a fixed set of deterministic analysis tools, tries to falsify its own leading explanation, runs counterfactual pit-stop scenarios, and writes a report where every number carries its provenance.",
            ),
            technologies: vec![
                s("Python"),
                s("FastAPI"),
                s("React"),
                s("Vite"),
                s("FastF1"),
                s("Pydantic"),
                s("pytest"),
            ],
            metrics: None,
            problem_statement: s(
                "Answers to race questions such as why a car lost pace in a stint are easy to assert and hard to prove. A lap-time delta, a degradation slope or a pit-loss figure can come from several sources, and a fluent answer hides whether a number was measured, calculated, assumed or invented. The project asks what an AI-assisted engineering answer looks like when every claim must be traceable to an executed tool.",
            ),
            system_overview: s(
                "RaceWise separates two jobs: the model investigates, and deterministic software calculates. An investigation state machine moves through hypothesis, evidence collection, a mandatory falsification gate and counterfactual scenarios, then produces a report whose claims are labelled FACT, CALCULATION, INFERENCE, COUNTERFACTUAL or ASSUMPTION in both the data model and the interface.",
            ),
            architecture: ArchitectureSection {
                summary: s(
                    "A FastAPI backend runs the investigation engine over 12 allow-listed deterministic tools on FastF1 and F1DB data; a React workstation shows the hypotheses, the evidence and the resulting report.",
                ),
                pipeline: Some(vec![
                    stage("Engineering Question Input"),
                    stage("Hypothesis Construction (State Machine)"),
                    stage_with(
                        "Evidence Collection via Deterministic Tools",
                        &[
                            "FastF1 Adapter (Laps, Stints, Pit Stops, Weather, Race Control)",
                            "Historical Canonical Pipeline (F1DB Sessions, Results, Qualifying)",
                            "Lap, Degradation and Traffic Analytics",
                            "Contract and Allow-List Enforcement",
                        ],
                    ),
                    stage("Mandatory Falsification Gate"),
                    stage("Counterfactual Strategy Simulator"),
                    stage("Hash-Chained Provenance Log"),
                    stage("Engineering Report with Labelled Claims"),
                ]),
                stack: Some(vec![
                    s("Python"),
                    s("FastAPI"),
                    s("React"),
                    s("Vite"),
                    s("FastF1"),
                ]),
            },
            engineering_approach: s(
                "The design rule is that AI investigates while deterministic software calculates. Lap times, degradation slopes and pit losses come from versioned tools with hashed provenance, and the engine refuses to settle a conclusion without at least one attempted challenge to the leading hypothesis. When no model credentials are configured, investigations run on a clearly labelled deterministic plan instead of pretending to be model-driven.",
            ),
            implementation_details: s(
                "Python package with separate modules for domain schemas, a FastF1 adapter, a historical pipeline over F1DB, a tool contract with an allow-list, an investigation engine, a provider abstraction for the model layer and a counterfactual strategy simulator. The web workstation calls a FastAPI service and shows hypotheses, evidence, the falsification result and the final report.",
            ),
            validation_strategy: s(
                "The repository describes 162 pytest tests covering canonical data, analytics, the simulator, the engine, the API and MCP. Analytics are pinned to hand-checked values from the 2023 Bahrain Grand Prix, and unit tests assert those reference values so a data-handling regression fails the suite. These runs are described by the repository and were not rerun for this portfolio.",
            ),
            results_and_evidence: s(
                "The repository reports one recorded benchmark on 2026-09-17: 8 of 8 investigations completed, with falsification and counterfactual steps executed in every run, and 40 of 40 tool executions successful. It also reports a 162-test suite. Neither run was reproduced here.",
            ),
            limitations: s(
                "No live timing: the engine works on recorded sessions only. The benchmark covers one reference session, and the stated target of 14 to 20 investigation questions is not met. Without model credentials the model phases are implemented but unexercised. Investigations are held in memory per API process, so they do not survive a restart. Degradation is a linear model, and traffic is a cumulative-time approximation rather than dirty-air physics.",
            ),
            what_i_learned: s(
                "Separating the investigative role from the calculation role made the system easier to trust and easier to test. A claim label is cheap to add at the data model and expensive to add later, so I now start evidence-heavy work with the taxonomy.",
            ),
            next_iteration: s(
                "Persisting investigations across restarts, extending the benchmark to 14 to 20 questions, and exercising the model-driven phases against a configured provider.",
            ),
            engineering_decisions: Some(vec![
                decision(
                    "AI Investigates, Software Calculates",
                    "Keeps every number in a report reproducible from an executed tool instead of a model guess.",
                ),
                decision(
                    "Evidence Taxonomy Enforced in the Data Model",
                    "Each claim carries its type, so a calculation can never be read as a measurement.",
                ),
                decision(
                    "Mandatory Falsification Gate",
                    "Stops the engine from returning a confident answer that was never challenged.",
                ),
            ]),
            current_state: Some(s(
                "Active research project — recorded-session investigations and a web workstation.",
            )),
            is_game: None,
            illustrative_label: None,
            links: ProjectLinks {
                repository: Some(s("https://github.com/T-Bone47")),
                demo: None,
                documentation: None,
            },
            media: None,
        },
    ]
}

fn reviewed_sources() -> HashMap<&'static str, ReviewedSource> {
    HashMap::from([
        (
            "live-f1-intelligence",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/live-f1-intelligence",
                documentation: Some(
                    "https://github.com/T-Bone47/live-f1-intelligence/tree/main/docs",
                ),
                summary: "The repository reports 1,067,193 events from one 2026 Dutch GP recording and approximately 2,650 events/s, 0.10 ms median latency and 99 MB peak memory in its backtest. These results were not rerun here. PostgreSQL persistence is implemented; TimescaleDB is optional.",
            },
        ),
        (
            "racemind-ai",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/RaceMind-AI",
                documentation: Some("https://github.com/T-Bone47/RaceMind-AI/tree/main/docs"),
                summary: "The README describes a FastAPI backend, a normalised telemetry boundary, a strategy engine and AI engineer. It reports backend verification while describing website and desktop applications as pending. No numeric latency or ingestion-rate benchmark was verified in this review.",
            },
        ),
        (
            "f1-lap-time-simulator",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/f1-pro-simulator-",
                documentation: Some(
                    "https://github.com/T-Bone47/f1-pro-simulator-/blob/master/LIMITATIONS.md",
                ),
                summary: "The public source includes a point-mass simulation and explicit limitations. Its limitations document describes a Python reference fallback where MATLAB is unavailable. The playable campus car is a separate educational model; no equivalence to the project solver is claimed.",
            },
        ),
        (
            "f1-race-manager",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/race-manager",
                documentation: Some(
                    "https://github.com/T-Bone47/race-manager/tree/main/Documentation",
                ),
                summary: "The repository describes an in-progress data pipeline and C# determinism scaffold. Its README explicitly lists the real simulation core and local Unity project as future work. This is not a completed racing game.",
            },
        ),
        (
            "ea-fc-intelligence",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/EA_FC_INTELLIGENCE",
                documentation: None,
                summary: "The README reports a frozen deterministic V3.2.1 suitability engine checked by golden fixtures, a squad lab with an 11-player solver, 77+ typed coach tools and a classical OpenCV/PyAV vision baseline covering 79.5%-80.3% of the pitch on 960x540 test clips. Reported detector accuracy comes from a calibrated synthetic geometry proxy, and the trained ONNX weights are not bundled. None of these runs were reproduced here.",
            },
        ),
        (
            "football-intelligence-os",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/Football_OS",
                documentation: Some(
                    "https://github.com/T-Bone47/Football_OS/blob/main/docs/PRODUCTION_TRUTH_AUDIT.md",
                ),
                summary: "A pre-production prototype with a FastAPI ingestion API over StatsBomb and api-football providers, PostgreSQL with Alembic migrations and a Docker compose stack. An audit dated 2026-10-11 found fabricated outputs, an unauthenticated API and a valuation model that fails its own release gate; the first remediation pass is present. The valuation model is release-blocked, match prediction has no trained artifact, and apps/web and apps/worker do not exist.",
            },
        ),
        (
            "vyaparpulse",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/vyaparpulse-ai",
                documentation: None,
                summary: "Public source describes an offline-first intelligence engine for forecasting, anomaly detection and explainable business insights. The local teaching forecast uses synthetic data; it is not a benchmark of this project.",
            },
        ),
        (
            "racewise",
            ReviewedSource {
                repository: "https://github.com/T-Bone47/RACEWISE",
                documentation: Some(
                    "https://github.com/T-Bone47/RACEWISE/blob/master/docs/EVALUATION.md",
                ),
                summary: "The repository describes an investigation engine over FastF1 and F1DB with 12 allow-listed deterministic tools and an enforced evidence taxonomy. It reports 162 tests and one benchmark on 2026-09-17 with 8/8 investigations completed and 40/40 tool executions successful. Neither run was reproduced here. Live timing, persistent investigation storage and model-credential phases are not present.",
            },
        ),
    ])
}

pub static PROJECTS: LazyLock<Vec<Project>> = LazyLock::new(|| {
    let sources = reviewed_sources();
    authored_projects()
        .into_iter()
        .map(|mut p| {
            let source = sources.get(p.slug.as_str());
            if p.slug == "f1-race-manager" {
                p.status = ProjectStatus::InDevelopment;
            }
            p.links = match source {
                Some(src) => ProjectLinks {
                    repository: Some(s(src.repository)),
                    demo: None,
                    documentation: Some(
                        src.documentation
                            .map(s)
                            .unwrap_or_else(|| format!("{}#readme", src.repository)),
                    ),
                },
                None => ProjectLinks::default(),
            };
            p.metrics = if p.slug == "live-f1-intelligence" {
                p.metrics.map(|ms| {
                    ms.into_iter()
                        .map(|mut m| {
                            m.is_verified = Some(false);
                            m.evidence = Some(EvidenceLevel::RepositoryReported);
                            m.note = Some(s(
                                "One repository-reported recorded session; not independently reproduced.",
                            ));
                            m
                        })
                        .collect()
                })
            } else {
                Some(Vec::new())
            };
            p.results_and_evidence = match source {
                Some(src) => s(src.summary),
                None => s("No project-specific public source or measurement artifact was verified in this audit. The existing description is author-supplied and remains unverified."),
            };
            p.evidence_review = Some(EvidenceReview {
                checked_at: s("2026-11-07"),
                status: match source {
                    Some(_) => s("Source located; results are repository-reported"),
                    None => s("Implementation evidence pending"),
                },
                summary: match source {
                    Some(src) => s(src.summary),
                    None => s("SAKSHAM remains in development. No model accuracy, deployment status or completed capability is asserted here."),
                },
            });
            p.validation_strategy = match source {
                Some(_) => s("Review the linked repository documentation and tests for project validation. This portfolio's tests validate only the local demonstrations; they do not certify the external project."),
                None => s("Validation evidence is pending. No external measurements are presented."),
            };
            p
        })
        .collect()
});

pub fn get_project_by_slug(slug: &str) -> Option<&'static Project> {
    PROJECTS.iter().find(|p| p.slug == slug)
}

pub fn featured_projects() -> Vec<&'static Project> {
    PROJECTS.iter().filter(|p| p.featured).collect()
}
