/**
 * The two role-targeted resume versions the candidate sent on 9 December 2026.
 *
 * One is aimed at AI/ML internships and one at software-engineering internships.
 * Every sentence below is taken from those two documents; nothing is added,
 * reworded into a stronger claim, or inferred. The PDFs in /public are rendered
 * from this module by `npm run resume:build`, and the ATS text mirrors
 * (`/resume/<id>.txt`) are built from the same module, so page, PDF and text
 * cannot drift apart.
 */
import { siteAssets } from "@/data/site";

export type RoleResumeId = "ai-ml" | "software-engineering";

export interface RoleResumeSkillGroup {
  label: string;
  items: string;
}

export interface RoleResumeExperience {
  organization: string;
  role: string;
  period: string;
  bullets: string[];
}

export interface RoleResumeProject {
  name: string;
  focus: string;
  year: string;
  bullets: string[];
}

export interface RoleResume {
  id: RoleResumeId;
  /** The two-line headline printed under the name. */
  headline: string;
  /** Short label for the recruiter page button. */
  shortLabel: string;
  /** What the document is aimed at, in the candidate's own words. */
  roleTarget: string;
  /** One measured result the document leads with, copied from the document. */
  proof: string;
  fileName: string;
  pdfHref: string;
  textHref: string;
  summary: string;
  skills: RoleResumeSkillGroup[];
  experience: RoleResumeExperience[];
  projects: RoleResumeProject[];
  education: {
    institution: string;
    program: string;
    period: string;
    leadership: string;
  };
}

const education = {
  institution: "VIT-AP University",
  program: "Integrated M.Tech, Computer Science & Engineering (Core)",
  period: "Expected 2029",
  leadership: "CSI, VIT-AP: Associate Lead  |  GDG VIT-AP: AI/ML Team Member",
} as const;

export const roleResumes: RoleResume[] = [
  {
    id: "ai-ml",
    headline: "AI/ML ENGINEERING  |  APPLIED MACHINE LEARNING  |  LLM & RETRIEVAL SYSTEMS",
    shortLabel: "AI/ML RESUME",
    roleTarget: "AI/ML internship and applied machine learning roles",
    proof: "32 deterministic cases: NDCG@3 = 1.0, MRR = 1.0",
    fileName: "Asish_Oliver_M_AI_ML_Intern_Resume_2026.pdf",
    pdfHref: siteAssets.roleResumes["ai-ml"].pdf,
    textHref: siteAssets.roleResumes["ai-ml"].text,
    summary:
      "Integrated M.Tech CSE student (expected 2029) and AI/ML intern at IGNICT with experience in embedding-based applicant-job matching, Python APIs, and measurable retrieval evaluation. Projects span grounded LLM assistants, ML forecasting, and real-time data platforms, with an emphasis on reproducibility, evidence-backed outputs, and automated testing.",
    skills: [
      {
        label: "Programming & Data",
        items:
          "Python, SQL, Java, TypeScript, pandas, NumPy, scikit-learn, Matplotlib, exploratory analysis, feature engineering, regression/classification ML",
      },
      {
        label: "Search & Ranking",
        items:
          "XGBoost, PyTorch, TensorFlow, forecasting, embeddings, sentence-transformers, vector search, pgvector, NDCG/MRR, model evaluation",
      },
      {
        label: "LLM & Agent Systems",
        items:
          "prompt engineering, retrieval-augmented generation (RAG), tool calling, context memory, structured outputs, grounding, evaluation harnesses, Groq/Claude APIs",
      },
      {
        label: "Backend & Engineering",
        items:
          "FastAPI, REST APIs, PostgreSQL, SQLAlchemy, Prisma/Fastify, Docker, Pytest, Git/GitHub, WebSockets, Alembic",
      },
    ],
    experience: [
      {
        organization: "IGNICT",
        role: "AI/ML & Software Development Intern",
        period: "Aug 2026 - Present",
        bullets: [
          "Built embedding-based applicant-opportunity matching with Python, sentence-transformers, PostgreSQL/pgvector retrieval and deterministic, profile-aware relevance ranking.",
          "Evaluated 32 deterministic ranking cases: NDCG@3 = 1.0, MRR = 1.0 and Precision@1 = 1.0 on that test set (not a production-wide accuracy claim).",
          "Contributed to applicant/opportunity relational models and the Interniate backend migration, integrating Fastify/Prisma REST APIs, Docker configuration and automated validation.",
        ],
      },
    ],
    projects: [
      {
        name: "Football Intelligence OS",
        focus: "Grounded LLM Copilot & Evaluation",
        year: "2026",
        bullets: [
          "Implemented typed tool calling, documentation retrieval, evidence provenance and numeric-claim validation; built a 12-case evaluation harness and documented live Groq tests exposing tool-choice, grounding and schema failures.",
        ],
      },
      {
        name: "VyaparPulse",
        focus: "Revenue Forecasting & Voice AI",
        year: "2026",
        bullets: [
          "Integrated XGBoost-based revenue forecasting and voice-driven transaction extraction into an AI-powered micro-business finance workflow; team advanced to the Smart India Hackathon 2026 final round.",
        ],
      },
      {
        name: "RaceMind AI",
        focus: "LLM-Assisted Race Engineering",
        year: "2026",
        bullets: [
          "Developed FastAPI/PostgreSQL telemetry services and deterministic race-strategy logic; integrated contextual LLM Q&A with bounded session conversation memory and automated backend tests.",
        ],
      },
      {
        name: "RaceWise & Sentinel AI",
        focus: "Prompting and Evidence Validation",
        year: "2026",
        bullets: [
          "Implemented versioned prompt templates, structured-output handling, grounded response generation, evidence-based answer critique and deterministic fallback paths.",
        ],
      },
      {
        name: "Live F1 Intelligence",
        focus: "Real-Time Data Pipelines",
        year: "2026",
        bullets: [
          "Validated ingestion, normalization and replay of 1,067,193 canonical telemetry events at approximately 2,650 events/s in a documented benchmark run.",
        ],
      },
    ],
    education,
  },
  {
    id: "software-engineering",
    headline: "SOFTWARE ENGINEERING  |  AI AGENTS & AUTOMATION  |  PYTHON & TYPESCRIPT",
    shortLabel: "SWE RESUME",
    roleTarget: "Software engineering internship and full-stack roles",
    proof: "32 documented cases: NDCG@3, MRR, Precision@1 = 1.0",
    fileName: "Asish_Oliver_M_Offshore_Minds_Software_Engineer_Intern_Resume_Verified.pdf",
    pdfHref: siteAssets.roleResumes["software-engineering"].pdf,
    textHref: siteAssets.roleResumes["software-engineering"].text,
    summary:
      "Integrated M.Tech CSE student (expected 2029) and IGNICT AI/ML & software development intern building Python/TypeScript APIs, PostgreSQL systems, and LLM-assisted applications. Experience with agent tool calling, grounded retrieval, MCP protocol evaluation, business-data workflows, and tested full-stack web delivery.",
    skills: [
      {
        label: "Programming & fundamentals",
        items:
          "Python, TypeScript, JavaScript, SQL, Java; object-oriented programming, data structures and algorithms",
      },
      {
        label: "AI agents & automation",
        items:
          "Claude/Groq APIs, LLM prompting, typed tool calling, structured outputs, grounded retrieval/RAG, context memory, MCP integration testing",
      },
      {
        label: "Backend & data",
        items:
          "FastAPI, Node.js/Fastify, REST APIs, PostgreSQL, Prisma, SQLAlchemy, pgvector, pandas, embeddings, WebSockets",
      },
      {
        label: "Frontend, testing & tools",
        items: "React, Angular, HTML/CSS, Docker, Pytest, Playwright, Git/GitHub, Vercel",
      },
    ],
    experience: [
      {
        organization: "IGNICT",
        role: "AI/ML & Software Development Intern",
        period: "Aug 2026 - Present",
        bullets: [
          "Built applicant-to-opportunity semantic retrieval and profile-aware ranking with Python, sentence-transformers and PostgreSQL/pgvector; measured NDCG@3, MRR and Precision@1 of 1.0 on 32 documented deterministic test cases.",
          "Contributed to Interniate backend migration: Fastify REST APIs, Prisma/PostgreSQL data models, Docker configuration and ATS/resume-intelligence integration, with automated validation.",
        ],
      },
    ],
    projects: [
      {
        name: "Football Intelligence OS",
        focus: "LLM Agent & Tool Integration",
        year: "2026",
        bullets: [
          "Built a grounded AI copilot with typed, permission-checked tool calling, document retrieval, evidence provenance and numeric-claim validation; developed a 12-case live Groq evaluation harness identifying schema, tool-selection and grounding failures.",
        ],
      },
      {
        name: "Sentinel AI",
        focus: "Compliance Automation Copilot",
        year: "2026",
        bullets: [
          "Implemented database-grounded compliance Q&A using structured context, NVIDIA NIM prompt integration, source/ID validation and deterministic fallback logic; tested provider failure cases with mocks.",
        ],
      },
      {
        name: "VyaparPulse",
        focus: "Financial Intelligence & Workflow Automation",
        year: "2026",
        bullets: [
          "Integrated ML revenue forecasting and voice-driven transaction entry across frontend/backend workflows for micro-business finance; team reached the Smart India Hackathon 2026 final round.",
        ],
      },
      {
        name: "RaceMind AI",
        focus: "Context-Aware AI Assistant",
        year: "2026",
        bullets: [
          "Built FastAPI/PostgreSQL telemetry services and Gemini-backed contextual Q&A with bounded session memory; separated LLM guidance from deterministic strategy logic.",
        ],
      },
      {
        name: "RailConnect",
        focus: "Deployed Angular Web Application",
        year: "2026",
        bullets: [
          "Developed and publicly deployed a multilingual railway-reservation demo on Vercel; validated user workflows with automated browser tests.",
        ],
      },
      {
        name: "FortyGuard",
        focus: "MCP & API Technical Evaluation",
        year: "2026",
        bullets: [
          "Tested a third-party MCP server with live authenticated Claude Code tool calls; verified tool schemas, REST consistency and validation behavior, documenting reproducible contract issues.",
        ],
      },
    ],
    education,
  },
];

export const roleResumeIds: RoleResumeId[] = roleResumes.map((resume) => resume.id);

const ROLE_ALIASES: Record<string, RoleResumeId> = {
  "ai-ml": "ai-ml",
  aiml: "ai-ml",
  ml: "ai-ml",
  "software-engineering": "software-engineering",
  software: "software-engineering",
  swe: "software-engineering",
};

/** Resolves a query parameter value (`?role=...`) into a canonical role resume id. */
export function resolveRoleResumeId(raw?: string | string[] | null): RoleResumeId | undefined {
  const value = Array.isArray(raw) ? raw[0] : raw;
  if (!value) return undefined;
  return ROLE_ALIASES[value.trim().toLowerCase()];
}

/** Places the focused role resume first when a role filter is active. */
export function orderRoleResumes(focusedId?: RoleResumeId): RoleResume[] {
  if (!focusedId) return roleResumes;
  const focused = roleResumes.find((resume) => resume.id === focusedId);
  if (!focused) return roleResumes;
  return [focused, ...roleResumes.filter((resume) => resume.id !== focusedId)];
}

export function getRoleResume(id: string): RoleResume | undefined {
  return roleResumes.find((resume) => resume.id === id);
}
