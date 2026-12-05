import { education, experience } from "@/data/experience";
import { siteIdentity, siteUrls } from "@/data/site";

/**
 * Plain-text mirror of the resume PDF, for ATS parsers and "paste your resume"
 * portals that mangle a themed PDF. Every claim here is the same claim the PDF
 * and the site make; update this file when the PDF changes.
 */
export function buildResumeText(): string {
  const contact = [
    siteIdentity.social.email,
    siteIdentity.social.github.replace("https://", ""),
    siteIdentity.social.linkedin.replace("https://www.", ""),
    "Trichy, Tamil Nadu, India",
  ].join(" | ");

  const experienceLines = experience.flatMap((entry) => [
    `${entry.organization} — ${entry.role} (${entry.period})`,
    ...entry.focus.map((item) => `  - ${item}`),
    "",
  ]);

  const systems = [
    "Live F1 Intelligence — high-throughput distributed telemetry pipeline",
    "  Python, FastAPI, TimescaleDB, WebSockets, Docker",
    "  Benchmark evidence: 1,067,193 canonical events processed, 0 malformed records,",
    "  ~2,650 events/s, ~0.10 ms p50, 99 MB peak memory.",
    "F1 Lap-Time Simulator — numerical quasi-steady vehicle dynamics",
    "  Python, NumPy, SciPy, Matplotlib",
    "RaceMind-AI — real-time race strategy and UDP telemetry bridge",
    "  Python, UDP sockets, Streamlit, scikit-learn",
    "F1 Race Manager — team management simulation engine",
    "  TypeScript, React, Next.js, state machine architecture",
    "Football Intelligence OS — 128D player representation vector engine",
    "  Python, Pandas, scikit-learn, PCA, cosine metric",
    "VyaparPulse — offline-first voice ledger and XGBoost demand forecasting",
    "  Python, FastAPI, Vosk STT, XGBoost, SQLite",
  ];

  const lines = [
    siteIdentity.name,
    siteIdentity.primaryRole.join("  |  "),
    contact,
    "",
    "ENGINEERING PROFILE",
    "Motorsport software engineer and AI/ML systems engineer specialising in high-throughput",
    "real-time telemetry pipelines, numerical quasi-steady vehicle dynamics simulation, race",
    "strategy modelling and applied machine learning.",
    "",
    "EDUCATION",
    `${education.institution} — ${education.program}`,
    "",
    "ENGINEERING EXPERIENCE",
    ...experienceLines,
    "CANONICAL ENGINEERING SYSTEMS",
    ...systems,
    "",
    "TECHNICAL SKILLS",
    "Languages: Python, TypeScript, MATLAB, C#, SQL",
    "Systems: FastAPI, Next.js, React, WebSockets, UDP sockets, Docker",
    "Data: TimescaleDB, PostgreSQL, SQLite, SQLAlchemy, Pandas, NumPy, FastF1, OpenF1",
    "ML: scikit-learn, XGBoost, PyTorch, Vosk offline STT, PCA, t-SNE",
    "Motorsport: vehicle dynamics, quasi-steady lap solver, G-G friction circle, tyre degradation",
    "",
    `Portfolio: ${siteUrls.productionOrigin}`,
    `PDF resume: ${siteUrls.resume}`,
    "",
  ];

  return lines.join("\n");
}
