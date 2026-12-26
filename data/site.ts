const productionOrigin = "https://asish-engineering-world.vercel.app";

/**
 * Files this project serves from /public. Generated documents and terminal
 * output must reference these instead of typing a filename, so a rename cannot
 * leave a 404 behind a "download resume" button.
 */
export const siteAssets = {
  resumePdf: "/Asish_Oliver_M_Resume.pdf",
  summaryPdf: "/Asish_Oliver_M_Recruiter_Summary.pdf",
  /** Role-targeted versions sent by the candidate on 9 December 2026. */
  roleResumes: {
    "ai-ml": {
      pdf: "/Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf",
      text: "/resume/ai-ml.txt",
    },
    "software-engineering": {
      pdf: "/Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
      text: "/resume/software-engineering.txt",
    },
  },
} as const;

export const siteUrls = {
  productionOrigin,
  resume: `${productionOrigin}${siteAssets.resumePdf}`,
} as const;

/**
 * The candidate's role order, strongest evidence first:
 * AI/ML, software engineering, full stack, motorsport as the domain edge,
 * game development last.
 *
 * Each note repeats a claim the role resumes or the project case studies
 * already make. Nothing here is new evidence.
 */
export type RoleTier = "PRIMARY" | "SECOND" | "THIRD" | "DOMAIN EDGE" | "EXPLORATORY";

export interface PriorityRole {
  id: string;
  label: string;
  tier: RoleTier;
  note: string;
  resumeId?: "ai-ml" | "software-engineering";
  href?: string;
}

export const rolePriority: PriorityRole[] = [
  {
    id: "ai-ml",
    label: "AI / ML ENGINEER",
    tier: "PRIMARY",
    note: "Embedding retrieval and profile-aware ranking with sentence-transformers and pgvector. NDCG@3, MRR and Precision@1 of 1.0 on 32 documented test cases.",
    resumeId: "ai-ml",
  },
  {
    id: "software-engineering",
    label: "SOFTWARE ENGINEER",
    tier: "SECOND",
    note: "Fastify and Prisma APIs, PostgreSQL models, Docker configuration and automated validation in the Interniate backend migration.",
    resumeId: "software-engineering",
  },
  {
    id: "full-stack",
    label: "FULL STACK DEVELOPER",
    tier: "THIRD",
    note: "React and Angular front ends over FastAPI and Fastify back ends. RailConnect is deployed on Vercel and tested with a browser suite.",
  },
  {
    id: "motorsport",
    label: "MOTORSPORT SOFTWARE",
    tier: "DOMAIN EDGE",
    note: "Telemetry ingestion, numerical lap simulation and strategy logic. This domain separates the other roles from a general software profile.",
    href: "/work",
  },
  {
    id: "game-development",
    label: "GAME DEVELOPMENT",
    tier: "EXPLORATORY",
    note: "Unity and C# work in progress. The F1 Race Manager simulation core is not finished, so this stays last.",
    href: "/work/f1-race-manager",
  },
];

export const primaryRole = rolePriority
  .filter((role) => role.tier === "PRIMARY" || role.tier === "SECOND")
  .map((role) => role.label);

export const siteIdentity = {
  name: "ASISH OLIVER M",
  productName: "ASISH: THE ENGINEERING FRONTIER",
  primaryRole,
  supportingStatement:
    "Building software, simulation, telemetry and intelligent systems for engineering problems.",
  social: {
    email: "dreamteamoliver@gmail.com",
    github: "https://github.com/T-Bone47",
    linkedin: "https://www.linkedin.com/in/asish-oliver-56b454324",
    resumeUrl: siteUrls.resume,
  },
};

export const seo = {
  title: "ASISH OLIVER M — AI/ML Engineer & Software Engineer",
  description:
    "Portfolio of Asish Oliver M — AI/ML and software engineering, with motorsport as the domain edge. Embedding retrieval, applied machine learning, Python and TypeScript APIs, and real-time telemetry.",
  keywords: [
    "Asish Oliver M",
    "AI/ML Engineer",
    "Software Engineer",
    "Full Stack Developer",
    "F1 Telemetry",
    "Lap Time Simulation",
    "RaceMind-AI",
    "Vehicle Dynamics",
    "Voxel Engineering World",
    "Three.js Portfolio",
  ],
};
