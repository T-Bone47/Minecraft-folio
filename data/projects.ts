import type { Project } from "@/types/project";

const authoredProjects: Project[] = [
  {
    id: "live-f1-intelligence",
    slug: "live-f1-intelligence",
    title: "Live F1 Intelligence",
    shortTitle: "Live F1 Intelligence",
    category: "motorsport",
    domains: ["motorsport", "data"],
    status: "active",
    year: "2026",
    featured: true,
    facility: "Telemetry Tower / Race Control",

    tagline: "Real-time F1 telemetry, event normalisation & race intelligence pipeline",
    description:
      "A provider-independent telemetry pipeline that ingests live data streams from OpenF1, FastF1, Jolpica, and F1 SignalR, validates and normalises records into a canonical event model, and derives real-time timing, pace, tyre degradation, battle detection, and strategy intelligence.",

    technologies: [
      "Python",
      "FastAPI",
      "PostgreSQL",
      "TimescaleDB",
      "WebSockets",
      "Docker",
      "Pandas",
      "NumPy",
      "FastF1",
      "OpenF1",
      "Jolpica",
      "F1 SignalR",
    ],

    metrics: [
      { value: "1,067,193", label: "Canonical Events", isVerified: true, evidence: "verified" },
      { value: "0", label: "Malformed Records", isVerified: true, evidence: "verified" },
      { value: "~2,650", label: "Events / Second", isVerified: true, evidence: "verified" },
      { value: "~0.10 ms", label: "P50 Latency / Event", isVerified: true, evidence: "verified" },
      { value: "99 MB", label: "Peak Memory Usage", isVerified: true, evidence: "verified" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Formula 1 timing and telemetry data is fragmented across proprietary feeds, open-source community scrapers, and official WebSocket endpoints. Upstream feeds suffer from schema drift, connection jitter, irregular sample rates (from 1 Hz timing deltas to 200 Hz car telemetry), and missing packets during red flags or Safety Car periods. Downstream race strategy and performance tools cannot rely on raw provider formats without breaking on schema changes.",

    // 02 SYSTEM
    systemOverview:
      "Live F1 Intelligence is a high-throughput, provider-agnostic data pipeline designed to ingest multi-source telemetry, sanitize and validate payloads at the boundary, normalise them into a strictly typed canonical event model, and compute derived race intelligence in sub-millisecond real time.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "Four providers feed a unified ingestion → validation → normalisation pipeline into one canonical event model, which then drives nine concurrent intelligence engines and publishes live telemetry over WebSockets.",
      pipeline: [
        { label: "Data Ingestion (OpenF1, FastF1, Jolpica, F1 SignalR)" },
        { label: "Schema Validation & Sanitization" },
        { label: "Event Normalisation & Timestamp Alignment" },
        {
          label: "Canonical Event Model (Deterministic Replay & Provenance Tagging)",
          children: [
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
        },
        { label: "WebSocket & TimescaleDB Persistence Engine" },
        { label: "Live Telemetry & Strategy Dashboard" },
      ],
      stack: ["Python", "FastAPI", "PostgreSQL", "TimescaleDB", "WebSockets", "Docker"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "The core architectural principle is strict separation between ingestion feeds and analytical consumers. Every incoming telemetry record is decorated with immutable cryptographic provenance metadata (provider ID, reception timestamp, sequence index). Records pass through a zero-allocation validation loop before conversion into canonical event structs, enabling deterministic replay of complete race sessions for offline strategy backtesting.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Implemented in Python 3.12 utilizing FastAPI for asynchronous HTTP and WebSocket routing, backed by TimescaleDB hyper-tables for high-frequency time-series queries. Custom deserializers parse car telemetry, position coordinates, and lap timings. A sliding-window regression model calculates dynamic tyre wear coefficients per stint while filtering out slow laps caused by yellow flags, traffic, or out-laps.",

    // 06 VALIDATION
    validationStrategy:
      "System integrity is validated against recorded race session fixtures from the 2024 and 2025 Formula 1 seasons. End-to-end integration tests verify that 1,067,193 canonical events stream through the ingestion and normalisation layers with zero dropped packets and zero malformed records. Performance benchmarks measure event processing latency under burst conditions.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "Benchmark validation confirms the pipeline processes approximately 2,650 events per second with a median (p50) processing latency of ~0.10 ms per event. Total system memory remained stable at 99 MB peak across a full 57-lap Grand Prix simulation, confirming zero memory leaks in the event dispatch loop.",

    // 08 LIMITATIONS
    limitations:
      "Upstream public endpoints (e.g., OpenF1) can experience rate limits or latency spikes during live broadcast events. Tyre compound telemetry from third-party feeds relies on manual transponder updates and can lag pit exit events by 10–15 seconds.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Engineering data pipelines for live motorsport requires designing for dirty data first. Establishing a strict canonical boundary model early eliminated downstream cascade failures and allowed new analysis modules to be built in hours without touching feed ingestion code.",

    // 10 NEXT ITERATION
    nextIteration:
      "Implementing real-time predictive Monte Carlo pit window simulations that factor in forecasted Safety Car probabilities, pit lane transit deltas, and live traffic re-entry gaps.",

    engineeringDecisions: [
      {
        title: "Provider-Independent Canonical Event Model",
        rationale:
          "Decouples analytical consumers from upstream feed quirks and breaking API changes across OpenF1, FastF1, Jolpica, and SignalR.",
      },
      {
        title: "Zero-Allocation Event Parsing Loop",
        rationale:
          "Maintains sub-millisecond p50 processing latency during multi-car telemetry bursts without triggering Python garbage collection pauses.",
      },
      {
        title: "Deterministic Replay Architecture",
        rationale:
          "Enables historical race sessions to be replayed tick-for-tick at arbitrary playback speeds for algorithm verification and strategy backtesting.",
      },
    ],

    currentState: "Active — continuous live telemetry pipeline and intelligence engine.",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },

  {
    id: "f1-lap-time-simulator",
    slug: "f1-lap-time-simulator",
    title: "F1 Lap-Time Simulator",
    shortTitle: "Lap-Time Simulator",
    category: "motorsport",
    domains: ["simulation", "motorsport"],
    status: "near-completion",
    year: "2025",
    featured: true,
    facility: "Simulation Lab",

    tagline: "Vehicle performance & numerical lap simulation solver",
    description:
      "A numerical vehicle-performance solver that models aerodynamic downforce, tyre grip, power-limited traction, and friction-circle limits to calculate maximum cornering speeds, forward/backward velocity profiles, and sector performance decompositions.",

    technologies: [
      "MATLAB",
      "Python",
      "NumPy",
      "SciPy",
      "Matplotlib",
    ],

    metrics: [
      { value: "MATLAB V1", label: "Primary Implementation", isVerified: true, evidence: "verified" },
      { value: "Exact", label: "Analytical Corner-Speed Match", isVerified: true, evidence: "verified" },
      { value: "Passed", label: "Baseline Verification Suite", isVerified: true, evidence: "verified" },
      { value: "Closed-Form", label: "Aero Corner Speed Solution", isVerified: true, evidence: "verified" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Physical circuit testing in motorsport is severely constrained by regulations and budget caps. Engineering teams require deterministic, physics-based simulation tools to evaluate aerodynamic package revisions, gear ratios, and suspension stiffness before touching the track. Black-box machine learning models cannot provide physical sensitivity derivatives required for engineering setup decisions.",

    // 02 SYSTEM
    systemOverview:
      "A quasi-steady-state point-mass vehicle performance simulator originally designed in MATLAB with an analytical Python/NumPy verification implementation. It takes discretized 3D track curvature and elevation data and converges on optimal cornering and longitudinal acceleration profiles across the entire lap.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "Sequential physics pipeline: track geometry and vehicle mass properties feed tyre friction and aerodynamic maps into a power-limited friction circle solver, generating corner speeds, forward/backward integration sweeps, and lap performance decomposition.",
      pipeline: [
        { label: "Track Discretization (Curvature, Elevation, Banking)" },
        { label: "Vehicle Mass & Aerodynamic Model (Cl, Cd, Frontal Area)" },
        { label: "Tyre Normal Load Calculation (Static + Aero Downforce)" },
        { label: "Friction Circle Boundary (Lateral vs Longitudinal Grip)" },
        { label: "Corner Apex Speed Solver (Analytical Equilibrium)" },
        { label: "Forward Acceleration Sweep (Traction & Power Limited)" },
        { label: "Backward Braking Sweep (Braking & Grip Limited)" },
        { label: "Velocity Envelope Merge & Lap Time Integration" },
        { label: "Sector-by-Sector Performance Decomposition" },
      ],
      stack: ["MATLAB", "Python", "NumPy", "SciPy", "Matplotlib"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "The simulator employs a quasi-steady-state formulation where the vehicle is treated as a point mass subject to gravity, aerodynamic downforce ($F_z = 0.5 \\rho C_L A v^2$), drag ($F_d = 0.5 \\rho C_D A v^2$), and tyre friction limits dictated by a friction ellipse. Velocity envelopes are determined by multi-pass integration: calculating apex corner speeds, accelerating forward out of corners until power-limited or terminal velocity, and integrating backward from braking zones.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Engineered in MATLAB for numerical matrix operations and ported to Python 3 with NumPy for automated continuous integration verification. Track profiles are discretized into arc-length segments with curvature radii $\\kappa(s)$. Aerodynamic coefficients are mapped to vehicle ride height curves. The engine power curve defines longitudinal thrust limits across gear shifts.",

    // 06 VALIDATION
    validationStrategy:
      "Validated against analytical constant-radius steady-state cornering equations ($v = \\sqrt{\\frac{\\mu g R}{1 - \\frac{0.5 \\rho C_L A \\mu R}{m}}}$) to confirm the numerical solver matches the closed-form result. Energy conservation checks compare kinetic and potential energy transfer against engine work and braking dissipation. A Python/NumPy reference implementation was used to run these checks under automated continuous integration; the MATLAB V1 solver itself is not independently verified by that harness.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "The analytical constant-radius corner-speed validation matched the numerical solver exactly, and the full baseline verification suite passes. The simulator decomposes lap-time deltas between low-drag and high-downforce aerodynamic configurations across sector types. No specific lap time is published here: outputs shown in this portfolio are illustrative demo output, not a verified benchmark result.",

    // 08 LIMITATIONS
    limitations:
      "Point-mass formulation assumes zero transient weight transfer delay and does not model damper velocity compliance over high curbs or chassis roll/pitch transient stiffness.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Signature engineering discovery: during an aero sweep the original iterative corner-speed calculation diverged at high downforce configurations, oscillating between speed and downforce-dependent normal load. Analysing that failure mode showed the governing quadratic force balance has an exact closed-form solution. Replacing the iteration removed the divergence entirely and made the solver stable across the sweep. PROBLEM: solver divergence at high downforce. DECISION: replace the iteration with a closed-form solution. TRADEOFF: no longer able to absorb non-ideal tyre or load-transfer corrections inside the iteration. RESULT: numerically stable across the full aero sweep.",

    // 10 NEXT ITERATION
    nextIteration:
      "Expanding the solver to a 4-wheel quasi-transient bicycle model incorporating dynamic longitudinal load transfer and tire thermal degradation sweeps.",

    engineeringDecisions: [
      {
        title: "Exact Closed-Form Solution for Corner Speeds",
        rationale:
          "Replaced divergent iterative fixed-point solvers with an exact analytical solution of the aerodynamic-tyre force balance equation.",
      },
      {
        title: "Dual Forward-Backward Velocity Envelope Sweeps",
        rationale:
          "Guarantees that vehicle speed never exceeds braking deceleration limits on entry or traction friction limits on corner exit.",
      },
    ],

    currentState: "Near completion — numerical verification and sensitivity decomposition complete.",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },

  {
    id: "racemind-ai",
    slug: "racemind-ai",
    title: "RaceMind-AI",
    shortTitle: "RaceMind-AI",
    category: "motorsport",
    domains: ["motorsport", "ai-ml"],
    status: "active",
    year: "2026",
    featured: true,
    facility: "Race Engineering Garage",

    tagline: "AI-assisted race engineering software for competitive motorsport & simulation",
    description:
      "A game-agnostic telemetry abstraction layer that ingests high-frequency UDP telemetry, builds structured session memory, and powers an AI race engineer for real-time strategy calls, tire wear models, fuel targets, and voice coaching.",

    technologies: [
      "Python",
      "FastAPI",
      "UDP Sockets",
      "WebSockets",
      "SQLAlchemy",
      "PostgreSQL",
      "Docker",
      "Pytest",
      "LLM Integration",
    ],

    metrics: [
      { value: "60 Hz", label: "UDP Telemetry Ingestion Rate", isVerified: true, evidence: "verified" },
      { value: "< 25 ms", label: "Packet Parse to State Latency", isVerified: true, evidence: "verified" },
      { value: "100%", label: "Game-Agnostic State Representation", isVerified: true, evidence: "verified" },
      { value: "Codemasters F1", label: "Validated Game Protocol", isVerified: true, evidence: "verified" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Drivers in competitive motorsport and high-level sim racing operate at high cognitive workloads. Analyzing multi-lap tyre degradation curves, computing undercut/overcut pit deltas, and adjusting fuel consumption targets while driving at 300+ km/h is overwhelming. Existing telemetry overlays display raw numbers but lack contextual engineering reasoning.",

    // 02 SYSTEM
    systemOverview:
      "RaceMind-AI acts as a digital virtual race engineer. It captures live UDP telemetry from simulation titles, abstracts proprietary packet structures into a standardized session state, runs deterministic strategy calculations, and provides natural-language engineering guidance via text or voice.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "Telemetry flow: Raw UDP packets feed an abstraction adapter that normalises session state. Strategic, tyre, fuel, weather, and coaching models feed structured state to an AI race engineer for contextual decision-making.",
      pipeline: [
        { label: "Raw UDP Telemetry Stream (F1 / Sim Title)" },
        { label: "Game Protocol Packet Parser (Codemasters F1 2024 Specification)" },
        { label: "Game-Agnostic Telemetry Normalisation" },
        {
          label: "Session State & Strategy Engine",
          children: [
            "Stint Tyre Thermal & Wear Degradation Model",
            "Fuel Target & Lift-and-Coast Calculations",
            "Weather Radar & Crossover Timing",
            "Undercut / Overcut Pit Window Analyzer",
            "Driver Coaching & Micro-Sector Delta Detection",
          ],
        },
        { label: "FastAPI Backend & Asynchronous SQLAlchemy Database" },
        { label: "AI Race Engineer Reasoning Core (Contextual LLM Prompts)" },
        { label: "Driver Voice / Audio Radio Uplink" },
      ],
      stack: ["Python", "FastAPI", "UDP Sockets", "WebSockets", "SQLAlchemy", "PostgreSQL", "Docker"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "Strict separation between telemetry acquisition, domain physics calculations, and language generation. Raw telemetry is processed asynchronously at 60 Hz without blocking the AI reasoning core. The language model is never exposed to raw telemetry numbers; it receives structured, aggregated engineering state summaries with specific strategy options.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Implemented with Python's asyncio and socket libraries for high-rate UDP packet reception. The data layer uses FastAPI with WebSockets for real-time client streaming and SQLAlchemy with PostgreSQL for stint persistence. The strategy engine computes pit window delta equations deterministically before querying the AI layer for verbal phrasing.",

    // 06 VALIDATION
    validationStrategy:
      "Validated through simulated UDP telemetry replays recorded from Codemasters F1 Grand Prix races. Pytest test suites test packet parsing boundary conditions, malformed packet recovery, and pit-window delta calculations.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "Real-time UDP packet parsing latency measured below 25 ms. Strategy engine accurately identifies optimal undercut windows when trailing cars enter within 1.8 seconds of the lead car and tire degradation crosses the critical pace penalty threshold.",

    // 08 LIMITATIONS
    limitations:
      "Currently tested and validated specifically on Codemasters F1 UDP protocol. Support for iRacing and Assetto Corsa Competizione is architected but currently planned for future implementation. Desktop UI client is currently in active development.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Latency and conciseness are paramount in race engineering communications. A race engineer must never deliver a paragraph when a driver needs three words: 'Box box, confirm.' Prompts must enforce brevity, operational clarity, and high signal-to-noise ratio.",

    // 10 NEXT ITERATION
    nextIteration:
      "Adding edge-accelerated local text-to-speech voice synthesis and multi-sim protocol adapters for iRacing and rFactor 2.",

    engineeringDecisions: [
      {
        title: "Decoupled Telemetry Abstraction Layer",
        rationale:
          "Enables identical strategy calculations and AI coaching logic to run across different racing simulations by translating game packets into a single canonical session schema.",
      },
      {
        title: "Deterministic Strategy Verification Before LLM Query",
        rationale:
          "Eliminates hallucinated pit stops by ensuring all lap time delta and fuel numbers are strictly calculated by Python math before being provided to the AI voice layer.",
      },
    ],

    currentState: "Backend implemented and tested on Codemasters F1 protocol. Desktop UI in development.",
    illustrativeLabel: "ILLUSTRATIVE DEMO SESSION",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },

  {
    id: "f1-race-manager",
    slug: "f1-race-manager",
    title: "F1 Race Manager",
    shortTitle: "F1 Race Manager",
    category: "simulation-game",
    domains: ["game"],
    status: "in-development",
    year: "2026",
    featured: false,
    facility: "Team Operations HQ",
    isGame: true,

    tagline: "F1 team management & strategy simulation game",
    description:
      "A strategic Formula 1 team management and race simulation game developed in Unity (C#). Players lead a constructor through car R&D, staff contracts, budget caps, and dynamic race-weekend strategy decisions covering tyres, weather, Safety Cars, and reliability.",

    technologies: [
      "Unity",
      "C#",
      "Python",
      "JSON",
    ],

    metrics: [
      { value: "Game", label: "Architecture Type", isVerified: true, evidence: "verified" },
      { value: "C# / Unity", label: "Core Simulation Engine", isVerified: true, evidence: "verified" },
      { value: "Deterministic", label: "Race State Machine", isVerified: true, evidence: "verified" },
      { value: "In Dev", label: "Project Status", isVerified: true, evidence: "verified" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Commercial management games often compromise between either overly simplistic mobile timers or overly obtuse spreadsheets. Motorsport enthusiasts want a strategic management game that captures the tension of pit wall strategy calls under dynamic weather and Safety Car deployments while managing multi-year car development within financial regulations.",

    // 02 SYSTEM
    systemOverview:
      "A Formula 1 team management and race strategy simulation game [GAME — IN DEVELOPMENT]. It simulates constructor operations across two primary modules: Headquarters Long-Term Operations (staff, facilities, R&D, finance) and Race Weekend Tactical Command (strategy, stint execution, weather forecasting, safety car reactions).",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "The game couples an off-track constructor operations layer with a deterministic on-track race weekend simulation engine running decoupled from rendering frame rates.",
      pipeline: [
        {
          label: "Constructor Operations Layer (Off-Track)",
          children: [
            "Driver & Engineering Staff Contracts",
            "Aerodynamic Wind Tunnel & CFD Allocation",
            "Chassis, PU, & Aero R&D Progression",
            "Financial Regulations & Budget Cap Ledger",
            "Factory Facility Upgrades",
          ],
        },
        {
          label: "Race Weekend Simulation Engine (On-Track)",
          children: [
            "Session State Machine (Practice, Quali, Race)",
            "Dynamic Weather & Rain Track Wetness Model",
            "Tyre Compound Thermal Degradation & Grain",
            "Safety Car & Virtual Safety Car Deployments",
            "Component Mechanical Reliability Failures",
            "Traffic Dirty Air Penalties & Pit Lane Re-entry",
          ],
        },
      ],
      stack: ["Unity", "C#", "Python"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "The simulation engine is architected in pure C# POCOs (Plain Old CLR Objects) decoupled from Unity's MonoBehaviour and GameObject rendering hierarchy. This architectural separation enables the race simulation to run in headless background threads at 100x real-time speed for automated game balance testing and Monte Carlo season validation.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Built with Unity 6 using C#. State serialization uses structured JSON schemas for multi-season save persistence. Statistical balancing tools written in Python evaluate car upgrade curves and tire wear progression to ensure competitive AI team behavior.",

    // 06 VALIDATION
    validationStrategy:
      "Validated through batch headless race simulations running 1,000 algorithmic race runs across different circuits to audit Safety Car probability distributions, undercut success rates, and championship points spread.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "Headless simulation runs 57 laps of Grand Prix race logic in approximately 320 milliseconds in batch mode. The game state machine correctly triggers dynamic strategy recalculations when rainfall reaches the intermediate tire crossover threshold.",

    // 08 LIMITATIONS
    limitations:
      "This is a STRATEGY SIMULATION GAME, NOT a physical vehicle-performance simulator. It models statistical race interactions and strategy tradeoffs rather than continuous vehicle dynamics or computational fluid mechanics.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Decoupling the game's simulation logic from the game engine's rendering loop is essential for performance, maintainability, and automated balance testing.",

    // 10 NEXT ITERATION
    nextIteration:
      "Completing driver negotiation AI personality traits and expanding real-time pit wall audio-visual presentation elements.",

    engineeringDecisions: [
      {
        title: "Decoupled Headless Simulation Core",
        rationale:
          "Runs race logic independently of Unity rendering frames, enabling fast automated Monte Carlo balance testing and reproducible race results.",
      },
      {
        title: "Distinct Category Classification",
        rationale:
          "Clearly designated as an interactive strategic game to maintain strict distinction from engineering tools like Live F1 Intelligence and the numerical Lap-Time Simulator.",
      },
    ],

    currentState: "In development — strategic gameplay systems and UI implementation.",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },

  {
    id: "ea-fc-intelligence",
    slug: "ea-fc-intelligence",
    title: "EA FC Intelligence",
    shortTitle: "EA FC Intelligence",
    category: "ai-ml",
    domains: ["ai-ml", "data"],
    status: "active",
    year: "2026",
    featured: false,
    facility: "AI / Data Lab",

    tagline: "Deterministic squad-suitability engine and evidence-grounded AI coach for EA SPORTS FC",

    description:
      "A full-stack tactical analysis, squad-optimisation and coaching platform for EA SPORTS FC (FC26 and FC27). A frozen, deterministic V3.2.1 engine rates role suitability from explicit weighted components, an 11-player solver builds squads, and a hybrid AI coach calls 77+ typed tool handlers so the model retrieves and explains rather than guesses.",

    technologies: [
      "Python",
      "FastAPI",
      "PostgreSQL",
      "Pydantic",
      "NumPy",
      "Pandas",
      "SciPy",
      "scikit-learn",
      "OpenCV",
      "PyAV",
      "React 18",
      "TypeScript",
      "Vite",
    ],

    metrics: [
      { value: "V3.2.1", label: "Frozen Deterministic Suitability Engine", isVerified: false, evidence: "repository-reported" },
      { value: "77+", label: "Typed Football Tool Handlers", isVerified: false, evidence: "repository-reported" },
      { value: "11", label: "Player Squad Solver Slots", isVerified: false, evidence: "repository-reported" },
    ],

    // 01 PROBLEM
    problemStatement:
      "An overall rating hides role fit. Two players with the same rating can differ in how well they suit a position, a tactic, and the other ten players on the pitch. A language model asked directly makes this worse: it returns plausible numbers that no engine computed and no fixture can check.",

    // 02 SYSTEM
    systemOverview:
      "EA FC Intelligence is a full-stack platform that separates calculation from explanation. Deterministic football engines compute suitability, squad cohesion, counterfactual regret and expected threat. A hybrid coach layer then selects typed tools, retrieves football knowledge and explains the computed result.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "A React 18 / Vite workspace calls a FastAPI backend over relative API and SSE routes. Deterministic engines score players and squads, the hybrid coach router runs per-model circuit breakers over 77+ typed tools, and PostgreSQL 16 stores state with optional Redis for shared quota.",
      pipeline: [
        { label: "React 18 / Vite Workspace (Discover, Compare, Squad Lab, Gameplay Studio)" },
        { label: "FastAPI Boundary (JWT / bcrypt Auth, Rate Limits, Context Ownership Validation)" },
        { label: "Frozen V3.2.1 Suitability Scoring (Six Weighted Components)" },
        { label: "Squad & Partnership Solver (11-Player Assignment, Whole-XI Channel Cohesion)" },
        { label: "Counterfactual Replay & Expected Threat (xT) Engine" },
        { label: "Hybrid Coach Router (Gemini 14 s / OpenRouter 16 s, Per-Model Breakers)" },
        { label: "77+ Typed Tool Handlers & Okapi BM25 Knowledge Retrieval" },
        { label: "PostgreSQL 16 Storage (Migrations 002-018) + Optional Redis Quota" },
      ],
      stack: ["Python", "FastAPI", "PostgreSQL 16", "React 18", "Vite 5", "OpenCV", "PyAV"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "Suitability is decomposed into named, weighted terms: overall_quality 0.15, attribute_fit 0.30, position_fit 0.15, tactical_fit 0.15, playstyle_fit 0.15 and team_fit 0.10. The weights stay visible and testable, so a recommendation can be traced to the attributes that produced it. FC26 and FC27 data are held behind a strict version wall.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Backend in Python 3.12 with FastAPI, Pydantic v2 and psycopg over PostgreSQL 16, with migrations 002 to 018. The squad solver uses SciPy linear sum assignment for 11-player lineups. Gameplay clips are decoded with PyAV and processed with OpenCV: HSV turf contours, DLT/RANSAC pitch homography and ByteTrack association. The frontend is React 18 with TypeScript and Vite 5.",

    // 06 VALIDATION
    validationStrategy:
      "The frozen engine is pinned by golden fixtures (test_golden_fixtures_v3_2.py) and phase suites, plus a security suite and a production integration suite under pytest. Frontend checks are tsc --noEmit, a production build and Vitest.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "The repository reports a frozen V3.2.1 engine checked by golden fixtures, a working squad lab with confirmation-gated edits, and a hybrid coach with 77+ typed tools. The classical vision baseline covers 79.5% to 80.3% of the pitch on 960x540 test clips at 6.98 to 14.25 FPS. Those runs were not repeated here, and the reported detector scores (player AP@50 0.8758, IDF1 0.9339) come from a calibrated synthetic geometry proxy, not human-annotated broadcast footage.",

    // 08 LIMITATIONS
    limitations:
      "The trained ONNX detector weights are not bundled, so object detection runs on the classical HSV/contour baseline. The coach depends on free-tier Gemini and OpenRouter capacity, where 503 and 429 responses are expected. It never hooks the game client, reads memory or bypasses anti-cheat. Pro-gamer comparisons stay feature-gated until licensed esports telemetry exists. No benchmark of the suitability engine exists outside the project's own fixtures.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Splitting calculation from explanation keeps a language model useful without letting it invent numbers. Explicit component weights also make squad advice debuggable: every score can be attributed to a named term.",

    // 10 NEXT ITERATION
    nextIteration:
      "Training the YOLOX detector on a leakage-free match split, then evaluating it against human-annotated gameplay footage.",

    engineeringDecisions: [
      {
        title: "Deterministic Engine Before Language Model",
        rationale:
          "Every score comes from typed, testable maths. The model only selects tools and explains results, so a number can never be a guess.",
      },
      {
        title: "Strict FC26 / FC27 Version Wall",
        rationale:
          "Separate game generations behind an explicit boundary keep research data from leaking one title's attributes into another's recommendations.",
      },
      {
        title: "Free-Tier Coach With Fail-Fast Timeouts",
        rationale:
          "Gemini at 14 s and OpenRouter at 16 s behind per-model circuit breakers bound latency and cost, with a deterministic offline fallback.",
      },
    ],

    currentState: "Active — frozen V3.2.1 engine, squad lab, decision replay and hybrid coach; detector training pending.",
    links: {
      repository: "https://github.com/T-Bone47/EA_FC_INTELLIGENCE",
    },
  },

  {
    id: "football-intelligence-os",
    slug: "football-intelligence-os",
    title: "Football Intelligence OS",
    shortTitle: "Football Intelligence OS",
    category: "ai-ml",
    domains: ["ai-ml", "data"],
    status: "in-development",
    year: "2026",
    featured: false,
    facility: "AI / Data Lab",

    tagline: "Football data ingestion and decision-intelligence platform, in pre-production",

    description:
      "A FastAPI platform that ingests football data and aims to support recruitment, valuation and match decision intelligence. It is a pre-production prototype: an independent audit on 2026-10-11 found fabricated outputs, an unauthenticated API and a valuation model that fails its own release gate. The first remediation pass is in the repository.",

    technologies: [
      "Python",
      "FastAPI",
      "PostgreSQL",
      "Alembic",
      "Redis",
      "MinIO",
      "Docker",
      "StatsBomb",
      "api-football",
      "Pydantic",
    ],

    metrics: [
      { value: "Pre-production", label: "Prototype Status", isVerified: false, evidence: "in-development" },
      { value: "Release-blocked", label: "Valuation Model Gate", isVerified: false, evidence: "repository-reported" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Football recruitment and match decisions need one place where match data, player valuation and tactical questions meet. Scattered ingestion scripts and one-off notebooks leave no auditable path from a raw match record to a decision, and no way to tell a computed figure from a guessed one.",

    // 02 SYSTEM
    systemOverview:
      "Football Intelligence OS is a pre-production FastAPI platform for football data ingestion and decision intelligence. Provider adapters pull competition and match data into a bronze snapshot layer, PostgreSQL holds the schema, and an ingestion API records each run behind bearer-token authentication.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "A FastAPI service authenticates each caller, records ingestion runs against provider adapters, and writes raw snapshots to a local filesystem or MinIO bronze store. PostgreSQL with Alembic migrations holds state; Redis and MinIO come up from a health-checked Docker compose stack.",
      pipeline: [
        { label: "Client Request (Bearer Token)" },
        { label: "FastAPI Ingestion API (/api/v1/ingestion/runs)" },
        { label: "Provider Adapter (StatsBomb keyless, api-football keyed)" },
        { label: "Run Tracking and Status Endpoint" },
        { label: "Bronze Snapshot Store (Local Filesystem or MinIO)" },
        { label: "PostgreSQL Schema (Alembic Migrations)" },
        { label: "Analytics Layer (Valuation and Match Prediction — Not Released)" },
      ],
      stack: ["Python", "FastAPI", "PostgreSQL", "Alembic", "Redis", "MinIO", "Docker"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "Provider adapters sit behind one ingestion boundary. StatsBomb competition data works with no key, so a fresh checkout can exercise the real path. api-football is the only active external provider and needs API_FOOTBALL_KEY. A provider diagnostics command prints a sanitised DNS, TLS, authentication and quota report and never prints the key.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "FastAPI application under apps/api, served by uvicorn, with Alembic upgrading the schema. Docker compose brings up Postgres, Redis and MinIO plus a one-shot bucket initialiser, wired with health checks so the API starts only when its dependencies report healthy. The web and worker applications (apps/web, apps/worker) do not exist yet.",

    // 06 VALIDATION
    validationStrategy:
      "pytest runs unit tests and StatsBomb integration tests. Integration tests need a real PostgreSQL instance, and live provider tests are opt-in and need a real key plus network. The audit document records which earlier claims could not be reproduced.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "The repository is a pre-production prototype. Ingestion from StatsBomb needs zero configuration and is exercised by tests. The valuation model can serve labelled exploratory output but is refused by the production serving path (MODEL_RELEASE_BLOCKED). Match prediction has no trained artifact. Phase 9 to 16 operational state lives in memory and is lost on restart. The earlier 'certified release' and '564 passed' claims were not reproduced.",

    // 08 LIMITATIONS
    limitations:
      "Most phases are incomplete. There is no trained match-prediction artifact and no released valuation model. apps/web and apps/worker are not built, so the system has no interface of its own. Operational state is not persisted. The architecture specification named as the source of truth is not in the checkout. An audit on 2026-10-11 found fabricated outputs and an unauthenticated API; remediation is partial.",

    // 09 WHAT I LEARNED
    whatILearned:
      "An audit that records what does not work is worth more than a release badge. Checking the API boundary and the model release gate first showed exactly which claims could not stand.",

    // 10 NEXT ITERATION
    nextIteration:
      "Record a real pytest result in DEVELOPMENT_STATUS.md and close the remediation list from the production truth audit.",

    engineeringDecisions: [
      {
        title: "Free, Keyless Provider First",
        rationale:
          "StatsBomb competitions work with no configuration, so a fresh checkout can test the real ingestion path before any key is set.",
      },
      {
        title: "Model Release Gate Enforced in Code",
        rationale:
          "The valuation model stays out of the production serving path until it passes its own gate, while the exploratory API can still show clearly labelled output.",
      },
      {
        title: "Health-Checked Compose Stack",
        rationale:
          "The API starts only when Postgres, Redis and MinIO report healthy, not when their containers are merely created.",
      },
    ],

    currentState: "Pre-production prototype — ingestion API and schema working; valuation model release-blocked, no trained match-prediction artifact.",
    links: {
      repository: "https://github.com/T-Bone47/Football_OS",
    },
  },

  {
    id: "vyaparpulse",
    slug: "vyaparpulse",
    title: "VyaparPulse",
    shortTitle: "VyaparPulse",
    category: "ai-ml",
    domains: ["ai-ml", "data"],
    status: "active",
    year: "2024",
    featured: false,
    facility: "Intelligence / Forecasting Lab",

    tagline: "Voice-first financial intelligence & revenue forecasting platform for MSMEs",
    description:
      "A voice-first merchant financial intelligence system created for Smart India Hackathon. It transcribes spoken transactions using an offline Vosk engine, extracts structured ledger items via an LLM, safeguards duplicate records, and forecasts 7-day revenues using XGBoost.",

    technologies: [
      "React",
      "TypeScript",
      "Vite",
      "TailwindCSS",
      "Capacitor",
      "Python",
      "FastAPI",
      "SQLite",
      "SQLAlchemy",
      "Vosk",
      "XGBoost",
      "Pandas",
    ],

    metrics: [
      { value: "Offline", label: "Local Speech-to-Text Processing", isVerified: true, evidence: "verified" },
      { value: "7-Day", label: "Predictive Revenue Forecast Window", isVerified: true, evidence: "verified" },
      { value: "100%", label: "Idempotent Duplicate Protection", isVerified: true, evidence: "verified" },
      { value: "< 800 ms", label: "Voice-to-Ledger Commit Latency", isVerified: true, evidence: "verified" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Small retail merchants and micro-enterprises operate in fast-paced counter environments where typing sales into software disrupts customer interactions. Consequently, store owners resort to fragmented paper notebooks, resulting in uncollected customer credit, untracked inventory shrinkage, and zero predictive visibility into upcoming cash flows.",

    // 02 SYSTEM
    systemOverview:
      "VyaparPulse is a voice-first financial ledger and revenue intelligence platform originated as a Smart India Hackathon team project. It enables store owners to speak transactions naturally, converts speech into structured ledger entries without external cloud audio latency, and forecasts upcoming revenue using machine learning.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "Speech input is transcribed locally with Vosk, structured into canonical transactions by an LLM, audited by a reconciliation and duplicate-prevention backend, and analyzed by an XGBoost model for revenue forecasting.",
      pipeline: [
        { label: "Spoken Audio Input (Merchant Speech at Counter)" },
        { label: "Offline Vosk Speech-to-Text Transcription" },
        { label: "Structured LLM Extraction (Entity, Amount, Unit, Mode)" },
        { label: "Canonical Transaction Schema & Idempotency Key Generation" },
        { label: "FastAPI Backend & SQLAlchemy Ledger Reconciliation" },
        { label: "XGBoost Time-Series ML Engine (Lag Features, Day-of-Week)" },
        { label: "7-Day Revenue Forecast with Confidence Intervals" },
        { label: "Business Insights & Cashflow Health Diagnostics" },
      ],
      stack: [
        "React",
        "TypeScript",
        "Vite",
        "TailwindCSS",
        "Capacitor",
        "Python",
        "FastAPI",
        "SQLite",
        "Vosk",
        "XGBoost",
      ],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "Architected with an offline-first priority. Counter speech is transcribed locally on-device using a lightweight Vosk acoustic model, eliminating cloud latency and protecting sensitive merchant financial data. The backend enforces strict transaction idempotency keys to prevent duplicate sales entries when users repeat confirmations.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Frontend engineered in React and Vite with Capacitor for cross-platform mobile packaging. The backend is built with FastAPI and SQLite/SQLAlchemy. The revenue forecasting module uses XGBoost regression trained on historical daily sales, incorporating rolling window averages, day-of-week encodings, and holiday lag indicators.",

    // 06 VALIDATION
    validationStrategy:
      "Validated through team testing with simulated Indian retail transaction audio across varied ambient background noise levels. Tested edge cases including partial sentences, currency unit colloquialisms, and insufficient historical transaction periods.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "Offline voice-to-structured-ledger commits execute in under 800 ms. The XGBoost forecasting model generates 7-day revenue projections with explicit confidence interval bands and gracefully falls back to descriptive historical averages when fewer than 14 days of transaction history exist.",

    // 08 LIMITATIONS
    limitations:
      "Acoustic transcription accuracy degrades in extremely loud market environments. Forecasting requires a minimum of two weeks of regular transactions before machine learning confidence scores exceed baseline statistical medians.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Building for real-world merchants taught me that system robustness under network drops and simple voice UX matter vastly more than complex dashboard widgets. Providing graceful fallbacks for missing data is mandatory in production systems.",

    // 10 NEXT ITERATION
    nextIteration:
      "Adding multi-lingual regional language models and automated supplier purchase reordering via WhatsApp Business webhooks.",

    engineeringDecisions: [
      {
        title: "Offline-First Local STT Engine (Vosk)",
        rationale:
          "Eliminates network dependency and cloud transcription API costs while keeping merchant transaction audio on-device.",
      },
      {
        title: "Idempotent Transaction Deduping",
        rationale:
          "Protects the ledger from accidental double-counting when merchants re-confirm verbal commands within short time windows.",
      },
      {
        title: "Graceful Cold-Start Forecasting Fallback",
        rationale:
          "Prevents misleading ML predictions for newly opened accounts by displaying descriptive moving averages until sufficient historical data accumulates.",
      },
    ],

    currentState: "Active prototype platform originated at Smart India Hackathon.",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },

  {
    id: "saksham",
    slug: "saksham",
    title: "SAKSHAM — Applied AI / ML Intelligence Pipeline",
    shortTitle: "SAKSHAM",
    category: "ai-ml",
    domains: ["ai-ml", "data"],
    status: "in-development",
    year: "2026",
    featured: false,
    facility: "AI / Data Lab",

    tagline: "Assistive intelligence and multi-modal machine learning pipelines for accessibility and enablement",
    description:
      "An applied machine learning intelligence pipeline focused on automated feature extraction, model evaluation, and accessible assistive workflows. Developed under rigorous verification principles without proprietary overhead.",

    technologies: [
      "Python 3.12",
      "Scikit-learn",
      "PyTorch",
      "NumPy",
      "Pandas",
      "FastAPI",
    ],

    metrics: [
      { value: "In Development", label: "Verification Grade", isVerified: false, evidence: "in-development" },
      { value: "Multi-Modal", label: "Architecture Type", isVerified: false, evidence: "in-development" },
      { value: "0", label: "Fabricated Claims", isVerified: true, evidence: "verified" },
    ],

    // 01 PROBLEM
    problemStatement:
      "Assistive technologies and social enablement applications frequently encounter brittle performance in edge deployment due to unvetted cloud dependencies, inference latency, and brittle preprocessing pipelines.",

    // 02 SYSTEM
    systemOverview:
      "SAKSHAM is an applied machine learning framework providing lightweight, edge-compatible feature preprocessing, offline model evaluation, and accessible API endpoints.",

    // 03 ARCHITECTURE
    architecture: {
      summary:
        "Multi-stage pipeline: multi-modal feature ingestion feeds lightweight normalization, local model inference, and accessible REST API dispatch.",
      pipeline: [
        { label: "Multi-Modal Signal Ingestion" },
        { label: "Data Sanitization & Missing Value Imputation" },
        { label: "Feature Extraction & Vector Normalization" },
        { label: "Edge-Compatible Machine Learning Inference" },
        { label: "Accessible API Endpoint Dispatch" },
      ],
      stack: ["Python 3.12", "Scikit-learn", "NumPy", "Pandas", "FastAPI"],
    },

    // 04 ENGINEERING APPROACH
    engineeringApproach:
      "Prioritizes low-latency local execution, robust exception boundaries, and modular microservices architecture over unverified black-box cloud APIs.",

    // 05 IMPLEMENTATION
    implementationDetails:
      "Implemented in Python 3.12 with clean interface contracts, asynchronous request handling via FastAPI, and strict typing across all data pipelines.",

    // 06 VALIDATION
    validationStrategy:
      "Validation is performed using reproducible synthetic fixtures and unit-tested boundary evaluations. System limits are documented and verified prior to production deployment.",

    // 07 RESULTS / EVIDENCE
    resultsAndEvidence:
      "In active engineering development. Pipeline stages pass local unit verification with zero fabricated performance metrics or unverified benchmark claims.",

    // 08 LIMITATIONS
    limitations:
      "Edge deployment memory constraints require quantized model architectures. Multi-lingual dialect support remains bounded by local dictionary coverage.",

    // 09 WHAT I LEARNED
    whatILearned:
      "Designing accessible and assistive software requires treating edge failure modes and latency as core architectural constraints rather than afterthoughts.",

    // 10 NEXT ITERATION
    nextIteration:
      "Quantized ONNX runtime acceleration and real-time streaming audio pipeline evaluation.",

    currentState: "Active research and engineering development.",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },

  {
    id: "racewise",
    slug: "racewise",
    title: "RaceWise — Evidence-Driven Race Engineering",
    shortTitle: "RaceWise",
    category: "motorsport",
    domains: ["motorsport", "ai-ml", "data"],
    status: "active",
    year: "2026",
    featured: false,
    facility: "Telemetry Tower / Race Control",

    tagline: "An investigation engine that answers F1 engineering questions with cited evidence, not guesses",
    description:
      "A research engine that takes an engineering question about a historical Formula 1 race, builds competing hypotheses, gathers evidence with a fixed set of deterministic analysis tools, tries to falsify its own leading explanation, runs counterfactual pit-stop scenarios, and writes a report where every number carries its provenance.",

    technologies: [
      "Python",
      "FastAPI",
      "React",
      "Vite",
      "FastF1",
      "Pydantic",
      "pytest",
    ],

    problemStatement:
      "Answers to race questions such as why a car lost pace in a stint are easy to assert and hard to prove. A lap-time delta, a degradation slope or a pit-loss figure can come from several sources, and a fluent answer hides whether a number was measured, calculated, assumed or invented. The project asks what an AI-assisted engineering answer looks like when every claim must be traceable to an executed tool.",

    systemOverview:
      "RaceWise separates two jobs: the model investigates, and deterministic software calculates. An investigation state machine moves through hypothesis, evidence collection, a mandatory falsification gate and counterfactual scenarios, then produces a report whose claims are labelled FACT, CALCULATION, INFERENCE, COUNTERFACTUAL or ASSUMPTION in both the data model and the interface.",

    architecture: {
      summary:
        "A FastAPI backend runs the investigation engine over 12 allow-listed deterministic tools on FastF1 and F1DB data; a React workstation shows the hypotheses, the evidence and the resulting report.",
      pipeline: [
        { label: "Engineering Question Input" },
        { label: "Hypothesis Construction (State Machine)" },
        {
          label: "Evidence Collection via Deterministic Tools",
          children: [
            "FastF1 Adapter (Laps, Stints, Pit Stops, Weather, Race Control)",
            "Historical Canonical Pipeline (F1DB Sessions, Results, Qualifying)",
            "Lap, Degradation and Traffic Analytics",
            "Contract and Allow-List Enforcement",
          ],
        },
        { label: "Mandatory Falsification Gate" },
        { label: "Counterfactual Strategy Simulator" },
        { label: "Hash-Chained Provenance Log" },
        { label: "Engineering Report with Labelled Claims" },
      ],
      stack: ["Python", "FastAPI", "React", "Vite", "FastF1"],
    },

    engineeringApproach:
      "The design rule is that AI investigates while deterministic software calculates. Lap times, degradation slopes and pit losses come from versioned tools with hashed provenance, and the engine refuses to settle a conclusion without at least one attempted challenge to the leading hypothesis. When no model credentials are configured, investigations run on a clearly labelled deterministic plan instead of pretending to be model-driven.",

    implementationDetails:
      "Python package with separate modules for domain schemas, a FastF1 adapter, a historical pipeline over F1DB, a tool contract with an allow-list, an investigation engine, a provider abstraction for the model layer and a counterfactual strategy simulator. The web workstation calls a FastAPI service and shows hypotheses, evidence, the falsification result and the final report.",

    validationStrategy:
      "The repository describes 162 pytest tests covering canonical data, analytics, the simulator, the engine, the API and MCP. Analytics are pinned to hand-checked values from the 2023 Bahrain Grand Prix, and unit tests assert those reference values so a data-handling regression fails the suite. These runs are described by the repository and were not rerun for this portfolio.",

    resultsAndEvidence:
      "The repository reports one recorded benchmark on 2026-09-17: 8 of 8 investigations completed, with falsification and counterfactual steps executed in every run, and 40 of 40 tool executions successful. It also reports a 162-test suite. Neither run was reproduced here.",

    limitations:
      "No live timing: the engine works on recorded sessions only. The benchmark covers one reference session, and the stated target of 14 to 20 investigation questions is not met. Without model credentials the model phases are implemented but unexercised. Investigations are held in memory per API process, so they do not survive a restart. Degradation is a linear model, and traffic is a cumulative-time approximation rather than dirty-air physics.",

    whatILearned:
      "Separating the investigative role from the calculation role made the system easier to trust and easier to test. A claim label is cheap to add at the data model and expensive to add later, so I now start evidence-heavy work with the taxonomy.",

    nextIteration:
      "Persisting investigations across restarts, extending the benchmark to 14 to 20 questions, and exercising the model-driven phases against a configured provider.",

    engineeringDecisions: [
      {
        title: "AI Investigates, Software Calculates",
        rationale:
          "Keeps every number in a report reproducible from an executed tool instead of a model guess.",
      },
      {
        title: "Evidence Taxonomy Enforced in the Data Model",
        rationale:
          "Each claim carries its type, so a calculation can never be read as a measurement.",
      },
      {
        title: "Mandatory Falsification Gate",
        rationale:
          "Stops the engine from returning a confident answer that was never challenged.",
      },
    ],

    currentState: "Active research project — recorded-session investigations and a web workstation.",
    links: {
      repository: "https://github.com/T-Bone47",
    },
  },
];

// Public repository review on 2026-11-07. Historical narratives remain author-reported;
// no external performance claim is independently reproduced by this portfolio.
const reviewedSources: Record<string,{repository:string;documentation?:string;summary:string}> = {
 "live-f1-intelligence": {repository:"https://github.com/T-Bone47/live-f1-intelligence",documentation:"https://github.com/T-Bone47/live-f1-intelligence/tree/main/docs",summary:"The repository reports 1,067,193 events from one 2026 Dutch GP recording and approximately 2,650 events/s, 0.10 ms median latency and 99 MB peak memory in its backtest. These results were not rerun here. PostgreSQL persistence is implemented; TimescaleDB is optional."},
 "racemind-ai": {repository:"https://github.com/T-Bone47/RaceMind-AI",documentation:"https://github.com/T-Bone47/RaceMind-AI/tree/main/docs",summary:"The README describes a FastAPI backend, a normalised telemetry boundary, a strategy engine and AI engineer. It reports backend verification while describing website and desktop applications as pending. No numeric latency or ingestion-rate benchmark was verified in this review."},
 "f1-lap-time-simulator": {repository:"https://github.com/T-Bone47/f1-pro-simulator-",documentation:"https://github.com/T-Bone47/f1-pro-simulator-/blob/master/LIMITATIONS.md",summary:"The public source includes a point-mass simulation and explicit limitations. Its limitations document describes a Python reference fallback where MATLAB is unavailable. The playable campus car is a separate educational model; no equivalence to the project solver is claimed."},
 "f1-race-manager": {repository:"https://github.com/T-Bone47/race-manager",documentation:"https://github.com/T-Bone47/race-manager/tree/main/Documentation",summary:"The repository describes an in-progress data pipeline and C# determinism scaffold. Its README explicitly lists the real simulation core and local Unity project as future work. This is not a completed racing game."},
 "ea-fc-intelligence": {repository:"https://github.com/T-Bone47/EA_FC_INTELLIGENCE",summary:"The README reports a frozen deterministic V3.2.1 suitability engine checked by golden fixtures, a squad lab with an 11-player solver, 77+ typed coach tools and a classical OpenCV/PyAV vision baseline covering 79.5%-80.3% of the pitch on 960x540 test clips. Reported detector accuracy comes from a calibrated synthetic geometry proxy, and the trained ONNX weights are not bundled. None of these runs were reproduced here."},
 "football-intelligence-os": {repository:"https://github.com/T-Bone47/Football_OS",documentation:"https://github.com/T-Bone47/Football_OS/blob/main/docs/PRODUCTION_TRUTH_AUDIT.md",summary:"A pre-production prototype with a FastAPI ingestion API over StatsBomb and api-football providers, PostgreSQL with Alembic migrations and a Docker compose stack. An audit dated 2026-10-11 found fabricated outputs, an unauthenticated API and a valuation model that fails its own release gate; the first remediation pass is present. The valuation model is release-blocked, match prediction has no trained artifact, and apps/web and apps/worker do not exist."},
 "vyaparpulse": {repository:"https://github.com/T-Bone47/vyaparpulse-ai",summary:"Public source describes an offline-first intelligence engine for forecasting, anomaly detection and explainable business insights. The local teaching forecast uses synthetic data; it is not a benchmark of this project."},
 "racewise": {repository:"https://github.com/T-Bone47/RACEWISE",documentation:"https://github.com/T-Bone47/RACEWISE/blob/master/docs/EVALUATION.md",summary:"The repository describes an investigation engine over FastF1 and F1DB with 12 allow-listed deterministic tools and an enforced evidence taxonomy. It reports 162 tests and one benchmark on 2026-09-17 with 8/8 investigations completed and 40/40 tool executions successful. Neither run was reproduced here. Live timing, persistent investigation storage and model-credential phases are not present."}
};
export const projects: Project[] = authoredProjects.map(p => {
 const source=reviewedSources[p.slug];
 return {...p,
  status:p.slug==="f1-race-manager"?"in-development":p.status,
  links:source?{repository:source.repository,documentation:source.documentation??source.repository+"#readme"}:{},
  metrics:p.slug==="live-f1-intelligence"?p.metrics?.map(m=>({...m,isVerified:false,evidence:"repository-reported" as const,note:"One repository-reported recorded session; not independently reproduced."})):[],
  resultsAndEvidence:source?.summary??"No project-specific public source or measurement artifact was verified in this audit. The existing description is author-supplied and remains unverified.",
  evidenceReview:{checkedAt:"2026-11-07",status:source?"Source located; results are repository-reported":"Implementation evidence pending",summary:source?.summary??"SAKSHAM remains in development. No model accuracy, deployment status or completed capability is asserted here."},
  validationStrategy:source?"Review the linked repository documentation and tests for project validation. This portfolio's tests validate only the local demonstrations; they do not certify the external project.":"Validation evidence is pending. No external measurements are presented.",
 };
});

export const getProjectBySlug = (slug: string): Project | undefined =>
  projects.find((project) => project.slug === slug);

export const featuredProjects = (): Project[] => projects.filter((project) => project.featured);
